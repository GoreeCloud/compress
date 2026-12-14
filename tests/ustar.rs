// SPDX-License-Identifier: GPL-3.0-or-later
use gc_compress::ustar::{inventory, InventoryError, MAX_ENTRIES, MAX_INPUT};
use std::io::Write;
use std::process::{Command, Stdio};

fn header(name: &str, kind: u8, size: u64) -> [u8; 512] {
    let mut h = [0; 512];
    h[..name.len()].copy_from_slice(name.as_bytes());
    h[124..136].copy_from_slice(format!("{size:011o}\0").as_bytes());
    h[148..156].fill(b' ');
    h[156] = kind;
    h[257..265].copy_from_slice(b"ustar\0\x30\x30");
    let sum = h.iter().map(|b| u64::from(*b)).sum::<u64>();
    h[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
    h
}
fn fixture() -> Vec<u8> {
    let mut v = Vec::new();
    v.extend(header("docs/", b'5', 0));
    v.extend(header("docs/readme.txt", b'0', 3));
    v.extend(b"abc");
    v.resize(v.len() + 509, 0);
    v.resize(v.len() + 1024, 0);
    v
}
#[test]
fn inventory_contents() {
    let items = inventory(fixture().as_slice()).unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].name, "docs/");
    assert!(items[0].directory);
    assert_eq!(items[1].name, "docs/readme.txt");
    assert_eq!(items[1].size, 3);
    assert!(!items[1].directory);
}
#[test]
fn empty_archive() {
    assert!(inventory(&[0u8; 1024][..]).unwrap().is_empty());
}
#[test]
fn truncated_and_missing_end() {
    let v = fixture();
    for n in [0, 511, 512, 1024, v.len() - 512, v.len() - 1] {
        assert_eq!(inventory(&v[..n]), Err(InventoryError::InvalidStructure));
    }
}
#[test]
fn checksum_failure() {
    let mut v = fixture();
    v[0] = b'x';
    assert_eq!(
        inventory(v.as_slice()),
        Err(InventoryError::InvalidStructure)
    );
}
#[test]
fn unsupported_type() {
    let mut v = header("other", b'2', 0).to_vec();
    v.resize(1536, 0);
    assert_eq!(inventory(v.as_slice()), Err(InventoryError::Unsupported));
}
#[test]
fn unsupported_format() {
    let mut v = fixture();
    v[257] = b'x';
    assert_eq!(inventory(v.as_slice()), Err(InventoryError::Unsupported));
}
#[test]
fn rejects_nonzero_tail() {
    let mut v = fixture();
    let n = v.len();
    v[n - 1] = 1;
    assert_eq!(
        inventory(v.as_slice()),
        Err(InventoryError::InvalidStructure)
    );
}
#[test]
fn input_budget() {
    let v = vec![0; MAX_INPUT + 1];
    assert_eq!(inventory(v.as_slice()), Err(InventoryError::Limit));
}
#[test]
fn entry_budget() {
    let mut v = Vec::new();
    for _ in 0..=MAX_ENTRIES {
        v.extend(header("file", b'0', 0));
    }
    v.resize(v.len() + 1024, 0);
    assert_eq!(inventory(v.as_slice()), Err(InventoryError::Limit));
}
#[test]
fn rejects_bad_padding() {
    let mut v = fixture();
    v[1027] = 1;
    assert_eq!(
        inventory(v.as_slice()),
        Err(InventoryError::InvalidStructure)
    );
}
fn invoke(bytes: &[u8]) -> std::process::Output {
    let mut p = Command::new(env!("CARGO_BIN_EXE_gc-compress"))
        .arg("list-ustar")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    p.stdin.take().unwrap().write_all(bytes).unwrap();
    p.wait_with_output().unwrap()
}
#[test]
fn cli_complete_inventory() {
    let r = invoke(&fixture());
    assert!(r.status.success());
    let s = String::from_utf8(r.stdout).unwrap();
    assert!(s.contains("entries=2"));
    assert!(s.contains("size=3 name=\"docs/readme.txt\""));
}
#[test]
fn cli_no_partial_output() {
    let mut v = fixture();
    v.truncate(v.len() - 512);
    let r = invoke(&v);
    assert_eq!(r.status.code(), Some(4));
    assert!(r.stdout.is_empty());
}

#[test]
fn prefix_is_retained_as_display_label() {
    let mut h = header("readme.txt", b'0', 0);
    h[345..349].copy_from_slice(b"docs");
    h[148..156].fill(b' ');
    let sum = h.iter().map(|b| u64::from(*b)).sum::<u64>();
    h[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
    let mut v = h.to_vec();
    v.resize(1536, 0);
    let entries = inventory(v.as_slice()).unwrap();
    assert_eq!(entries[0].name, "docs/readme.txt");
}

#[test]
fn exact_input_limit_is_accepted() {
    let v = vec![0u8; MAX_INPUT];
    assert!(inventory(v.as_slice()).unwrap().is_empty());
}

#[test]
fn exact_entry_limit_is_accepted() {
    let mut v = Vec::new();
    for _ in 0..MAX_ENTRIES {
        v.extend(header("file", b'0', 0));
    }
    v.resize(v.len() + 1024, 0);
    assert_eq!(inventory(v.as_slice()).unwrap().len(), MAX_ENTRIES);
}
