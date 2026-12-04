//! The logical database: B+tree traversal, table discovery, row and
//! MEMO/BLOB access.
//!
//! All records of a file live in one B+tree ordered by record key:
//! `table number (u32 BE) . type byte . ...`, so each table's data rows
//! (type 0xF3, then record number BE) are contiguous and in record-number
//! order, followed by its definition blocks (0xFA) and MEMO/BLOB blocks
//! (0xFC); index entries (type = key number) come before them. Table name
//! records (key `0xFE name`) sort last.
//!
//! Normal mode walks the tree from the root page named in the header and
//! keeps only the list of leaf pages; rows are streamed from those pages on
//! demand. Recovery mode instead scans every page the header's page ranges
//! cover, like TopScan, and keeps the records found in memory.

use crate::encoding::TextEncoding;
use crate::error::{Diagnostic, Kind, Result, Severity, TpsError, err};
use crate::page::{Page, RecKind, Record, read_page, read_page_header};
use crate::schema::TableDef;
use crate::source::{SECTOR, Source, page_number};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// Resource limits for untrusted input.
pub const MAX_TREE_DEPTH: usize = 64;
pub const MAX_MEMO_BYTES: usize = 512 << 20;
const PAGE_CACHE: usize = 256;

#[derive(Default, Clone, Debug)]
pub struct TreeStats {
    pub depth: usize,
    pub branch_pages: usize,
    pub leaf_pages: usize,
    pub records: u64,
    pub compressed_pages: usize,
}

#[derive(Clone, Debug)]
pub struct Table {
    pub number: u32,
    /// Name from the table-name record; None when the file has none.
    pub stored_name: Option<String>,
    pub def: Option<TableDef>,
    pub def_error: Option<String>,
    pub def_blocks: usize,
    pub rows: u64,
    /// Entries per key/index number.
    pub key_entries: BTreeMap<u8, u64>,
    pub memo_blocks: u64,
    pub metadata_records: u64,
    pub other_records: u64,
}

impl Table {
    fn new(number: u32) -> Table {
        Table {
            number,
            stored_name: None,
            def: None,
            def_error: None,
            def_blocks: 0,
            rows: 0,
            key_entries: BTreeMap::new(),
            memo_blocks: 0,
            metadata_records: 0,
            other_records: 0,
        }
    }
}

/// Where a record lives: a page (normal mode) or an index into the
/// recovered record list.
#[derive(Clone, Copy, Debug)]
enum Loc {
    Page(u32),
    Recovered(usize),
}

/// A leaf page and the (table, type) range of its records.
#[derive(Clone, Debug)]
struct Leaf {
    page: u32,
    first: (u32, u8),
    last: (u32, u8),
}

pub struct TpsFile {
    pub path: PathBuf,
    pub src: Source,
    pub enc: TextEncoding,
    pub recovery: bool,
    pub tables: Vec<Table>,
    pub diags: Vec<Diagnostic>,
    pub stats: TreeStats,
    /// Leaf pages in key order (normal mode).
    leaves: Vec<Leaf>,
    /// Pages reached by the walk (normal mode).
    pub reachable: HashSet<u32>,
    recovered: Vec<Record>,
    /// (table, recno, memo number) -> [(sequence, location)]
    memo_locs: HashMap<(u32, u32, u8), Vec<(u16, Loc)>>,
    cache: HashMap<u32, Rc<Page>>,
}

fn sort_key(r: &Record) -> (u32, u8) {
    match r.kind() {
        RecKind::Empty => (0, 0),
        RecKind::TableName { .. } => (u32::MAX, 0xFE),
        _ => (
            crate::bytes::be32(&r.bytes, 0).unwrap_or(0),
            r.bytes.get(4).copied().unwrap_or(0),
        ),
    }
}

impl TpsFile {
    pub fn open(
        path: &Path,
        enc: TextEncoding,
        password: Option<&[u8]>,
        recovery: bool,
    ) -> Result<TpsFile> {
        let src = Source::open(path, password)?;
        let mut f = TpsFile {
            path: path.to_path_buf(),
            src,
            enc,
            recovery,
            tables: Vec::new(),
            diags: Vec::new(),
            stats: TreeStats::default(),
            leaves: Vec::new(),
            reachable: HashSet::new(),
            recovered: Vec::new(),
            memo_locs: HashMap::new(),
            cache: HashMap::new(),
        };
        f.check_header();
        if recovery {
            f.scan()?;
        } else {
            f.walk()?;
        }
        f.load()?;
        Ok(f)
    }

