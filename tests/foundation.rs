// SPDX-License-Identifier: GPL-3.0-or-later
use gc_compress::{identify_prefix, ByteBudget, FORMATS, PREFIX_LIMIT, SIGNATURES};
use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn signatures_and_truncation() {
    for (label, bytes) in SIGNATURES {
        assert_eq!(identify_prefix(bytes), Some(*label));
        for n in 0..bytes.len() {
            assert_eq!(identify_prefix(&bytes[..n]), None);
        }
    }
}
#[test]
fn bzip2_levels() {
    for n in b'1'..=b'9' {
        assert_eq!(identify_prefix(&[b'B', b'Z', b'h', n]), Some("bzip2"));
    }
    for bytes in [b"BZh0", b"BZhX"] {
        assert_eq!(identify_prefix(bytes), None);
    }
}
#[test]
fn tar_offset() {
    let mut data = [0; PREFIX_LIMIT];
    data[257..263].copy_from_slice(b"ustar\0");
    assert_eq!(identify_prefix(&data), Some("tar-ustar"));
    assert_eq!(identify_prefix(&data[..262]), None);
    data[257..263].copy_from_slice(b"ustar ");
    assert_eq!(identify_prefix(&data), Some("tar-ustar"));
}
#[test]
fn unknown_or_outside_prefix() {
    for bytes in [b"" as &[u8], b"hello", b"ustar", b"PK", b"\x1f\x8b\x00"] {
        assert_eq!(identify_prefix(bytes), None);
    }
    let mut data = vec![0; PREFIX_LIMIT];
    data.extend_from_slice(b"PK\x03\x04");
    assert_eq!(identify_prefix(&data), None);
}
#[test]
fn cumulative_budget() {
    let mut b = ByteBudget::new(10);
    b.charge(4).unwrap();
    b.charge(6).unwrap();
    assert_eq!(b.remaining(), 0);
    assert!(b.charge(1).is_err());
    assert_eq!(b.used(), 10);
    b.charge(0).unwrap();
}
#[test]
fn overflow_and_zero() {
    let mut b = ByteBudget::new(u64::MAX);
    b.charge(u64::MAX).unwrap();
    assert!(b.charge(1).is_err());
    assert_eq!(b.used(), u64::MAX);
    let mut z = ByteBudget::new(0);
    assert!(z.charge(1).is_err());
    assert_eq!(z.used(), 0);
}
fn probe(bytes: &[u8]) -> std::process::Output {
    let mut p = Command::new(env!("CARGO_BIN_EXE_gc-compress"))
        .arg("probe")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    p.stdin.take().unwrap().write_all(bytes).unwrap();
    p.wait_with_output().unwrap()
}
#[test]
fn cli_advisory_result() {
    let r = probe(b"PK\x03\x04");
    assert!(r.status.success());
    assert_eq!(r.stdout, b"candidate=zip validated=false\n");
}
#[test]
fn cli_unknown() {
    let r = probe(b"hello");
    assert_eq!(r.status.code(), Some(3));
    assert_eq!(r.stdout, b"candidate=unknown validated=false\n");
}
#[test]
fn cli_operations_refused() {
    for op in ["create", "extract", "test"] {
        let r = Command::new(env!("CARGO_BIN_EXE_gc-compress"))
            .arg(op)
            .output()
            .unwrap();
        assert_eq!(r.status.code(), Some(2));
    }
}
#[test]
fn cli_capabilities() {
    let r = Command::new(env!("CARGO_BIN_EXE_gc-compress"))
        .arg("capabilities")
        .output()
        .unwrap();
    assert!(r.status.success());
    let s = String::from_utf8(r.stdout).unwrap();
    assert_eq!(s.lines().count(), FORMATS.len());
    assert!(s.lines().any(|l| l.starts_with("zip list=restricted-zip ")));
    assert_eq!(
        s.lines()
            .filter(|l| l.contains("list=restricted-ustar"))
            .count(),
        1
    );
    assert!(s
        .lines()
        .any(|l| l.starts_with("tar-ustar list=restricted-ustar ")));
    assert!(s
        .lines()
        .filter(|l| !l.starts_with("tar-ustar ") && !l.starts_with("zip "))
        .all(|l| l.contains("list=false ")));

    assert!(s
        .lines()
        .all(|l| l.ends_with("probe=signature-only extract=false create=false")));
}
#[test]
fn extra_arguments_refused() {
    let r = Command::new(env!("CARGO_BIN_EXE_gc-compress"))
        .args(["probe", "extra"])
        .output()
        .unwrap();
    assert_eq!(r.status.code(), Some(2));
}
