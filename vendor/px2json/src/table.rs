//! Opening a `.DB` table, walking its data blocks and decoding records.
//!
//! Data blocks are numbered from 1; block `n` starts at
//! `headerSize + (n - 1) * blockSize`. Each starts with a 6-byte header:
//! next block (u16), previous block (u16) and `addDataSize` (i16), the
//! number of bytes used beyond the first record (`records = addDataSize /
//! recordSize + 1`; negative means empty). The table is the chain that
//! starts at `firstBlock` in the file header; blocks outside the chain are
//! free. Records are packed from the start of the block -- Paradox has no
//! deletion flag: deleting a record shifts the rest down, so the slack at
//! the end of a block may still hold stale copies of deleted or moved
//! records.

use crate::blob::{MbFile, Trailer};
use crate::crypt;
use crate::encoding::{self, TextEncoding};
use crate::header::{FieldType, Header};
use crate::value::{self, Value};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

pub struct Row {
    /// 1-based position among live records in table order; `None` for
    /// slack-space (deleted) records.
    pub recno: Option<usize>,
    pub block: u16,
    pub slot: usize,
    pub deleted: bool,
    /// Read from a block outside the chain by `--recover`.
    pub recovered: bool,
    pub values: Vec<Value>,
}

#[derive(Clone, Copy, Default)]
pub struct WalkOptions {
    /// Also yield non-empty slack slots as deleted rows.
    pub deleted: bool,
    /// After a broken block chain, scan the remaining blocks in file order.
    pub recover: bool,
}

#[derive(Default)]
pub struct Stats {
    pub blocks_in_chain: usize,
    pub live: usize,
    pub deleted: usize,
    pub recovered: usize,
    pub blobs_read: usize,
    pub blob_errors: usize,
    /// The chain ended cleanly at a zero `next` pointer.
    pub chain_complete: bool,
    /// Why the chain walk stopped early.
    pub chain_error: Option<String>,
    /// Last block and live record read before a chain error.
    pub last_good: Option<(u16, usize)>,
    pub walked: bool,
}

/// Associated files found beside the table.
#[derive(Default)]
pub struct Siblings {
    pub mb: Option<PathBuf>,
    pub px: Option<PathBuf>,
    pub val: Option<PathBuf>,
    pub secondary: Vec<PathBuf>,
    pub other: Vec<PathBuf>,
    pub locks: Vec<PathBuf>,
}

pub struct Table {
    pub path: PathBuf,
    pub header: Header,
    db: File,
    pub file_len: u64,
    pub physical_blocks: u64,
    pub encoding: TextEncoding,
    pub encoding_source: &'static str,
    pub siblings: Siblings,
    pub mb: Option<MbFile>,
    /// Why there is no usable `.MB` file although the table has BLOB fields.
    pub mb_problem: Option<String>,
    pub warnings: Vec<String>,
    /// Per field and reason: count and first record.
    issues: BTreeMap<(usize, String), (usize, String)>,
    pub stats: Stats,
}

