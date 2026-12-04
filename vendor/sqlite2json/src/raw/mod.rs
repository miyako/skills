//! The raw backend: an independent reader of the SQLite file format
//! (database header, pages, B-trees, cells, overflow chains, records, the
//! write-ahead log). It does not use the SQLite library.

pub mod btree;
pub mod error;
pub mod pager;
pub mod record;
pub mod schema;
pub mod varint;
pub mod verify;
pub mod wal;

use crate::backend::{Backend, Options, RowSink, ScanStats, WalMode};
use crate::detect::{Detection, Header};
use crate::model::{Generated, Row, Schema, Table, TableKind, Value};
use crate::text::{TextDecoder, TextIssue};
use btree::{Limits, Walker};
use pager::{PageSource, Pager};
use record::Field;
use serde_json::{Value as J, json};
use std::cell::Cell;
use std::path::Path;

pub struct RawBackend {
    pub pager: Pager,
    /// The effective header (page 1 of the snapshot).
    pub header: Header,
    pub wal: Option<wal::WalInfo>,
    pub wal_error: Option<String>,
    pub schema: Schema,
    pub parsed: std::collections::HashMap<String, crate::sqlparse::ParsedTable>,
    pub schema_errors: Vec<String>,
    warnings: Vec<String>,
    pub decoder: TextDecoder,
    pub limits: Limits,
    pub strict: bool,
    pub pages_read: Cell<u64>,
    journal_ignored: bool,
}

impl RawBackend {
    pub fn open(path: &Path, d: &Detection, o: &Options) -> Result<RawBackend, String> {
        let mut warnings = Vec::new();
        let mut wal_info = None;
        let mut wal_error = None;
        let mut wal_map = None;
        let db_ps = d.header.as_ref().map(|h| h.page_size);
        if o.wal != WalMode::Ignore
            && let Some(w) = d.wal.as_ref().filter(|_| d.wal_present())
        {
            match wal::scan(&w.path, db_ps) {
                Ok((info, map)) => {
                    if let Some(r) = &info.stop_reason {
                        warnings.push(format!(
                            "write-ahead log: valid part ends early ({r}); later frames ignored"
                        ));
                    }
                    if info.uncommitted_frames() > 0 {
                        warnings.push(format!(
                            "write-ahead log: {} frame(s) of an uncommitted transaction ignored",
                            info.uncommitted_frames()
                        ));
                    }
                    if info.commits > 0 {
                        wal_map = Some(map);
                    }
                    wal_info = Some(info);
                }
                Err(e) => {
                    if o.wal == WalMode::Require {
                        return Err(format!("--wal require: {e}"));
                    }
                    warnings.push(format!("write-ahead log ignored: {e}"));
                    wal_error = Some(e.to_string());
                }
            }
        }
        if o.wal == WalMode::Require && wal_map.is_none() {
            return Err("--wal require: the write-ahead log holds no committed transaction".into());
        }
        let page_size = match (d.header.as_ref(), wal_info.as_ref()) {
            (Some(h), _) => h.page_size,
            (None, Some(w)) if wal_map.is_some() => w.page_size,
            _ => {
                // Empty database file and no usable WAL.
                return Ok(RawBackend::empty(o, warnings));
            }
        };
        let reserved = d.header.as_ref().map(|h| h.reserved).unwrap_or(0);
        let file_pages = (d.size / page_size as u64).min(u32::MAX as u64) as u32;
        let page_count = match (&wal_info, &wal_map, &d.header) {
            (Some(w), Some(_), _) => w.db_size.unwrap_or(file_pages),
            (_, _, Some(h)) if h.page_count_valid() => {
                if h.page_count > file_pages {
                    warnings.push(format!(
                        "header declares {} pages, the file holds {file_pages}: reading the pages present",
                        h.page_count
                    ));
                    file_pages
                } else {
                    h.page_count
                }
            }
            _ => file_pages,
        };
        let main = (d.size > 0).then_some(path);
        let wal_arg = match (&d.wal, wal_map) {
            (Some(w), Some(m)) => Some((w.path.as_path(), m)),
            _ => None,
        };
        let pager = Pager::new(main, page_size, reserved, page_count, wal_arg)
            .map_err(|e| e.to_string())?;
        // Effective header from page 1 of the snapshot.
        let p1 = pager.read_page(1).map_err(|e| e.to_string())?;
        let (header, hw) = Header::parse(&p1)?;
        if header.page_size != page_size {
            return Err(format!(
                "page 1 of the snapshot declares page size {} instead of {page_size}",
                header.page_size
            ));
        }
        if pager.from_wal(1) {
            warnings.extend(hw.into_iter().map(|w| format!("header in the WAL: {w}")));
        }
        let decoder = TextDecoder {
            encoding: header.encoding(),
            policy: o.text,
            fallback: o.fallback,
        };
        let journal_ignored = d.hot_journal();
        if journal_ignored {
            warnings.push(
                "a possibly hot rollback journal is present: the raw backend reads the database \
                 as it is on disk, without rolling back an interrupted transaction"
                    .into(),
            );
        }
        let rs = schema::read(&pager, pager.usable as usize, &decoder, o.limits);
        warnings.extend(rs.warnings);
        if !rs.errors.is_empty() {
            warnings.push(format!(
                "sqlite_schema is damaged ({}): some objects may be missing",
                rs.errors.join("; ")
            ));
        }
        Ok(RawBackend {
            pager,
            header,
            wal: wal_info,
            wal_error,
            schema: rs.schema,
            parsed: rs.parsed,
            schema_errors: rs.errors,
            warnings,
            decoder,
            limits: o.limits,
            strict: o.strict,
            pages_read: Cell::new(0),
            journal_ignored,
        })
    }

