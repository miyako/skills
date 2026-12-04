//! Memo and BLOB values: the 10-byte trailer in the record and the `.MB`
//! file it points into.
//!
//! A BLOB field of width `w` holds `w - 10` bytes of the value inline (the
//! "leader"), then the trailer:
//!
//! | offset   | size | meaning                                            |
//! |----------|------|----------------------------------------------------|
//! | `w - 10` | 4    | `.MB` offset (high 24 bits) and slot index (low 8)  |
//! | `w - 6`  | 4    | value length                                       |
//! | `w - 2`  | 2    | modification number                                |
//!
//! A value no longer than the leader lives only in the record. Otherwise
//! the offset points at a 4 KB-aligned `.MB` block:
//!
//! * type 2 (one value, possibly spanning several 4 KB blocks): 1 byte
//!   type, 2 bytes block count, 4 bytes length, 2 bytes modification
//!   number, then the data; the slot index is 0xFF.
//! * type 3 (up to 64 small values in one 4 KB block): 12 bytes of block
//!   header, then 64 five-byte slots (data offset / 16, length / 16
//!   rounded up, modification number, length % 16); the slot index picks
//!   one.
//!
//! Graphic values carry 8 extra bytes before the image, counted in the
//! length. Type 0 is the file header and type 4 a free block; a pointer to
//! either is an error. Layout as implemented by pxlib and checked against
//! real `.MB` files.

use crate::crypt;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

pub const MB_BLOCK: u64 = 4096;

pub struct MbFile {
    pub path: PathBuf,
    file: File,
    pub len: u64,
    key: u32,
}

/// What the trailer of a BLOB field says.
#[derive(Clone, Copy, Debug)]
pub struct Trailer {
    pub offset: u32,
    pub index: u8,
    pub length: u32,
    /// Modification number (also stored in the .MB block; not checked).
    #[allow(dead_code)]
    pub modification: u16,
}

impl Trailer {
    pub fn parse(field: &[u8]) -> Trailer {
        let t = &field[field.len() - 10..];
        let ptr = u32::from_le_bytes([t[0], t[1], t[2], t[3]]);
        Trailer {
            offset: ptr & 0xFFFF_FF00,
            index: ptr as u8,
            length: u32::from_le_bytes([t[4], t[5], t[6], t[7]]),
            modification: u16::from_le_bytes([t[8], t[9]]),
        }
    }
}

impl MbFile {
    pub fn open(path: &Path, key: u32) -> Result<MbFile, String> {
        let file = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let len = file
            .metadata()
            .map_err(|e| format!("{}: {e}", path.display()))?
            .len();
        let mut mb = MbFile {
            path: path.to_path_buf(),
            file,
            len,
            key,
        };
        if len < MB_BLOCK {
            return Err(format!(
                "{}: {len} bytes, too small for a .MB file (at least 4096)",
                path.display()
            ));
        }
        let head = mb.read_at(0, 1)?;
        if head[0] != 0 {
            return Err(format!(
                "{}: block 0 has type {} instead of 0; this is not the table's .MB file{}",
                path.display(),
                head[0],
                if key != 0 {
                    " (or it was encrypted with another key)"
                } else {
                    ""
                }
            ));
        }
        Ok(mb)
    }

    /// Reads `len` bytes at `off`, descrambling them for encrypted tables.
    fn read_at(&mut self, off: u64, len: usize) -> Result<Vec<u8>, String> {
        let end = off
            .checked_add(len as u64)
            .filter(|&e| e <= self.len)
            .ok_or_else(|| {
                format!(
                    "reading {len} bytes at offset {off} goes past the end of the .MB file ({} bytes)",
                    self.len
                )
            })?;
        let io = |e: std::io::Error| format!("{}: {e}", self.path.display());
        if self.key == 0 {
            let mut buf = vec![0u8; len];
            self.file.seek(SeekFrom::Start(off)).map_err(io)?;
            self.file.read_exact(&mut buf).map_err(io)?;
            return Ok(buf);
        }
        // Encryption works on 256-byte chunks aligned to the file start.
        let start = off & !0xFF;
        let stop = end.div_ceil(256).saturating_mul(256).min(self.len);
        let mut buf = vec![0u8; (stop - start) as usize];
        self.file.seek(SeekFrom::Start(start)).map_err(io)?;
        self.file.read_exact(&mut buf).map_err(io)?;
        crypt::decrypt_mb(&mut buf, self.key);
        let from = (off - start) as usize;
        Ok(buf[from..from + len].to_vec())
    }