    fn diag(&mut self, d: Diagnostic) {
        self.diags.push(d);
    }

    fn check_header(&mut self) {
        let h = self.src.header.clone();
        if h.zero != 0 {
            self.diag(Diagnostic::new(
                Severity::Warning,
                "header",
                format!("header starts with 0x{:08x}, expected 0", h.zero),
            ));
        }
        if h.header_size != 0x200 {
            self.diag(Diagnostic::new(
                Severity::Warning,
                "header",
                format!(
                    "header size field is 0x{:x}; only 0x200 is known (the header is read as 0x200 bytes)",
                    h.header_size
                ),
            ));
        }
        for (i, &(s, e)) in h.slots.iter().enumerate() {
            if e < s {
                self.diag(Diagnostic::new(
                    Severity::Warning,
                    "header",
                    format!("page range {i} ends (page {e}) before it starts (page {s})"),
                ));
            }
        }
    }

    /// Walks the B+tree from the root, collecting leaf pages in order.
    fn walk(&mut self) -> Result<()> {
        let root = self.src.header.root;
        let mut stack: Vec<(u32, usize)> = vec![(root, 0)];
        let mut prev_key: Option<Vec<u8>> = None;
        let mut out_of_order = 0u64;
        while let Some((n, depth)) = stack.pop() {
            if depth > MAX_TREE_DEPTH {
                return err(
                    Kind::ResourceLimitExceeded,
                    format!("page tree deeper than {MAX_TREE_DEPTH} levels"),
                );
            }
            if !self.reachable.insert(n) {
                return err(
                    Kind::InvalidPageReference,
                    format!("page {n} is referenced twice in the page tree (cycle or shared page)"),
                );
            }
            let page = read_page(&mut self.src, n).map_err(|e| {
                TpsError::new(
                    e.kind,
                    format!(
                        "{}; the page tree is damaged, rerun with --recovery to scan all pages",
                        e.msg
                    ),
                )
            })?;
            self.stats.depth = self.stats.depth.max(depth + 1);
            if page.hdr.compressed() {
                self.stats.compressed_pages += 1;
            }
            if page.trailing > 0 {
                self.diag(
                    Diagnostic::new(
                        Severity::Warning,
                        "page-trailing-bytes",
                        format!("{} bytes after the last record", page.trailing),
                    )
                    .page(n),
                );
            }
            if page.hdr.level > 0 {
                self.stats.branch_pages += 1;
                for &c in page.children.iter().rev() {
                    stack.push((c, depth + 1));
                }
                continue;
            }
            self.stats.leaf_pages += 1;
            for r in &page.records {
                self.stats.records += 1;
                if let Some(p) = &prev_key
                    && p.as_slice() >= r.key()
                {
                    out_of_order += 1;
                }
                prev_key = Some(r.key().to_vec());
            }
            if let (Some(a), Some(b)) = (page.records.first(), page.records.last()) {
                self.leaves.push(Leaf {
                    page: n,
                    first: sort_key(a),
                    last: sort_key(b),
                });
            }
        }
        if out_of_order > 0 {
            self.diag(Diagnostic::new(
                Severity::Error,
                Kind::TreeOrder.code(),
                format!(
                    "{out_of_order} records are out of key order in the page tree (interrupted write?); \
                     rows may repeat or be missing -- compare with --recovery"
                ),
            ));
        }
        Ok(())
    }