    fn empty(o: &Options, warnings: Vec<String>) -> RawBackend {
        let mut h = vec![0u8; 100];
        h[..16].copy_from_slice(crate::detect::SIGNATURE);
        h[16..18].copy_from_slice(&4096u16.to_be_bytes());
        h[18] = 1;
        h[19] = 1;
        h[21] = 64;
        h[22] = 32;
        h[23] = 32;
        let (header, _) = Header::parse(&h).expect("synthetic header");
        RawBackend {
            pager: Pager::new(None, 4096, 0, 0, None).expect("no files"),
            decoder: TextDecoder {
                encoding: header.encoding(),
                policy: o.text,
                fallback: o.fallback,
            },
            header,
            wal: None,
            wal_error: None,
            schema: Schema::default(),
            parsed: Default::default(),
            schema_errors: Vec::new(),
            warnings,
            limits: o.limits,
            strict: o.strict,
            pages_read: Cell::new(0),
            journal_ignored: false,
        }
    }

    pub fn walker(&self, root: u32, table: bool) -> Walker<'_> {
        let mut w = Walker::new(
            &self.pager,
            root,
            table,
            self.pager.usable as usize,
            self.limits,
        )
        .with_page_counter(&self.pages_read);
        w.stop_on_error = self.strict;
        w
    }

    /// Storage position in the record of each column (None for VIRTUAL
    /// generated columns, which are not stored).
    pub fn storage_map(&self, t: &Table) -> Vec<Option<usize>> {
        let n = t.columns.len();
        let mut map = vec![None; n];
        let stored = |i: usize| t.columns[i].generated != Some(Generated::Virtual);
        let mut k = 0;
        if t.without_rowid {
            let mut pk: Vec<usize> = (0..n).filter(|&i| t.columns[i].pk > 0).collect();
            pk.sort_by_key(|&i| t.columns[i].pk);
            for &i in &pk {
                map[i] = Some(k);
                k += 1;
            }
            for (i, m) in map.iter_mut().enumerate() {
                if t.columns[i].pk == 0 && stored(i) {
                    *m = Some(k);
                    k += 1;
                }
            }
        } else {
            for (i, m) in map.iter_mut().enumerate() {
                if stored(i) {
                    *m = Some(k);
                    k += 1;
                }
            }
        }
        map
    }

    fn field_value(&self, f: &Field, issue: &mut TextIssue) -> Result<Value, String> {
        Ok(match f {
            Field::Null => Value::Null,
            Field::Int(i) => Value::Integer(*i),
            Field::Real(r) => Value::Real(*r),
            Field::Blob(b) => Value::Blob(b.to_vec()),
            Field::Text(b) => {
                let (v, i) = self.decoder.decode(b)?;
                *issue = i;
                v
            }
        })
    }
}

