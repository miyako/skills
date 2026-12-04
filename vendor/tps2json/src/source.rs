//! The physical file: header parsing and read-only, page-sized random
//! access (with transparent OWNER decryption). The file is never loaded
//! whole and never opened for writing.

use crate::bytes::{be32, le16, le32};
use crate::crypt::Key;
use crate::error::{Kind, Result, TpsError, err};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

pub const HEADER_SIZE: u64 = 0x200;
pub const SECTOR: u64 = 0x100;
/// Number of entries in each of the two page-range arrays (0x20..0x110 and
/// 0x110..0x200).
pub const RANGE_SLOTS: usize = 60;

/// Absolute file offset of page number `n`.
pub fn page_offset(n: u32) -> u64 {
    HEADER_SIZE + n as u64 * SECTOR
}

/// Page number of an absolute offset, if it is a page boundary.
pub fn page_number(offset: u64) -> Option<u32> {
    if offset < HEADER_SIZE || (offset - HEADER_SIZE) % SECTOR != 0 {
        return None;
    }
    u32::try_from((offset - HEADER_SIZE) / SECTOR).ok()
}

/// The 0x200-byte file header.
#[derive(Clone, Debug)]
pub struct Header {
    pub zero: u32,
    pub header_size: u16,
    pub file_length1: u32,
    pub file_length2: u32,
    pub reserved: u16,
    /// Highest record number issued (stored big-endian).
    pub last_record: u32,
    /// Change counter, bumped on every write.
    pub changes: u32,
    /// Page number of the B+tree root.
    pub root: u32,
    /// Page-range slots as (start page number, end page number).
    pub slots: Vec<(u32, u32)>,
}

impl Header {
    pub fn parse(raw: &[u8]) -> Header {
        let r32 = |o| le32(raw, o).unwrap_or(0);
        let slots = (0..RANGE_SLOTS)
            .map(|i| (r32(0x20 + i * 4), r32(0x110 + i * 4)))
            .collect();
        Header {
            zero: r32(0),
            header_size: le16(raw, 4).unwrap_or(0),
            file_length1: r32(6),
            file_length2: r32(0x0A),
            reserved: le16(raw, 0x12).unwrap_or(0),
            last_record: be32(raw, 0x14).unwrap_or(0),
            changes: r32(0x18),
            root: r32(0x1C),
            slots,
        }
    }

    /// Non-empty page ranges as absolute byte offsets [start, end), clamped
    /// to the file length.
    pub fn ranges(&self, file_len: u64) -> Vec<(u64, u64)> {
        let mut v = Vec::new();
        for &(s, e) in &self.slots {
            let (s, e) = (page_offset(s), page_offset(e).min(file_len));
            if s < e && s < file_len {
                v.push((s, e));
            }
        }
        v
    }
}

pub fn has_magic(b: &[u8]) -> bool {
    b.len() >= 0x12 && &b[0x0E..0x12] == b"tOpS"
}

pub struct Source {
    file: File,
    pub len: u64,
    key: Option<Key>,
    /// Encrypted regions (absolute offsets), when a key is set.
    crypt_ranges: Vec<(u64, u64)>,
    pub header: Header,
    pub encrypted: bool,
}

impl Source {
    /// Opens a file read-only and reads its header. `password` is needed
    /// only for files protected with the OWNER attribute.
    pub fn open(path: &Path, password: Option<&[u8]>) -> Result<Source> {
        let mut file = File::open(path)
            .map_err(|e| TpsError::new(Kind::Io, format!("{}: {e}", path.display())))?;
        let len = file.metadata()?.len();
        if len < HEADER_SIZE {
            return err(
                Kind::InvalidSignature,
                format!("not a TopSpeed file: only {len} bytes"),
            );
        }
        let mut raw = vec![0u8; HEADER_SIZE as usize];
        file.seek(SeekFrom::Start(0))?;
        file.read_exact(&mut raw)?;
        let mut key = None;
        let mut encrypted = false;
        if !has_magic(&raw) {
            let Some(pw) = password else {
                return err(
                    Kind::Encrypted,
                    "no tOpS signature at offset 0x0E: not a TopSpeed file, or a file encrypted with \
                     an OWNER password (pass --password-file or set TPS_PASSWORD). Files encrypted \
                     with the Clarion 11.1 CryptoAPI driver option are not supported",
                );
            };
            let k = Key::new(pw);
            for chunk in raw.chunks_exact_mut(64) {
                k.decrypt64(chunk);
            }
            if !has_magic(&raw) {
                return err(
                    Kind::WrongPassword,
                    "wrong password, or not a TopSpeed file (no tOpS signature after decryption)",
                );
            }
            key = Some(k);
            encrypted = true;
        }
        let header = Header::parse(&raw);
        let mut crypt_ranges = vec![(0, HEADER_SIZE)];
        if encrypted {
            crypt_ranges.extend(header.ranges(len));
        }
        Ok(Source {
            file,
            len,
            key,
            crypt_ranges,
            header,
            encrypted,
        })
    }

    /// Reads `n` bytes at absolute offset `off`, decrypting as needed.
    pub fn read_at(&mut self, off: u64, n: usize) -> Result<Vec<u8>> {
        let end = off
            .checked_add(n as u64)
            .filter(|&e| e <= self.len)
            .ok_or_else(|| {
                TpsError::new(
                    Kind::InvalidPageReference,
                    format!(
                        "read of {n} bytes at 0x{off:x} goes past the end of the file (0x{:x})",
                        self.len
                    ),
                )
            })?;
        let Some(key) = &self.key else {
            let mut buf = vec![0u8; n];
            self.file.seek(SeekFrom::Start(off))?;
            self.file.read_exact(&mut buf)?;
            return Ok(buf);
        };
        // Widen to 64-byte blocks; ranges start on 0x100 boundaries, so
        // absolute 64-byte alignment matches the encryption blocks.
        let a = off & !63;
        let b = end.div_ceil(64).saturating_mul(64).min(self.len);
        let mut buf = vec![0u8; (b - a) as usize];
        self.file.seek(SeekFrom::Start(a))?;
        self.file.read_exact(&mut buf)?;
        let mut o = a;
        for chunk in buf.chunks_mut(64) {
            if chunk.len() == 64
                && self
                    .crypt_ranges
                    .iter()
                    .any(|&(s, e)| s <= o && o + 64 <= e)
            {
                key.decrypt64(chunk);
            }
            o += 64;
        }
        let from = (off - a) as usize;
        Ok(buf[from..from + n].to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_numbers() {
        assert_eq!(page_offset(0), 0x200);
        assert_eq!(page_offset(3), 0x500);
        assert_eq!(page_number(0x500), Some(3));
        assert_eq!(page_number(0x510), None);
        assert_eq!(page_number(0x100), None);
    }
}
