//! Memo file reading (`.fpt`, `.dbt`, and the VFP container variants
//! `.dct`, `.sct`, `.vct`, `.frt`, `.lbt`, `.mnt`, `.pjt`).
//!
//! The `dbase` crate has a memo reader, but it treats a VFP block pointer
//! of 0 (empty memo) as block 0 -- returning header bytes as text -- reads
//! at most one 512-byte block of a dBase III memo, and cuts binary memos at
//! the first NUL. Memo contents are therefore read here.

use crate::header::MemoKind;
use std::path::{Path, PathBuf};

pub struct MemoFile {
    pub path: PathBuf,
    pub kind: MemoKind,
    pub block_size: usize,
    data: Vec<u8>,
}

/// Memo extension for a table extension (`.dbf` → `.fpt`/`.dbt`,
/// `.dbc` → `.dct`, `.scx` → `.sct`, ...).
pub fn memo_extension(table_ext: &str, kind: MemoKind) -> &'static str {
    match table_ext.to_ascii_lowercase().as_str() {
        "dbc" => "dct",
        "scx" => "sct",
        "vcx" => "vct",
        "frx" => "frt",
        "lbx" => "lbt",
        "mnx" => "mnt",
        "pjx" => "pjt",
        _ => match kind {
            MemoKind::Fpt => "fpt",
            MemoKind::Dbt3 | MemoKind::Dbt4 => "dbt",
        },
    }
}

/// Finds `<stem>.<ext>` beside `table`, ignoring case (FoxPro files are
/// often upper-case: `CUSTOMER.DBF` + `CUSTOMER.FPT`).
pub fn find_sibling(table: &Path, ext: &str) -> Option<PathBuf> {
    let stem = table.file_stem()?.to_string_lossy().to_string();
    let dir = match table.parent() {
        Some(p) if !p.as_os_str().is_empty() => p.to_path_buf(),
        _ => PathBuf::from("."),
    };
    let exact = dir.join(format!("{stem}.{ext}"));
    if exact.is_file() {
        return Some(exact);
    }
    let entries = std::fs::read_dir(&dir).ok()?;
    for e in entries.flatten() {
        let p = e.path();
        let (Some(s), Some(x)) = (p.file_stem(), p.extension()) else {
            continue;
        };
        if s.to_string_lossy().eq_ignore_ascii_case(&stem)
            && x.to_string_lossy().eq_ignore_ascii_case(ext)
            && p.is_file()
        {
            return Some(p);
        }
    }
    None
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MemoValue {
    Empty,
    Data(Vec<u8>),
}

impl MemoFile {
    pub fn open(path: PathBuf, kind: MemoKind) -> std::io::Result<MemoFile> {
        let data = std::fs::read(&path)?;
        let block_size = match kind {
            MemoKind::Fpt => {
                let bs = data
                    .get(6..8)
                    .map(|b| u16::from_be_bytes([b[0], b[1]]) as usize);
                match bs {
                    Some(0) | None => 64,
                    Some(n) => n,
                }
            }
            MemoKind::Dbt3 => 512,
            MemoKind::Dbt4 => {
                let at20 = data
                    .get(20..22)
                    .map(|b| u16::from_le_bytes([b[0], b[1]]) as usize);
                let at4 = data
                    .get(4..6)
                    .map(|b| u16::from_le_bytes([b[0], b[1]]) as usize);
                match (at20, at4) {
                    (Some(n), _) if n >= 64 => n,
                    (_, Some(n)) if n >= 64 => n,
                    _ => 512,
                }
            }
        };
        Ok(MemoFile {
            path,
            kind,
            block_size,
            data,
        })
    }

    /// Reads the memo at `block`. `Ok(Empty)` for block 0 / blank pointers.
    pub fn read(&self, block: u32) -> Result<MemoValue, String> {
        if block == 0 {
            return Ok(MemoValue::Empty);
        }
        let start = block as usize * self.block_size;
        if start >= self.data.len() {
            return Err(format!(
                "memo block {block} is past the end of {} ({} bytes)",
                self.path.display(),
                self.data.len()
            ));
        }
        let rest = &self.data[start..];
        match self.kind {
            MemoKind::Fpt => {
                if rest.len() < 8 {
                    return Err(format!("truncated memo block {block}"));
                }
                let len = u32::from_be_bytes(rest[4..8].try_into().unwrap()) as usize;
                if 8 + len > rest.len() {
                    return Err(format!(
                        "memo block {block} claims {len} bytes but the memo file ends first"
                    ));
                }
                Ok(MemoValue::Data(rest[8..8 + len].to_vec()))
            }
            MemoKind::Dbt4 if rest.len() >= 8 && rest[0..4] == [0xFF, 0xFF, 0x08, 0x00] => {
                // Length includes the 8-byte block header.
                let len = u32::from_le_bytes(rest[4..8].try_into().unwrap()) as usize;
                let len = len.saturating_sub(8).min(rest.len() - 8);
                Ok(MemoValue::Data(rest[8..8 + len].to_vec()))
            }
            MemoKind::Dbt3 | MemoKind::Dbt4 => {
                // Text runs across blocks until the 0x1A end-of-memo marker.
                let end = rest.iter().position(|&b| b == 0x1A).unwrap_or(rest.len());
                Ok(MemoValue::Data(rest[..end].to_vec()))
            }
        }
    }
}

/// Decodes a memo pointer stored in a record: 4-byte little-endian block
/// number (VFP) or 10 ASCII digits (dBase / FoxPro 2). `None` if garbled.
pub fn pointer(bytes: &[u8]) -> Option<u32> {
    if bytes.len() == 4 {
        return Some(u32::from_le_bytes(bytes.try_into().unwrap()));
    }
    let s: Vec<u8> = bytes
        .iter()
        .copied()
        .filter(|&b| b != b' ' && b != 0)
        .collect();
    if s.is_empty() {
        return Some(0);
    }
    std::str::from_utf8(&s).ok()?.parse().ok()
}