    /// Recovery: reads every decodable leaf page in the header's page
    /// ranges, then sorts the records by key.
    fn scan(&mut self) -> Result<()> {
        let mut found: Vec<Record> = Vec::new();
        let mut bad = 0usize;
        let ranges = self.src.header.ranges(self.src.len);
        let mut seen_pages = HashSet::new();
        for (s, e) in ranges {
            let mut o = s;
            while o + 13 <= e {
                let mut step = SECTOR;
                if let Some(n) = page_number(o)
                    && read_page_header(&mut self.src, n).is_ok()
                {
                    match read_page(&mut self.src, n) {
                        Ok(p) => {
                            if seen_pages.insert(n) {
                                if p.hdr.level == 0 {
                                    self.stats.leaf_pages += 1;
                                    found.extend(p.records);
                                } else {
                                    self.stats.branch_pages += 1;
                                }
                            }
                            step = p.hdr.allocated().max(SECTOR);
                        }
                        Err(_) => bad += 1,
                    }
                }
                o += step;
            }
        }
        if bad > 0 {
            self.diag(Diagnostic::new(
                Severity::Warning,
                "recovery-bad-pages",
                format!("{bad} pages could not be decoded and were skipped"),
            ));
        }
        found.sort_by(|a, b| a.key().cmp(b.key()).then_with(|| a.bytes.cmp(&b.bytes)));
        let before = found.len();
        found.dedup_by(|a, b| a.bytes == b.bytes);
        let dups = before - found.len();
        let mut conflicting = 0usize;
        for w in found.windows(2) {
            if w[0].key() == w[1].key() && !w[0].key().is_empty() {
                conflicting += 1;
            }
        }
        self.diag(Diagnostic::new(
            Severity::Warning,
            "recovery",
            format!(
                "read in recovery mode: {} leaf pages scanned, {} records ({} identical copies dropped); \
                 the result may be incomplete or contain stale rows",
                self.stats.leaf_pages,
                found.len(),
                dups
            ),
        ));
        if conflicting > 0 {
            self.diag(Diagnostic::new(
                Severity::Warning,
                "recovery-conflicts",
                format!(
                    "{conflicting} records share a key with a different copy (old versions of rows); \
                     all copies are exported"
                ),
            ));
        }
        self.stats.records = found.len() as u64;
        self.recovered = found;
        Ok(())
    }

    fn page(&mut self, n: u32) -> Result<Rc<Page>> {
        if let Some(p) = self.cache.get(&n) {
            return Ok(p.clone());
        }
        if self.cache.len() >= PAGE_CACHE {
            self.cache.clear();
        }
        let p = Rc::new(read_page(&mut self.src, n)?);
        self.cache.insert(n, p.clone());
        Ok(p)
    }

    /// Calls `f` for every record (in key order) whose (table, type) range
    /// may include `want` (all records when None). `f` returns false to stop.
    fn each_record(
        &mut self,
        want: Option<(u32, u8)>,
        mut f: impl FnMut(&Record, Loc) -> Result<bool>,
    ) -> Result<()> {
        if self.recovery {
            let recs = std::mem::take(&mut self.recovered);
            let mut res = Ok(());
            for (i, r) in recs.iter().enumerate() {
                if let Some(w) = want
                    && sort_key(r) != w
                {
                    continue;
                }
                match f(r, Loc::Recovered(i)) {
                    Ok(true) => {}
                    Ok(false) => break,
                    Err(e) => {
                        res = Err(e);
                        break;
                    }
                }
            }
            self.recovered = recs;
            return res;
        }
        let leaves: Vec<u32> = self
            .leaves
            .iter()
            .filter(|l| want.is_none_or(|w| l.first <= w && w <= l.last))
            .map(|l| l.page)
            .collect();
        for n in leaves {
            // Streaming: do not cache row pages.
            let page = read_page(&mut self.src, n)?;
            for r in &page.records {
                if !f(r, Loc::Page(n))? {
                    return Ok(());
                }
            }
        }
        Ok(())
    }