/// Files beside `path` with the same stem, any case.
pub fn find_siblings(path: &Path) -> Siblings {
    let mut s = Siblings::default();
    let (Some(dir), Some(stem)) = (
        path.parent().map(|p| {
            if p.as_os_str().is_empty() {
                Path::new(".")
            } else {
                p
            }
        }),
        path.file_stem(),
    ) else {
        return s;
    };
    let stem = stem.to_string_lossy().to_lowercase();
    let Ok(rd) = std::fs::read_dir(dir) else {
        return s;
    };
    let mut entries: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        let name = p
            .file_name()
            .map(|n| n.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if matches!(
            name.as_str(),
            "pdoxusrs.lck" | "paradox.lck" | "pdoxusrs.net" | "pdoxusrs.lk"
        ) {
            s.locks.push(p);
            continue;
        }
        if p.file_stem().map(|x| x.to_string_lossy().to_lowercase()) != Some(stem.clone()) {
            continue;
        }
        let ext = p
            .extension()
            .map(|x| x.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        let is_index_ext = |pre: char| {
            let mut c = ext.chars();
            c.next() == Some(pre)
                && ext.len() == 3
                && (ext[1..].chars().all(|d| d.is_ascii_hexdigit())
                    || (ext.as_bytes()[1] == b'g' && ext.as_bytes()[2].is_ascii_hexdigit()))
        };
        match ext.as_str() {
            "db" => {}
            "mb" => s.mb = Some(p),
            "px" => s.px = Some(p),
            "val" => s.val = Some(p),
            "lck" => s.locks.push(p),
            _ if is_index_ext('x') || is_index_ext('y') => s.secondary.push(p),
            _ => s.other.push(p),
        }
    }
    s
}

/// Reads the first `n` bytes of a file (fewer if it is shorter).
fn read_prefix(f: &mut File, n: u64) -> std::io::Result<Vec<u8>> {
    let mut buf = Vec::new();
    f.take(n).read_to_end(&mut buf)?;
    Ok(buf)
}

/// Opens and validates a Paradox file header without treating it as a
/// table (used for index files).
pub fn read_header(path: &Path) -> Result<(Header, u64), String> {
    let mut f = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let len = f
        .metadata()
        .map_err(|e| format!("{}: {e}", path.display()))?
        .len();
    let head = read_prefix(&mut f, 0x10000).map_err(|e| format!("{}: {e}", path.display()))?;
    let declared = if head.len() >= 4 {
        u16::from_le_bytes([head[2], head[3]]) as usize
    } else {
        0
    };
    let h = Header::parse(&head[..head.len().min(declared.max(0x58))], len)?;
    Ok((h, len))
}

impl Table {
    pub fn open(path: &Path, encoding_override: Option<&str>) -> Result<Table, String> {
        let mut db = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let file_len = db
            .metadata()
            .map_err(|e| format!("{}: {e}", path.display()))?
            .len();
        let head = read_prefix(&mut db, 0x10000).map_err(|e| format!("{}: {e}", path.display()))?;
        let declared = if head.len() >= 4 {
            u16::from_le_bytes([head[2], head[3]]) as usize
        } else {
            0
        };
        let mut header = Header::parse(&head[..head.len().min(declared.max(0x58))], file_len)
            .map_err(|e| format!("not a Paradox table: {e}"))?;
        header
            .validate_table()
            .map_err(|e| format!("not a readable Paradox table: {e}"))?;
        let mut warnings = std::mem::take(&mut header.warnings);

        let data_len = file_len - header.header_size as u64;
        let bs = header.block_size as u64;
        let physical_blocks = data_len / bs;
        if data_len % bs != 0 {
            warnings.push(format!(
                "the file ends with a partial block ({} of {bs} bytes); the file may be truncated",
                data_len % bs
            ));
        }
        if header.file_blocks as u64 > physical_blocks {
            warnings.push(format!(
                "the header declares {} blocks but the file holds {physical_blocks}; the file may be truncated",
                header.file_blocks
            ));
        }
        if header.modified_flags1 != 0 {
            warnings.push(
                "the header's 'rebuild required' flag is set (the table was not closed cleanly)"
                    .into(),
            );
        }

        // Text encoding.
        let (encoding, encoding_source) = match encoding_override {
            Some(name) => (
                encoding::from_name(name).ok_or_else(|| format!("unknown encoding {name}"))?,
                "option",
            ),
            None => match header.code_page() {
                Some(cp) => match encoding::for_code_page(cp as u32) {
                    Some(e) => (e, "header"),
                    None => {
                        warnings.push(format!(
                            "code page {cp} recorded in the header is not supported; text decoded as cp1252 -- pass --encoding"
                        ));
                        (encoding::for_code_page(1252).unwrap(), "default")
                    }
                },
                None => {
                    let (page, why) = if header.version_id < 5 {
                        (437, "Paradox 3.x tables do not record a code page")
                    } else {
                        (1252, "no code page is recorded in the header")
                    };
                    warnings.push(format!(
                        "{why}; text decoded as cp{page} -- check accented or non-Latin text and pass --encoding if it is wrong"
                    ));
                    (encoding::for_code_page(page).unwrap(), "default")
                }
            },
        };

        // Field names, decoded and made unique.
        let mut seen = std::collections::HashSet::new();
        for (i, f) in header.fields.iter_mut().enumerate() {
            let (mut n, _) = encoding.decode(&f.raw_name);
            if n.is_empty() {
                n = format!("field{}", i + 1);
            }
            let base = n.clone();
            let mut k = 2;
            while !seen.insert(n.to_lowercase()) {
                n = format!("{base}_{k}");
                k += 1;
            }
            if n != base {
                warnings.push(format!("duplicate field name {base} renamed to {n}"));
            }
            f.name = n;
        }

        let siblings = find_siblings(path);
        let has_blobs = header.fields.iter().any(|f| f.ftype.is_blob());
        let (mb, mb_problem) = match (&siblings.mb, has_blobs) {
            (Some(p), _) => match MbFile::open(p, header.key) {
                Ok(m) => (Some(m), None),
                Err(e) => {
                    if has_blobs {
                        warnings.push(format!("cannot use the memo/BLOB file: {e}"));
                    }
                    (None, Some(e))
                }
            },
            (None, true) => {
                let stem = path
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let why = format!(
                    "{stem}.MB not found; memo and BLOB values longer than their in-record part cannot be read"
                );
                warnings.push(why.clone());
                (None, Some(why))
            }
            (None, false) => (None, None),
        };
        if !siblings.locks.is_empty() {
            warnings.push(format!(
                "lock file(s) present ({}); the table may be open in another application -- export from a copy for a consistent snapshot",
                siblings
                    .locks
                    .iter()
                    .filter_map(|p| p.file_name())
                    .map(|n| n.to_string_lossy().into_owned())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        if header.encrypted() {
            warnings.push(
                "the table is encrypted (password protected); it is decrypted with the key stored in its header"
                    .into(),
            );
        }

        Ok(Table {
            path: path.to_path_buf(),
            header,
            db,
            file_len,
            physical_blocks,
            encoding,
            encoding_source,
            siblings,
            mb,
            mb_problem,
            warnings,
            issues: BTreeMap::new(),
            stats: Stats::default(),
        })
    }

    /// The table name: the file name without extension.
    pub fn name(&self) -> String {
        self.path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    /// The name stored in the header when the table was created.
    pub fn stored_name(&self) -> String {
        self.encoding.decode(&self.header.table_name).0
    }

    pub fn primary_key(&self) -> Vec<&str> {
        self.header
            .fields
            .iter()
            .take(self.header.primary_key_fields)
            .map(|f| f.name.as_str())
            .collect()
    }

    fn read_block(&mut self, n: u64) -> Result<Vec<u8>, String> {
        let bs = self.header.block_size;
        let off = self.header.header_size as u64 + (n - 1) * bs as u64;
        let mut buf = vec![0u8; bs];
        self.db
            .seek(SeekFrom::Start(off))
            .and_then(|_| self.db.read_exact(&mut buf))
            .map_err(|e| format!("reading block {n}: {e}"))?;
        if self.header.key != 0 {
            crypt::decrypt_db_block(&mut buf, self.header.key, n as u16);
        }
        Ok(buf)
    }

    /// Records in use in a block, from its `addDataSize`.
    fn live_count(&self, add: i16) -> Result<usize, String> {
        if add < 0 {
            return Ok(0);
        }
        let rs = self.header.record_size;
        let add = add as usize;
        if add % rs != 0 {
            return Err(format!(
                "used size {add} is not a multiple of the record size {rs}"
            ));
        }
        if add + rs > self.header.block_size - 6 {
            return Err(format!("used size {add} exceeds the block"));
        }
        Ok(add / rs + 1)
    }

    fn issue(&mut self, field: usize, reason: &str, at: &str) {
        let key = reason.split(" (").next().unwrap_or(reason).to_string();
        let e = self
            .issues
            .entry((field, key))
            .or_insert((0, format!("{at}: {reason}")));
        e.0 += 1;
    }

    fn decode_record(&mut self, data: &[u8], at: &str) -> Vec<Value> {
        let mut values = Vec::with_capacity(self.header.fields.len());
        for i in 0..self.header.fields.len() {
            let f = &self.header.fields[i];
            let (ftype, size) = (f.ftype, f.size);
            let b = &data[f.offset..f.offset + f.width];
            let v = match ftype {
                FieldType::Alpha => {
                    let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
                    if end == 0 {
                        Value::Null
                    } else {
                        let (s, bad) = self.encoding.decode(&b[..end]);
                        if bad {
                            let why = format!("text not valid in {}", self.encoding.name);
                            self.issue(i, &why, at);
                        }
                        Value::Text(s)
                    }
                }
                FieldType::Short | FieldType::Long | FieldType::AutoInc => {
                    match value::sortable_int(b) {
                        Some(n) => Value::Number(n.to_string()),
                        None => Value::Null,
                    }
                }
                FieldType::Number | FieldType::Currency => match value::sortable_f64(b) {
                    None => Value::Null,
                    Some(x) => match value::f64_text(x) {
                        Some(s) => Value::Number(s),
                        None => Value::Invalid {
                            raw: value::hex(b),
                            reason: format!("not a finite number ({x})"),
                        },
                    },
                },
                FieldType::Date => value::date(b),
                FieldType::Time => value::time(b),
                FieldType::Timestamp => value::timestamp(b),
                FieldType::Logical => value::logical(b[0]),
                FieldType::Bcd => value::bcd(b, size),
                FieldType::Bytes => {
                    if b.iter().all(|&c| c == 0) {
                        Value::Null
                    } else {
                        Value::Binary {
                            bytes: b.to_vec(),
                            ext: "bin",
                        }
                    }
                }
                t if t.is_blob() => {
                    let b = b.to_vec();
                    self.blob_value(i, t, &b, at)
                }
                FieldType::Unknown(code) => Value::Invalid {
                    raw: value::hex(b),
                    reason: format!("unknown field type 0x{code:02X}"),
                },
                _ => unreachable!(),
            };
            if let Value::Invalid { reason, .. } = &v {
                let r = reason.clone();
                self.issue(i, &r, at);
            }
            values.push(v);
        }
        values
    }

    fn blob_value(&mut self, i: usize, t: FieldType, b: &[u8], at: &str) -> Value {
        let tr = Trailer::parse(b);
        let leader = b.len() - 10;
        let graphic = t == FieldType::Graphic;
        let len = if graphic {
            tr.length.saturating_sub(8)
        } else {
            tr.length
        } as usize;
        if len == 0 {
            return Value::Null;
        }
        let bytes = if len <= leader {
            Ok(b[..len].to_vec())
        } else {
            match self.mb.as_mut() {
                Some(mb) => mb.read(&tr, graphic),
                None => Err(self
                    .mb_problem
                    .clone()
                    .unwrap_or_else(|| "no .MB file".into())),
            }
        };
        let bytes = match bytes {
            Ok(v) => {
                if len > leader {
                    self.stats.blobs_read += 1;
                }
                v
            }
            Err(e) => {
                self.stats.blob_errors += 1;
                return Value::Invalid {
                    raw: value::hex(&b[leader..]),
                    reason: format!("{} bytes not read: {e}", tr.length),
                };
            }
        };
        if t == FieldType::Memo {
            let (s, bad) = self.encoding.decode(&bytes);
            if bad {
                let why = format!("memo text not valid in {}", self.encoding.name);
                self.issue(i, &why, at);
            }
            Value::Text(s)
        } else {
            let ext = match t {
                FieldType::FmtMemo => "fmemo",
                _ => value::sniff(&bytes),
            };
            Value::Binary { bytes, ext }
        }
    }

    /// Calls `f` for every record in table (block chain) order.
    pub fn for_each_row(
        &mut self,
        o: WalkOptions,
        mut f: impl FnMut(&Table, Row) -> Result<(), String>,
    ) -> Result<(), String> {
        self.stats = Stats {
            walked: true,
            ..Stats::default()
        };
        self.issues.clear();
        let phys = self.physical_blocks;
        let rs = self.header.record_size;
        let capacity = (self.header.block_size - 6) / rs;
        let mut visited = vec![false; phys as usize + 1];
        let mut n = self.header.first_block as u64;
        let mut prev = 0u64;
        let mut prev_mismatch = false;
        let mut recno = 0usize;
        if self.header.num_records == 0 && self.header.file_blocks == 0 {
            n = 0;
        }
        while n != 0 {
            if n > phys {
                self.stats.chain_error = Some(if prev == 0 {
                    format!("the first block {n} is beyond the {phys} blocks in the file")
                } else {
                    format!("block {prev} links to block {n}, beyond the {phys} blocks in the file")
                });
                break;
            }
            if visited[n as usize] {
                self.stats.chain_error = Some(format!(
                    "block {prev} links back to block {n} (cycle in the block chain)"
                ));
                break;
            }
            visited[n as usize] = true;
            let blk = match self.read_block(n) {
                Ok(b) => b,
                Err(e) => {
                    self.stats.chain_error = Some(e);
                    break;
                }
            };
            self.stats.blocks_in_chain += 1;
            let next = u16::from_le_bytes([blk[0], blk[1]]) as u64;
            let back = u16::from_le_bytes([blk[2], blk[3]]) as u64;
            let add = i16::from_le_bytes([blk[4], blk[5]]);
            if back != prev && !prev_mismatch {
                prev_mismatch = true;
                self.warnings.push(format!(
                    "block {n} names block {back} as its predecessor, but it follows block {prev} in the chain"
                ));
            }
            let live = match self.live_count(add) {
                Ok(c) => c,
                Err(e) => {
                    self.warnings.push(format!(
                        "block {n}: {e}; its records are skipped{}",
                        if o.deleted {
                            " (exported as deleted rows)"
                        } else {
                            ""
                        }
                    ));
                    0
                }
            };
            for slot in 0..capacity {
                let data = &blk[6 + slot * rs..6 + (slot + 1) * rs];
                let deleted = slot >= live;
                if deleted && (!o.deleted || data.iter().all(|&c| c == 0)) {
                    continue;
                }
                let at = if deleted {
                    format!("block {n} slot {}", slot + 1)
                } else {
                    format!("record {}", recno + 1)
                };
                let data = data.to_vec();
                let values = self.decode_record(&data, &at);
                let row = if deleted {
                    self.stats.deleted += 1;
                    Row {
                        recno: None,
                        block: n as u16,
                        slot: slot + 1,
                        deleted: true,
                        recovered: false,
                        values,
                    }
                } else {
                    recno += 1;
                    self.stats.live += 1;
                    self.stats.last_good = Some((n as u16, recno));
                    Row {
                        recno: Some(recno),
                        block: n as u16,
                        slot: slot + 1,
                        deleted: false,
                        recovered: false,
                        values,
                    }
                };
                f(self, row)?;
            }
            prev = n;
            n = next;
        }
        self.stats.chain_complete = self.stats.chain_error.is_none();

        if let Some(e) = self.stats.chain_error.clone() {
            let last = match self.stats.last_good {
                Some((b, r)) => format!("last good record: {r} in block {b}"),
                None => "no record was read".into(),
            };
            if o.recover {
                self.warnings.push(format!(
                    "OUTPUT IS INCOMPLETE OR UNORDERED: {e} ({last}); --recover scans the remaining blocks in file order"
                ));
                for b in 1..=phys {
                    if visited[b as usize] {
                        continue;
                    }
                    let Ok(blk) = self.read_block(b) else {
                        continue;
                    };
                    let add = i16::from_le_bytes([blk[4], blk[5]]);
                    let Ok(live) = self.live_count(add) else {
                        continue;
                    };
                    for slot in 0..live {
                        let data = blk[6 + slot * rs..6 + (slot + 1) * rs].to_vec();
                        if data.iter().all(|&c| c == 0) {
                            continue;
                        }
                        let at = format!("recovered block {b} slot {}", slot + 1);
                        let values = self.decode_record(&data, &at);
                        recno += 1;
                        self.stats.recovered += 1;
                        f(
                            self,
                            Row {
                                recno: Some(recno),
                                block: b as u16,
                                slot: slot + 1,
                                deleted: false,
                                recovered: true,
                                values,
                            },
                        )?;
                    }
                }
            } else {
                self.warnings.push(format!(
                    "OUTPUT IS INCOMPLETE: {e} ({last}); rerun with --recover to scan the remaining blocks"
                ));
            }
        }

        let declared = self.header.num_records as usize;
        if self.stats.live != declared && self.stats.chain_error.is_none() {
            self.warnings.push(format!(
                "the header declares {declared} records but {} were found in the block chain",
                self.stats.live
            ));
        }
        let issues = std::mem::take(&mut self.issues);
        for ((fi, _), (count, first)) in issues {
            let name = &self.header.fields[fi].name;
            self.warnings.push(if count == 1 {
                format!("field {name}: {first}")
            } else {
                format!("field {name}: {count} values, first at {first}")
            });
        }
        Ok(())
    }

    /// True when the output of the last walk lacks records (chain error
    /// without `--recover`, or unreadable BLOBs).
    pub fn incomplete(&self) -> bool {
        self.stats.chain_error.is_some() && self.stats.recovered == 0 || self.stats.blob_errors > 0
    }
}
