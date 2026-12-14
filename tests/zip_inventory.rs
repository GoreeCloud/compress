// SPDX-License-Identifier: GPL-3.0-or-later
use gc_compress::zip_inventory::{inventory, InventoryError, MAX_INPUT};
use std::io::Write;
use std::process::{Command, Stdio};

// Ordinary empty and one-entry stored archives, used only as metadata fixtures.
fn empty() -> Vec<u8> {
    let mut v = b"PK\x05\x06".to_vec();
    v.resize(22, 0);
    v
}
fn stored() -> Vec<u8> {
    let name = b"note.txt";
    let mut v = b"PK\x03\x04".to_vec();
    v.resize(30, 0);
    v[4..6].copy_from_slice(&20u16.to_le_bytes());
    v[26..28].copy_from_slice(&(name.len() as u16).to_le_bytes());
    v.extend(name);
    let c = v.len();
    let mut h = [0u8; 46];
    h[..4].copy_from_slice(b"PK\x01\x02");
    h[6..8].copy_from_slice(&20u16.to_le_bytes());
    h[28..30].copy_from_slice(&(name.len() as u16).to_le_bytes());
    v.extend(h);
    v.extend(name);
    let mut end = empty();
    end[8..10].copy_from_slice(&1u16.to_le_bytes());
    end[10..12].copy_from_slice(&1u16.to_le_bytes());
    end[12..16].copy_from_slice(&((v.len() - c) as u32).to_le_bytes());
    end[16..20].copy_from_slice(&(c as u32).to_le_bytes());
    v.extend(end);
    v
}
#[test]
fn empty_zip() {
    assert!(inventory(empty().as_slice()).unwrap().is_empty());
}
#[test]
fn ordinary_inventory() {
    let e = inventory(stored().as_slice()).unwrap();
    assert_eq!(e.len(), 1);
    assert_eq!(e[0].name, "note.txt");
    assert_eq!(e[0].size, 0);
    assert_eq!(e[0].packed_size, 0);
    assert_eq!(e[0].method, 0);
    assert!(!e[0].directory);
}
#[test]
fn every_truncated_prefix_refused() {
    let b = stored();
    for n in 0..b.len() {
        assert!(inventory(&b[..n]).is_err());
    }
}
#[test]
fn arbitrary_nonarchive_refused() {
    assert!(inventory(&b"not an archive"[..]).is_err());
}
#[test]
fn input_limit() {
    assert_eq!(
        inventory(vec![0; MAX_INPUT + 1].as_slice()),
        Err(InventoryError::Limit)
    );
}
#[test]
fn trailing_bytes_refused() {
    let mut b = stored();
    b.push(0);
    assert!(inventory(b.as_slice()).is_err());
}
fn call(b: &[u8]) -> std::process::Output {
    let mut p = Command::new(env!("CARGO_BIN_EXE_gc-compress"))
        .arg("list-zip")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    p.stdin.take().unwrap().write_all(b).unwrap();
    p.wait_with_output().unwrap()
}
#[test]
fn cli_metadata_only() {
    let r = call(&stored());
    assert!(r.status.success());
    let s = String::from_utf8(r.stdout).unwrap();
    assert!(s.contains("content_verified=false"));
    assert!(s.contains("name=\"note.txt\""));
}
#[test]
fn cli_refusal_no_partial_output() {
    let mut b = stored();
    b.pop();
    let r = call(&b);
    assert_eq!(r.status.code(), Some(4));
    assert!(r.stdout.is_empty());
}