    /// First pass: table names, definitions, counts and MEMO locations.
    fn load(&mut self) -> Result<()> {
        let mut tables: BTreeMap<u32, Table> = BTreeMap::new();
        let mut names: Vec<(u32, Vec<u8>)> = Vec::new();
        let mut defs: BTreeMap<u32, BTreeMap<u16, Vec<u8>>> = BTreeMap::new();
        let mut memo_locs: HashMap<(u32, u32, u8), Vec<(u16, Loc)>> = HashMap::new();
        let mut unknown: BTreeMap<String, u64> = BTreeMap::new();
        self.each_record(None, |r, loc| {
            let kind = r.kind();
            match kind {
                RecKind::Empty => {}
                RecKind::TableName { table } => names.push((table, r.key()[1..].to_vec())),
                RecKind::Data { table, .. } => {
                    tables
                        .entry(table)
                        .or_insert_with(|| Table::new(table))
                        .rows += 1
                }
                RecKind::TableDef { table, block } => {
                    let e = tables.entry(table).or_insert_with(|| Table::new(table));
                    e.def_blocks += 1;
                    defs.entry(table)
                        .or_default()
                        .insert(block, r.payload().to_vec());
                }
                RecKind::Metadata { table, .. } => {
                    tables
                        .entry(table)
                        .or_insert_with(|| Table::new(table))
                        .metadata_records += 1
                }
                RecKind::Locale { table } => {
                    tables
                        .entry(table)
                        .or_insert_with(|| Table::new(table))
                        .other_records += 1
                }
                RecKind::Memo {
                    table,
                    recno,
                    memo,
                    seq,
                } => {
                    tables
                        .entry(table)
                        .or_insert_with(|| Table::new(table))
                        .memo_blocks += 1;
                    memo_locs
                        .entry((table, recno, memo))
                        .or_default()
                        .push((seq, loc));
                }
                RecKind::Index { table, index, .. } => {
                    *tables
                        .entry(table)
                        .or_insert_with(|| Table::new(table))
                        .key_entries
                        .entry(index)
                        .or_default() += 1
                }
                RecKind::Unknown { typ } => {
                    *unknown
                        .entry(typ.map_or("short".into(), |t| format!("0x{t:02x}")))
                        .or_default() += 1
                }
            }
            Ok(true)
        })?;
        for (k, n) in unknown {
            self.diag(Diagnostic::new(
                Severity::Warning,
                "unknown-record-type",
                format!("{n} records of unknown type {k} were ignored"),
            ));
        }
        for (table, raw) in names {
            let name = self.enc.decode(&raw);
            tables
                .entry(table)
                .or_insert_with(|| Table::new(table))
                .stored_name = Some(name);
        }
        for (num, blocks) in defs {
            let t = tables.get_mut(&num).expect("table exists");
            let expected: Vec<u16> = (0..blocks.len() as u16).collect();
            let got: Vec<u16> = blocks.keys().copied().collect();
            if got != expected {
                t.def_error = Some(format!(
                    "table definition blocks {got:?} are not contiguous from 0; the definition is incomplete"
                ));
                continue;
            }
            let bytes: Vec<u8> = blocks.into_values().flatten().collect();
            match TableDef::parse(&bytes, &self.enc) {
                Ok(d) => t.def = Some(d),
                Err(e) => t.def_error = Some(e.msg),
            }
        }
        // Tables with only stray records (no definition, no name, no rows)
        // are leftovers; keep them but report.
        self.tables = tables.into_values().collect();
        let stem = self
            .path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let single = self.tables.iter().filter(|t| t.def.is_some()).count() == 1;
        let mut extra = Vec::new();
        for t in &self.tables {
            let name = display_name(t, &stem, single);
            if let Some(e) = &t.def_error {
                extra.push(
                    Diagnostic::new(
                        Severity::Error,
                        Kind::InvalidTableDefinition.code(),
                        e.clone(),
                    )
                    .table(&name),
                );
            } else if t.def.is_none() {
                extra.push(
                    Diagnostic::new(
                        Severity::Warning,
                        "no-table-definition",
                        format!(
                            "table number {} has {} rows but no table definition; its rows cannot be decoded",
                            t.number, t.rows
                        ),
                    )
                    .table(&name),
                );
            }
            if let Some(d) = &t.def {
                if d.trailing > 0 {
                    extra.push(
                        Diagnostic::new(
                            Severity::Warning,
                            "table-definition-trailing-bytes",
                            format!("{} unparsed bytes after the key definitions", d.trailing),
                        )
                        .table(&name),
                    );
                }
                for f in &d.fields {
                    if f.ftype == crate::schema::FieldType::Unknown {
                        extra.push(
                            Diagnostic::new(
                                Severity::Warning,
                                "unsupported-field-type",
                                format!(
                                    "field {} has unknown type code 0x{:02x}; exported as raw bytes",
                                    f.name, f.type_code
                                ),
                            )
                            .table(&name),
                        );
                    }
                }
                for m in &d.memos {
                    if !m.external.is_empty() {
                        extra.push(
                            Diagnostic::new(
                                Severity::Info,
                                "memo-external-name",
                                format!(
                                    "{} declares NAME('{}'); values stored in this file are read, \
                                     values in an external file are not",
                                    m.name, m.external
                                ),
                            )
                            .table(&name),
                        );
                    }
                }
            }
        }
        self.diags.extend(extra);
        self.memo_locs = memo_locs;
        Ok(())
    }

