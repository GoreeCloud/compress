// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! Bounded archive recognition and restricted read-only inventory. No extraction.
pub mod ustar;
pub mod zip_inventory;
pub const PREFIX_LIMIT: usize = 512;
pub const SIGNATURES: &[(&str, &[u8])] = &[
    ("zip", b"PK\x03\x04"),
    ("zip", b"PK\x05\x06"),
    ("7z", b"7z\xbc\xaf\x27\x1c"),
    ("rar4", b"Rar!\x1a\x07\x00"),
    ("rar5", b"Rar!\x1a\x07\x01\x00"),
    ("gzip", b"\x1f\x8b\x08"),
    ("xz", b"\xfd7zXZ\x00"),
    ("zstandard", b"\x28\xb5\x2f\xfd"),
    ("lz4-frame", b"\x04\x22\x4d\x18"),
];
pub const FORMATS: &[&str] = &[
    "zip",
    "7z",
    "rar4",
    "rar5",
    "gzip",
    "xz",
    "zstandard",
    "lz4-frame",
    "bzip2",
    "tar-ustar",
];
pub fn identify_prefix(input: &[u8]) -> Option<&'static str> {
    let data = &input[..input.len().min(PREFIX_LIMIT)];
    for (name, magic) in SIGNATURES {
        if data.starts_with(magic) {
            return Some(name);
        }
    }
    if data.starts_with(b"BZh") && matches!(data.get(3), Some(b'1'..=b'9')) {
        return Some("bzip2");
    }
    if data.get(257..263) == Some(b"ustar\0") || data.get(257..263) == Some(b"ustar ") {
        return Some("tar-ustar");
    }
    None
}

/// Independent accounting primitive, not a sandbox or a decoder limit unless integrated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BudgetExceeded;
pub struct ByteBudget {
    limit: u64,
    used: u64,
}
impl ByteBudget {
    pub const fn new(limit: u64) -> Self {
        Self { limit, used: 0 }
    }
    pub const fn used(&self) -> u64 {
        self.used
    }
    pub const fn remaining(&self) -> u64 {
        self.limit - self.used
    }
    pub fn charge(&mut self, amount: u64) -> Result<(), BudgetExceeded> {
        let next = self.used.checked_add(amount).ok_or(BudgetExceeded)?;
        if next > self.limit {
            return Err(BudgetExceeded);
        }
        self.used = next;
        Ok(())
    }
}