    /// The value a trailer points to (`graphic` strips the 8-byte prefix of
    /// Graphic values).
    pub fn read(&mut self, t: &Trailer, graphic: bool) -> Result<Vec<u8>, String> {
        let off = t.offset as u64;
        if off == 0 {
            return Err("BLOB offset is zero".into());
        }
        if off >= self.len {
            return Err(format!(
                "BLOB offset 0x{off:X} is past the end of the .MB file ({} bytes)",
                self.len
            ));
        }
        let head = self.read_at(off, 12.min((self.len - off) as usize))?;
        let prefix = if graphic { 8u64 } else { 0 };
        match head[0] {
            2 => {
                if t.index != 0xFF {
                    return Err(format!(
                        "single-value block at 0x{off:X} but slot index {} (expected 0xFF)",
                        t.index
                    ));
                }
                if head.len() < 9 {
                    return Err(format!("truncated block header at 0x{off:X}"));
                }
                let blocks = u16::from_le_bytes([head[1], head[2]]) as u64;
                let stored = u32::from_le_bytes([head[3], head[4], head[5], head[6]]);
                if stored != t.length {
                    return Err(format!(
                        "block at 0x{off:X} holds {stored} bytes, the record expects {}",
                        t.length
                    ));
                }
                let data_len = (t.length as u64).checked_sub(prefix).ok_or_else(|| {
                    format!("graphic of {} bytes is shorter than its prefix", t.length)
                })?;
                let data_off = off + 9 + prefix;
                if blocks > 0 && data_off + data_len > off + blocks * MB_BLOCK {
                    return Err(format!(
                        "value of {} bytes does not fit in the {blocks} block(s) at 0x{off:X}",
                        t.length
                    ));
                }
                self.read_at(data_off, data_len as usize)
            }
            3 => {
                if t.index >= 64 {
                    return Err(format!(
                        "slot index {} in the sub-allocated block at 0x{off:X} (at most 63)",
                        t.index
                    ));
                }
                let slot = self.read_at(off + 12 + t.index as u64 * 5, 5)?;
                let (start16, len16, lenmod) = (slot[0] as u64, slot[1] as u64, slot[4] as u64);
                if start16 == 0 || len16 == 0 {
                    return Err(format!(
                        "slot {} of the block at 0x{off:X} is empty",
                        t.index
                    ));
                }
                let stored = (len16 - 1) * 16 + lenmod;
                if stored != t.length as u64 {
                    return Err(format!(
                        "slot {} at 0x{off:X} holds {stored} bytes, the record expects {}",
                        t.index, t.length
                    ));
                }
                let data_off = off + start16 * 16;
                if data_off + stored > off + MB_BLOCK {
                    return Err(format!(
                        "slot {} at 0x{off:X} runs past its 4 KB block",
                        t.index
                    ));
                }
                let mut v = self.read_at(data_off, stored as usize)?;
                if graphic {
                    if v.len() < 8 {
                        return Err("graphic shorter than its 8-byte prefix".into());
                    }
                    v.drain(..8);
                }
                Ok(v)
            }
            0 => Err(format!("BLOB pointer 0x{off:X} points at a header block")),
            4 => Err(format!("BLOB pointer 0x{off:X} points at a free block")),
            other => Err(format!(
                "BLOB pointer 0x{off:X} points at a block of unknown type {other}"
            )),
        }
    }
}