impl Backend for RawBackend {
    fn kind(&self) -> &'static str {
        "raw"
    }

    fn schema(&self) -> &Schema {
        &self.schema
    }

    fn computes_virtual_columns(&self) -> bool {
        false
    }

    fn readable(&self, t: &Table) -> Result<(), String> {
        if t.kind == TableKind::Virtual {
            return Err(format!(
                "virtual table (module {}): its content is produced by the module, not stored in \
                 a B-tree of its own, so the raw backend cannot extract it{}",
                t.module.as_deref().unwrap_or("?"),
                if crate::model::shadow_suffixes(t.module.as_deref().unwrap_or("")).is_empty() {
                    ""
                } else {
                    " (its shadow tables are ordinary tables; use --include-internal, or the engine backend)"
                }
            ));
        }
        if t.root_page.is_none() {
            return Err("no root page".into());
        }
        Ok(())
    }

    fn scan(
        &mut self,
        t: &Table,
        limit: Option<u64>,
        sink: &mut RowSink,
    ) -> Result<ScanStats, String> {
        self.readable(t)?;
        let mut stats = ScanStats::default();
        let root = t.root_page.unwrap_or(0);
        let out_cols = t.output_columns(false);
        let map = self.storage_map(t);
        let defaults: Vec<Option<Value>> = t
            .columns
            .iter()
            .map(|c| match &c.default {
                None => Some(Value::Null),
                Some(d) => crate::sqlparse::default_literal(d),
            })
            .collect();
        if t.columns
            .iter()
            .any(|c| c.generated == Some(Generated::Virtual))
        {
            let names: Vec<&str> = t
                .columns
                .iter()
                .filter(|c| c.generated == Some(Generated::Virtual))
                .map(|c| c.name.as_str())
                .collect();
            self.warnings.push(format!(
                "{}: VIRTUAL generated column(s) {} are computed on read and not stored; the raw \
                 backend does not export them",
                t.name,
                names.join(", ")
            ));
        }
        let real_affinity: Vec<bool> = t.columns.iter().map(|c| c.affinity() == "REAL").collect();
        let mut short_records = 0u64;
        let mut long_records = 0u64;
        let mut missing_default = 0u64;
        let mut walker = Walker::new(
            &self.pager,
            root,
            !t.without_rowid,
            self.pager.usable as usize,
            self.limits,
        )
        .with_page_counter(&self.pages_read);
        walker.stop_on_error = self.strict;
        for e in walker.by_ref() {
            if limit.is_some_and(|l| stats.rows >= l) {
                stats.limited = true;
                break;
            }
            let fields = match record::decode(&e.payload) {
                Ok(f) => f,
                Err(err) => {
                    let err = err.at(e.page, 0);
                    if self.strict {
                        return Err(format!("{}: {err}", t.name));
                    }
                    stats.skipped += 1;
                    stats
                        .errors
                        .push(format!("cell {} of page {}: {err}", e.cell, e.page));
                    continue;
                }
            };
            let values: Vec<Value> = if !t.columns_known {
                let mut v = Vec::with_capacity(fields.len());
                for f in &fields {
                    let mut issue = TextIssue::None;
                    v.push(self.field_value(f, &mut issue)?);
                }
                v
            } else {
                let stored = map.iter().filter(|m| m.is_some()).count();
                if fields.len() < stored {
                    short_records += 1;
                } else if fields.len() > stored {
                    long_records += 1;
                }
                let mut v = Vec::with_capacity(out_cols.len());
                for &c in &out_cols {
                    let mut issue = TextIssue::None;
                    let mut val = match map[c].and_then(|k| fields.get(k)) {
                        Some(f) => match self.field_value(f, &mut issue) {
                            Ok(v) => v,
                            Err(err) => {
                                return Err(format!("{}.{}: {err}", t.name, t.columns[c].name));
                            }
                        },
                        None => match &defaults[c] {
                            Some(d) => d.clone(),
                            None => {
                                missing_default += 1;
                                Value::Invalid {
                                    reason: format!(
                                        "field missing from the record and DEFAULT {} is not a literal",
                                        t.columns[c].default.as_deref().unwrap_or("")
                                    ),
                                    raw: Vec::new(),
                                }
                            }
                        },
                    };
                    // SQLite stores integral REAL values as integers in
                    // columns with REAL affinity and converts them back on read.
                    if real_affinity[c]
                        && let Value::Integer(i) = val
                    {
                        val = Value::Real(i as f64);
                    }
                    if Some(c) == t.rowid_alias && val == Value::Null {
                        val = Value::Integer(e.rowid.unwrap_or(0));
                    }
                    if issue != TextIssue::None {
                        let tc = stats.text.entry(t.columns[c].name.clone()).or_default();
                        match issue {
                            TextIssue::Lossy => tc.lossy += 1,
                            TextIssue::Fallback => tc.fallback += 1,
                            TextIssue::Preserved => tc.preserved += 1,
                            TextIssue::None => {}
                        }
                    }
                    v.push(val);
                }
                v
            };
            stats.rows += 1;
            sink(Row {
                rowid: if t.without_rowid { None } else { e.rowid },
                values,
            })?;
        }
        for err in &walker.errors {
            stats.errors.push(err.to_string());
        }
        if self.strict && !stats.errors.is_empty() {
            return Err(format!("{}: {}", t.name, stats.errors.join("; ")));
        }
        if short_records > 0 {
            self.warnings.push(format!(
                "{}: {short_records} record(s) have fewer fields than the table has columns \
                 (rows written before ALTER TABLE ADD COLUMN); the missing values are the \
                 column defaults",
                t.name
            ));
        }
        if missing_default > 0 {
            self.warnings.push(format!(
                "{}: {missing_default} missing value(s) have a non-literal DEFAULT and are exported as invalid",
                t.name
            ));
        }
        if long_records > 0 {
            self.warnings.push(format!(
                "{}: {long_records} record(s) have more fields than the table has columns; \
                 the extra fields are ignored",
                t.name
            ));
        }
        Ok(stats)
    }

    fn count(&mut self, t: &Table) -> Result<u64, String> {
        self.readable(t)?;
        let w = self.walker(t.root_page.unwrap_or(0), !t.without_rowid);
        Ok(w.count() as u64)
    }

    fn take_warnings(&mut self) -> Vec<String> {
        std::mem::take(&mut self.warnings)
    }

    fn describe(&self) -> J {
        json!({
            "backend": "raw",
            "snapshot": if self.wal.as_ref().is_some_and(|w| w.commits > 0) {
                "main file + committed WAL frames (reconstructed by the raw parser)"
            } else {
                "main file as on disk"
            },
            "pageCount": self.pager.page_count,
            "encoding": self.header.encoding().name(),
            "wal": self.wal.as_ref().map(wal_json),
            "walError": self.wal_error,
            "hotJournalIgnored": self.journal_ignored,
        })
    }

    fn wal_processed(&self) -> bool {
        self.wal.as_ref().is_some_and(|w| w.commits > 0)
    }
}

pub fn wal_json(w: &wal::WalInfo) -> J {
    json!({
        "size": w.size,
        "pageSize": w.page_size,
        "checkpointSequence": w.checkpoint_sequence,
        "checksumByteOrder": if w.big_endian_checksums { "big-endian" } else { "little-endian" },
        "frames": w.frames,
        "validFrames": w.valid_frames,
        "commits": w.commits,
        "committedFrames": w.committed_frames,
        "uncommittedFrames": w.uncommitted_frames(),
        "pagesInSnapshot": w.pages,
        "databaseSizeAfterLastCommit": w.db_size,
        "validPartEnds": w.stop_reason,
    })
}