    /// Table name for output: the stored name, or the file name for a
    /// file's only unnamed table, or `TABLE<n>`.
    pub fn table_name(&self, t: &Table) -> String {
        let stem = self
            .path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let single = self.tables.iter().filter(|t| t.def.is_some()).count() == 1;
        display_name(t, &stem, single)
    }

    /// Tables that have a definition (the ones that can be exported).
    pub fn defined_tables(&self) -> Vec<usize> {
        (0..self.tables.len())
            .filter(|&i| self.tables[i].def.is_some())
            .collect()
    }

    /// Finds a table by name (case-insensitive) or number. With `None`,
    /// the only defined table.
    pub fn find_table(&self, name: Option<&str>) -> Result<usize> {
        let defined = self.defined_tables();
        let list = || {
            defined
                .iter()
                .map(|&i| self.table_name(&self.tables[i]))
                .collect::<Vec<_>>()
                .join(", ")
        };
        match name {
            None => match defined.as_slice() {
                [i] => Ok(*i),
                [] => err(
                    Kind::InvalidTableDefinition,
                    "the file has no readable table definition",
                ),
                _ => err(
                    Kind::Usage,
                    format!(
                        "the file holds {} tables ({}); choose one with --table",
                        defined.len(),
                        list()
                    ),
                ),
            },
            Some(n) => {
                for (i, t) in self.tables.iter().enumerate() {
                    if self.table_name(t).eq_ignore_ascii_case(n) || t.number.to_string() == n {
                        if t.def.is_none() {
                            return err(
                                Kind::InvalidTableDefinition,
                                format!("table {n} has no readable definition"),
                            );
                        }
                        return Ok(i);
                    }
                }
                err(
                    Kind::Usage,
                    format!("no table named {n} (tables: {})", list()),
                )
            }
        }
    }

    /// Streams the data rows of table `ti`: `f(record number, payload)`.
    pub fn rows(
        &mut self,
        ti: usize,
        mut f: impl FnMut(&mut Self, u32, &[u8]) -> Result<bool>,
    ) -> Result<()> {
        let table = self.tables[ti].number;
        // Collect per leaf, then call back without holding the page borrow.
        let mut batch: Vec<(u32, Vec<u8>)> = Vec::new();
        let mut stop = false;
        if self.recovery {
            let recs = std::mem::take(&mut self.recovered);
            for r in &recs {
                if let RecKind::Data { table: t, recno } = r.kind()
                    && t == table
                {
                    batch.push((recno, r.payload().to_vec()));
                }
            }
            self.recovered = recs;
            for (n, p) in batch {
                if !f(self, n, &p)? {
                    break;
                }
            }
            return Ok(());
        }
        let want = (table, 0xF3);
        let leaves: Vec<u32> = self
            .leaves
            .iter()
            .filter(|l| l.first <= want && want <= l.last)
            .map(|l| l.page)
            .collect();
        for n in leaves {
            let page = read_page(&mut self.src, n)?;
            for r in &page.records {
                if let RecKind::Data { table: t, recno } = r.kind()
                    && t == table
                {
                    batch.push((recno, r.payload().to_vec()));
                }
            }
            drop(page);
            for (recno, p) in batch.drain(..) {
                if !f(self, recno, &p)? {
                    stop = true;
                    break;
                }
            }
            if stop {
                break;
            }
        }
        Ok(())
    }

