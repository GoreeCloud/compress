// SPDX-License-Identifier: GPL-3.0-or-later
//! Restricted, read-only POSIX USTAR inventory. No filesystem or payload output.
use std::io::Read;

pub const MAX_INPUT: usize = 16 * 1024 * 1024;
pub const MAX_ENTRIES: usize = 4096;
const BLOCK: usize = 512;

#[derive(Debug, PartialEq, Eq)]
pub enum InventoryError {
    Io,
    Limit,
    InvalidStructure,
    Unsupported,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub size: u64,
    pub directory: bool,
}

fn octal(field: &[u8]) -> Result<u64, InventoryError> {
    let start = field
        .iter()
        .position(|b| *b != b' ')
        .ok_or(InventoryError::InvalidStructure)?;
    let field = &field[start..];
    let end = field
        .iter()
        .position(|b| *b == 0 || *b == b' ')
        .unwrap_or(field.len());
    if end == 0 || field[end..].iter().any(|b| *b != 0 && *b != b' ') {
        return Err(InventoryError::InvalidStructure);
    }
    field[..end].iter().try_fold(0u64, |n, b| {
        if !(b'0'..=b'7').contains(b) {
            return Err(InventoryError::InvalidStructure);
        }
        n.checked_mul(8)
            .and_then(|n| n.checked_add(u64::from(*b - b'0')))
            .ok_or(InventoryError::Limit)
    })
}

fn text_field(field: &[u8]) -> Result<&str, InventoryError> {
    let end = field.iter().position(|b| *b == 0).unwrap_or(field.len());
    if field[end..].iter().any(|b| *b != 0)
        || field[..end].iter().any(|b| !(b' '..=b'~').contains(b))
    {
        return Err(InventoryError::Unsupported);
    }
    std::str::from_utf8(&field[..end]).map_err(|_| InventoryError::Unsupported)
}

/// Inspect a complete bounded archive. Entries are data labels only, not safe paths.
/// The caller must supply EOF; timeouts for untrusted streams are outside this API.
pub fn inventory(reader: impl Read) -> Result<Vec<Entry>, InventoryError> {
    let mut data = Vec::new();
    reader
        .take((MAX_INPUT + 1) as u64)
        .read_to_end(&mut data)
        .map_err(|_| InventoryError::Io)?;
    if data.len() > MAX_INPUT {
        return Err(InventoryError::Limit);
    }
    if data.len() % BLOCK != 0 {
        return Err(InventoryError::InvalidStructure);
    }
    let mut offset = 0usize;
    let mut entries = Vec::new();
    loop {
        let header = data
            .get(offset..offset + BLOCK)
            .ok_or(InventoryError::InvalidStructure)?;
        if header.iter().all(|b| *b == 0) {
            let rest = &data[offset..];
            if rest.len() < 2 * BLOCK || rest.iter().any(|b| *b != 0) {
                return Err(InventoryError::InvalidStructure);
            }
            return Ok(entries);
        }
        if entries.len() >= MAX_ENTRIES {
            return Err(InventoryError::Limit);
        }
        if &header[257..265] != b"ustar\0\x30\x30" {
            return Err(InventoryError::Unsupported);
        }
        let checksum = header
            .iter()
            .enumerate()
            .map(|(i, b)| {
                if (148..156).contains(&i) {
                    32u64
                } else {
                    u64::from(*b)
                }
            })
            .sum::<u64>();
        if checksum != octal(&header[148..156])? {
            return Err(InventoryError::InvalidStructure);
        }
        let size = octal(&header[124..136])?;
        let directory = match header[156] {
            b'0' | 0 => false,
            b'5' => true,
            _ => return Err(InventoryError::Unsupported),
        };
        if directory && size != 0 {
            return Err(InventoryError::InvalidStructure);
        }
        let name = text_field(&header[..100])?;
        let prefix = text_field(&header[345..500])?;
        if name.is_empty() {
            return Err(InventoryError::InvalidStructure);
        }
        let name = if prefix.is_empty() {
            name.to_owned()
        } else {
            format!("{prefix}/{name}")
        };
        let len = usize::try_from(size).map_err(|_| InventoryError::Limit)?;
        let payload_start = offset + BLOCK;
        let payload_end = payload_start
            .checked_add(len)
            .ok_or(InventoryError::Limit)?;
        let padding = (BLOCK - len % BLOCK) % BLOCK;
        let next = payload_end
            .checked_add(padding)
            .ok_or(InventoryError::Limit)?;
        if next > data.len() {
            return Err(InventoryError::InvalidStructure);
        }
        if data[payload_end..next].iter().any(|b| *b != 0) {
            return Err(InventoryError::InvalidStructure);
        }
        entries.push(Entry {
            name,
            size,
            directory,
        });
        offset = next;
    }
}
