// SPDX-License-Identifier: GPL-3.0-or-later
//! Restricted classic ZIP metadata inventory; no decoding or file creation.
use std::io::Read;

pub const MAX_INPUT: usize = 16 * 1024 * 1024;
pub const MAX_ENTRIES: usize = 4096;
const MAX_NAME: usize = 1024;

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
    pub packed_size: u64,
    pub method: u16,
    pub directory: bool,
}

fn bytes(data: &[u8], pos: usize, count: usize) -> Result<&[u8], InventoryError> {
    let end = pos.checked_add(count).ok_or(InventoryError::Limit)?;
    data.get(pos..end).ok_or(InventoryError::InvalidStructure)
}

fn u16_at(data: &[u8], pos: usize) -> Result<u16, InventoryError> {
    let a = bytes(data, pos, 2)?;
    Ok(u16::from_le_bytes([a[0], a[1]]))
}

fn u32_at(data: &[u8], pos: usize) -> Result<u32, InventoryError> {
    let a = bytes(data, pos, 4)?;
    Ok(u32::from_le_bytes([a[0], a[1], a[2], a[3]]))
}

/// Only a small classic ZIP subset is admitted. Names are display data.
/// Success is not a claim about content integrity, safe paths or extractability.
pub fn inventory(reader: impl Read) -> Result<Vec<Entry>, InventoryError> {
    let mut data = Vec::new();
    reader
        .take((MAX_INPUT + 1) as u64)
        .read_to_end(&mut data)
        .map_err(|_| InventoryError::Io)?;
    if data.len() > MAX_INPUT {
        return Err(InventoryError::Limit);
    }
    let end = data
        .len()
        .checked_sub(22)
        .ok_or(InventoryError::InvalidStructure)?;
    if bytes(&data, end, 4)? != b"PK\x05\x06" {
        return Err(InventoryError::Unsupported);
    }
    if u16_at(&data, end + 4)? != 0 || u16_at(&data, end + 6)? != 0 || u16_at(&data, end + 20)? != 0
    {
        return Err(InventoryError::Unsupported);
    }
    let count = usize::from(u16_at(&data, end + 10)?);
    if count > MAX_ENTRIES {
        return Err(InventoryError::Limit);
    }
    if usize::from(u16_at(&data, end + 8)?) != count {
        return Err(InventoryError::InvalidStructure);
    }
    let central_size =
        usize::try_from(u32_at(&data, end + 12)?).map_err(|_| InventoryError::Limit)?;
    let central = usize::try_from(u32_at(&data, end + 16)?).map_err(|_| InventoryError::Limit)?;
    if central.checked_add(central_size) != Some(end) {
        return Err(InventoryError::InvalidStructure);
    }
    let mut at = central;
    let mut local_at = 0usize;
    let mut entries = Vec::with_capacity(count);
    for _ in 0..count {
        let h = bytes(&data, at, 46)?;
        if &h[..4] != b"PK\x01\x02" {
            return Err(InventoryError::InvalidStructure);
        }
        let flags = u16_at(h, 8)?;
        let method = u16_at(h, 10)?;
        if flags & !0x0800 != 0
            || !matches!(method, 0 | 8)
            || u16_at(h, 30)? != 0
            || u16_at(h, 32)? != 0
            || u16_at(h, 34)? != 0
        {
            return Err(InventoryError::Unsupported);
        }
        let packed = u32_at(h, 20)?;
        let size = u32_at(h, 24)?;
        if packed == u32::MAX || size == u32::MAX || (method == 0 && packed != size) {
            return Err(InventoryError::Unsupported);
        }
        let n = usize::from(u16_at(h, 28)?);
        if n == 0 || n > MAX_NAME {
            return Err(InventoryError::Limit);
        }
        let raw = bytes(&data, at + 46, n)?;
        if raw.iter().any(|b| !(b' '..=b'~').contains(b)) {
            return Err(InventoryError::Unsupported);
        }
        let name = std::str::from_utf8(raw)
            .map_err(|_| InventoryError::Unsupported)?
            .to_owned();
        let directory = name.ends_with('/');
        if directory && (size != 0 || method != 0) {
            return Err(InventoryError::Unsupported);
        }
        let offset = usize::try_from(u32_at(h, 42)?).map_err(|_| InventoryError::Limit)?;
        if offset != local_at || offset >= central {
            return Err(InventoryError::Unsupported);
        }
        let l = bytes(&data, offset, 30)?;
        if &l[..4] != b"PK\x03\x04"
            || u16_at(l, 6)? != flags
            || u16_at(l, 8)? != method
            || u32_at(l, 14)? != u32_at(h, 16)?
            || u32_at(l, 18)? != packed
            || u32_at(l, 22)? != size
            || usize::from(u16_at(l, 26)?) != n
            || u16_at(l, 28)? != 0
        {
            return Err(InventoryError::InvalidStructure);
        }
        if bytes(&data, offset + 30, n)? != raw {
            return Err(InventoryError::InvalidStructure);
        }
        let payload = offset.checked_add(30 + n).ok_or(InventoryError::Limit)?;
        local_at = payload
            .checked_add(usize::try_from(packed).map_err(|_| InventoryError::Limit)?)
            .ok_or(InventoryError::Limit)?;
        if local_at > central {
            return Err(InventoryError::InvalidStructure);
        }
        at = at.checked_add(46 + n).ok_or(InventoryError::Limit)?;
        if at > end {
            return Err(InventoryError::InvalidStructure);
        }
        entries.push(Entry {
            name,
            size: u64::from(size),
            packed_size: u64::from(packed),
            method,
            directory,
        });
    }
    if at != end || local_at != central {
        return Err(InventoryError::InvalidStructure);
    }
    Ok(entries)
}