    /// The stored bytes of MEMO/BLOB number `memo` of a row, blocks joined
    /// in sequence order. Ok(None) when the row has no value.
    pub fn memo_bytes(&mut self, table: u32, recno: u32, memo: u8) -> Result<Option<Vec<u8>>> {
        let Some(locs) = self.memo_locs.get(&(table, recno, memo)).cloned() else {
            return Ok(None);
        };
        let mut blocks: BTreeMap<u16, Vec<u8>> = BTreeMap::new();
        let mut total = 0usize;
        for (seq, loc) in locs {
            let found: Vec<Vec<u8>> = match loc {
                Loc::Recovered(i) => vec![self.recovered[i].payload().to_vec()],
                Loc::Page(n) => {
                    let p = self.page(n)?;
                    p.records
                        .iter()
                        .filter(|r| {
                            r.kind()
                                == RecKind::Memo {
                                    table,
                                    recno,
                                    memo,
                                    seq,
                                }
                        })
                        .map(|r| r.payload().to_vec())
                        .collect()
                }
            };
            for b in found {
                total += b.len();
                if total > MAX_MEMO_BYTES {
                    return err(
                        Kind::ResourceLimitExceeded,
                        format!("MEMO/BLOB of record {recno} exceeds {MAX_MEMO_BYTES} bytes"),
                    );
                }
                blocks.entry(seq).or_insert(b);
            }
        }
        for (i, s) in blocks.keys().enumerate() {
            if *s as usize != i {
                return err(
                    Kind::InvalidMemo,
                    format!(
                        "MEMO/BLOB {memo} of record {recno} is incomplete: block {i} is missing"
                    ),
                );
            }
        }
        Ok(Some(blocks.into_values().flatten().collect()))
    }

    /// All MEMO/BLOB values stored for `table`: (recno, memo number) pairs.
    pub fn memo_keys(&self, table: u32) -> Vec<(u32, u8)> {
        let mut v: Vec<(u32, u8)> = self
            .memo_locs
            .keys()
            .filter(|k| k.0 == table)
            .map(|k| (k.1, k.2))
            .collect();
        v.sort();
        v
    }

    /// Scans the page ranges for page headers whose self-offset matches,
    /// returning (page number, level, record count, decodes?).
    pub fn scan_pages(&mut self) -> Vec<(u32, u8, u16, std::result::Result<(), String>)> {
        let mut out = Vec::new();
        for (s, e) in self.src.header.ranges(self.src.len) {
            let mut o = s;
            while o + 13 <= e {
                let mut step = SECTOR;
                if let Some(n) = page_number(o)
                    && let Ok(h) = read_page_header(&mut self.src, n)
                {
                    let res = read_page(&mut self.src, n).map(|_| ()).map_err(|e| e.msg);
                    if res.is_ok() {
                        step = h.allocated().max(SECTOR);
                    }
                    out.push((n, h.level, h.count, res));
                }
                o += step;
            }
        }
        out
    }

    /// Low-level: every record of the file, for `verify`.
    pub fn for_each_record(&mut self, mut f: impl FnMut(&Record) -> bool) -> Result<()> {
        self.each_record(None, |r, _| Ok(f(r)))
    }
}

fn display_name(t: &Table, stem: &str, single: bool) -> String {
    match &t.stored_name {
        // Clarion writes "UNNAMED" for a file's default table.
        Some(n) if !n.is_empty() && !(single && n.eq_ignore_ascii_case("UNNAMED")) => n.clone(),
        _ if single && t.def.is_some() => stem.to_string(),
        _ => format!("TABLE{}", t.number),
    }
}

/// MEMO text: decoded, trailing NULs and spaces removed (the stored value
/// is padded).
pub fn memo_text(b: &[u8], enc: &TextEncoding) -> String {
    let end = b
        .iter()
        .rposition(|&c| c != 0 && c != b' ')
        .map_or(0, |i| i + 1);
    enc.decode(&b[..end])
}

/// BLOB bytes: a little-endian u32 length, then the data.
pub fn blob_bytes(b: &[u8]) -> std::result::Result<Vec<u8>, String> {
    let n = crate::bytes::le32(b, 0).ok_or("BLOB shorter than its 4-byte length")? as usize;
    if n > b.len() - 4 {
        return Err(format!(
            "BLOB is truncated: {n} bytes declared, {} stored",
            b.len() - 4
        ));
    }
    Ok(b[4..4 + n].to_vec())
}
