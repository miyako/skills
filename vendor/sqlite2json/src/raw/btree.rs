//! B-tree pages, cells, payloads with overflow chains, and an iterative
//! in-order traversal with depth, page-count and cycle limits.

use super::error::{ErrorKind, RawError, Result};
use super::pager::PageSource;
use super::varint::read_varint;
use std::collections::HashSet;
use std::rc::Rc;

pub const INTERIOR_INDEX: u8 = 0x02;
pub const INTERIOR_TABLE: u8 = 0x05;
pub const LEAF_INDEX: u8 = 0x0A;
pub const LEAF_TABLE: u8 = 0x0D;

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub max_depth: u32,
    pub max_pages: u64,
    pub max_payload: u64,
}

impl Default for Limits {
    fn default() -> Limits {
        Limits {
            max_depth: 64,
            max_pages: u64::MAX,
            max_payload: 2_147_483_647,
        }
    }
}

fn be16(b: &[u8], o: usize) -> usize {
    u16::from_be_bytes([b[o], b[o + 1]]) as usize
}
fn be32(b: &[u8], o: usize) -> u32 {
    u32::from_be_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

/// A parsed B-tree page header with its cell pointer array validated.
#[derive(Debug)]
pub struct BtPage {
    pub no: u32,
    pub data: Vec<u8>,
    pub kind: u8,
    pub first_freeblock: usize,
    pub ncells: usize,
    pub content_start: usize,
    pub fragmented: u8,
    pub right: u32,
    /// Offset of the B-tree header (100 on page 1).
    pub hdr: usize,
    pub usable: usize,
    cells: Vec<usize>,
}

impl BtPage {
    pub fn parse(no: u32, data: Vec<u8>, usable: usize) -> Result<BtPage> {
        let hdr = if no == 1 { 100 } else { 0 };
        let err = |m: String| Err(RawError::new(ErrorKind::InvalidBtreePage, m).at(no, hdr));
        if data.len() < hdr + 12 || usable > data.len() {
            return err("page too small".into());
        }
        let kind = data[hdr];
        let interior = match kind {
            INTERIOR_INDEX | INTERIOR_TABLE => true,
            LEAF_INDEX | LEAF_TABLE => false,
            k => return err(format!("page type {k:#04x} is not a B-tree page")),
        };
        let hsize = if interior { 12 } else { 8 };
        let ncells = be16(&data, hdr + 3);
        let ptr_end = hdr + hsize + 2 * ncells;
        if ptr_end > usable {
            return err(format!("{ncells} cells do not fit in the page"));
        }
        let mut content_start = be16(&data, hdr + 5);
        if content_start == 0 {
            content_start = 65536;
        }
        let mut cells = Vec::with_capacity(ncells);
        for i in 0..ncells {
            let off = be16(&data, hdr + hsize + 2 * i);
            if off < ptr_end || off + 4 > usable {
                return err(format!(
                    "cell {i} offset {off} is outside the cell content area"
                ));
            }
            cells.push(off);
        }
        Ok(BtPage {
            no,
            kind,
            first_freeblock: be16(&data, hdr + 1),
            ncells,
            content_start,
            fragmented: data[hdr + 7],
            right: if interior { be32(&data, hdr + 8) } else { 0 },
            hdr,
            usable,
            cells,
            data,
        })
    }

    pub fn is_leaf(&self) -> bool {
        self.kind == LEAF_INDEX || self.kind == LEAF_TABLE
    }
    pub fn is_table(&self) -> bool {
        self.kind == LEAF_TABLE || self.kind == INTERIOR_TABLE
    }
    pub fn cell_offset(&self, i: usize) -> usize {
        self.cells[i]
    }

    /// Left child page of interior cell `i`.
    pub fn left_child(&self, i: usize) -> u32 {
        be32(&self.data, self.cells[i])
    }

    /// Rowid key of a table interior cell.
    pub fn interior_rowid(&self, i: usize) -> Result<i64> {
        let off = self.cells[i] + 4;
        let (v, _) = read_varint(&self.data[off..self.usable]).map_err(|e| e.at(self.no, off))?;
        Ok(v as i64)
    }

    /// Checks the freeblock list (offsets increasing, within the page,
    /// no loop) and returns the free bytes it holds.
    pub fn freeblocks(&self) -> Result<usize> {
        let mut off = self.first_freeblock;
        let mut total = 0;
        let mut last = 0;
        let mut n = 0;
        while off != 0 {
            if off <= last || off + 4 > self.usable || n > self.usable / 4 {
                return Err(RawError::new(
                    ErrorKind::InvalidBtreePage,
                    format!("freeblock at {off} is out of order or out of bounds"),
                )
                .at(self.no, off));
            }
            let size = be16(&self.data, off + 2);
            if size < 4 || off + size > self.usable {
                return Err(RawError::new(
                    ErrorKind::InvalidBtreePage,
                    format!("freeblock at {off} has invalid size {size}"),
                )
                .at(self.no, off));
            }
            total += size;
            last = off;
            n += 1;
            off = be16(&self.data, off);
        }
        Ok(total)
    }
}

/// Bytes of payload stored in the cell itself (fileformat section 1.6).
pub fn local_payload(p: u64, usable: usize, table_leaf: bool) -> usize {
    let u = usable as u64;
    let x = if table_leaf {
        u - 35
    } else {
        (u - 12) * 64 / 255 - 23
    };
    if p <= x {
        return p as usize;
    }
    let m = (u - 12) * 32 / 255 - 23;
    let k = m + (p - m) % (u - 4);
    if k <= x { k as usize } else { m as usize }
}

/// A decoded cell: the rowid (table B-trees), the complete payload, and
/// the overflow pages it used.
#[derive(Debug)]
pub struct Cell {
    pub rowid: Option<i64>,
    pub payload: Vec<u8>,
    pub overflow: Vec<u32>,
    /// Overflow chain continues after the payload is complete.
    pub overflow_excess: bool,
}

/// Reads cell `i` of a leaf page or an index interior page.
pub fn read_cell(src: &dyn PageSource, pg: &BtPage, i: usize, lim: &Limits) -> Result<Cell> {
    let mut off = pg.cell_offset(i);
    let at = |e: RawError, o: usize| e.at(pg.no, o);
    if pg.kind == INTERIOR_INDEX {
        off += 4;
    }
    let (p, n) = read_varint(&pg.data[off..pg.usable]).map_err(|e| at(e, off))?;
    off += n;
    let mut rowid = None;
    if pg.kind == LEAF_TABLE {
        let (r, n) = read_varint(&pg.data[off..pg.usable]).map_err(|e| at(e, off))?;
        rowid = Some(r as i64);
        off += n;
    } else if pg.kind == INTERIOR_TABLE {
        return Err(RawError::new(
            ErrorKind::InvalidBtreePage,
            "table interior cells have no payload",
        )
        .page(pg.no));
    }
    if p > lim.max_payload {
        return Err(RawError::new(
            ErrorKind::LimitExceeded,
            format!(
                "payload of {p} bytes exceeds --max-payload {}",
                lim.max_payload
            ),
        )
        .at(pg.no, off));
    }
    let local = local_payload(p, pg.usable, pg.kind == LEAF_TABLE);
    if off + local > pg.usable {
        return Err(RawError::new(
            ErrorKind::InvalidRecord,
            format!("local payload of {local} bytes runs past the end of the page"),
        )
        .at(pg.no, off));
    }
    let mut payload = Vec::with_capacity((p as usize).min(1 << 20));
    payload.extend_from_slice(&pg.data[off..off + local]);
    let mut cell = Cell {
        rowid,
        payload,
        overflow: Vec::new(),
        overflow_excess: false,
    };
    if local as u64 == p {
        return Ok(cell);
    }
    let ptr = off + local;
    if ptr + 4 > pg.usable {
        return Err(RawError::new(
            ErrorKind::InvalidOverflowChain,
            "overflow pointer outside the page",
        )
        .at(pg.no, ptr));
    }
    let mut next = be32(&pg.data, ptr);
    let mut remaining = p - local as u64;
    let per = (pg.usable - 4) as u64;
    let mut seen = HashSet::new();
    while remaining > 0 {
        if next == 0 {
            return Err(RawError::new(
                ErrorKind::InvalidOverflowChain,
                format!("overflow chain ends with {remaining} payload bytes missing"),
            )
            .at(pg.no, ptr));
        }
        if !seen.insert(next) {
            return Err(RawError::new(
                ErrorKind::CyclicStructure,
                format!("overflow chain loops back to page {next}"),
            )
            .at(pg.no, ptr));
        }
        let data = src.read_page(next).map_err(|e| {
            RawError::new(
                ErrorKind::InvalidOverflowChain,
                format!("overflow page {next}: {e}"),
            )
            .at(pg.no, ptr)
        })?;
        cell.overflow.push(next);
        let take = remaining.min(per) as usize;
        cell.payload.extend_from_slice(&data[4..4 + take]);
        remaining -= take as u64;
        next = be32(&data, 0);
    }
    cell.overflow_excess = next != 0;
    Ok(cell)
}

/// One entry of a B-tree in key order.
#[derive(Debug)]
pub struct Entry {
    pub rowid: Option<i64>,
    pub payload: Vec<u8>,
    pub page: u32,
    pub cell: usize,
}

enum Frame {
    Visit(u32, u32),
    Cells(Rc<BtPage>, usize),
    /// Interior cell of an index B-tree: its key is emitted between the
    /// left subtree and the next one.
    IndexKey(Rc<BtPage>, usize),
}

/// In-order traversal of a table or index B-tree. Structural errors are
/// collected in `errors`; the damaged subtree is skipped and traversal
/// continues (or stops, when `stop_on_error`).
pub struct Walker<'a> {
    src: &'a dyn PageSource,
    lim: Limits,
    usable: usize,
    table: bool,
    stack: Vec<Frame>,
    pub visited: HashSet<u32>,
    pub btree_pages: Vec<u32>,
    pub overflow_pages: Vec<u32>,
    pub errors: Vec<RawError>,
    pub notes: Vec<String>,
    pub stop_on_error: bool,
    last_rowid: Option<i64>,
    pub depth: u32,
    pages_global: Option<&'a std::cell::Cell<u64>>,
}

impl<'a> Walker<'a> {
    pub fn new(
        src: &'a dyn PageSource,
        root: u32,
        table: bool,
        usable: usize,
        lim: Limits,
    ) -> Walker<'a> {
        Walker {
            src,
            lim,
            usable,
            table,
            stack: vec![Frame::Visit(root, 1)],
            visited: HashSet::new(),
            btree_pages: Vec::new(),
            overflow_pages: Vec::new(),
            errors: Vec::new(),
            notes: Vec::new(),
            stop_on_error: false,
            last_rowid: None,
            depth: 0,
            pages_global: None,
        }
    }

    /// Shares a page counter across walkers for --max-pages.
    pub fn with_page_counter(mut self, c: &'a std::cell::Cell<u64>) -> Self {
        self.pages_global = Some(c);
        self
    }

    fn fail(&mut self, e: RawError) {
        self.errors.push(e);
        if self.stop_on_error {
            self.stack.clear();
        }
    }

    fn visit(&mut self, no: u32, depth: u32) {
        if depth > self.lim.max_depth {
            self.fail(
                RawError::new(
                    ErrorKind::LimitExceeded,
                    format!("B-tree deeper than --max-depth {}", self.lim.max_depth),
                )
                .page(no),
            );
            return;
        }
        if !self.visited.insert(no) {
            self.fail(
                RawError::new(
                    ErrorKind::CyclicStructure,
                    format!("page {no} is referenced twice in the same B-tree"),
                )
                .page(no),
            );
            return;
        }
        if let Some(c) = self.pages_global {
            c.set(c.get() + 1);
            if c.get() > self.lim.max_pages {
                self.fail(RawError::new(
                    ErrorKind::LimitExceeded,
                    format!("more than --max-pages {} pages read", self.lim.max_pages),
                ));
                self.stack.clear();
                return;
            }
        }
        self.depth = self.depth.max(depth);
        let pg = match self
            .src
            .read_page(no)
            .and_then(|d| BtPage::parse(no, d, self.usable))
        {
            Ok(p) => p,
            Err(e) => return self.fail(e),
        };
        if pg.is_table() != self.table {
            return self.fail(
                RawError::new(
                    ErrorKind::InvalidBtreePage,
                    format!(
                        "{} page in a {} B-tree",
                        if pg.is_table() { "table" } else { "index" },
                        if self.table { "table" } else { "index" }
                    ),
                )
                .page(no),
            );
        }
        self.btree_pages.push(no);
        let pg = Rc::new(pg);
        if pg.is_leaf() {
            self.stack.push(Frame::Cells(pg, 0));
            return;
        }
        if pg.right == 0 {
            return self.fail(
                RawError::new(
                    ErrorKind::InvalidPageReference,
                    "right-most child is page 0",
                )
                .page(no),
            );
        }
        self.stack.push(Frame::Visit(pg.right, depth + 1));
        for i in (0..pg.ncells).rev() {
            if !self.table {
                self.stack.push(Frame::IndexKey(pg.clone(), i));
            }
            let child = pg.left_child(i);
            if child == 0 {
                self.fail(
                    RawError::new(
                        ErrorKind::InvalidPageReference,
                        format!("cell {i} child is page 0"),
                    )
                    .page(no),
                );
                continue;
            }
            self.stack.push(Frame::Visit(child, depth + 1));
        }
    }
}

impl Iterator for Walker<'_> {
    type Item = Entry;

    fn next(&mut self) -> Option<Entry> {
        loop {
            match self.stack.pop()? {
                Frame::Visit(no, depth) => self.visit(no, depth),
                Frame::Cells(pg, i) | Frame::IndexKey(pg, i) if i >= pg.ncells => {}
                Frame::Cells(pg, i) => {
                    if i + 1 < pg.ncells {
                        self.stack.push(Frame::Cells(pg.clone(), i + 1));
                    }
                    match read_cell(self.src, &pg, i, &self.lim) {
                        Ok(c) => {
                            self.overflow_pages.extend(&c.overflow);
                            if c.overflow_excess {
                                self.notes.push(format!(
                                    "page {} cell {i}: overflow chain longer than the payload",
                                    pg.no
                                ));
                            }
                            if let Some(r) = c.rowid {
                                if self.last_rowid.is_some_and(|l| r <= l) {
                                    self.fail(
                                        RawError::new(
                                            ErrorKind::InvalidBtreePage,
                                            format!("rowid {r} out of order"),
                                        )
                                        .page(pg.no),
                                    );
                                }
                                self.last_rowid = Some(r);
                            }
                            return Some(Entry {
                                rowid: c.rowid,
                                payload: c.payload,
                                page: pg.no,
                                cell: i,
                            });
                        }
                        Err(e) => self.fail(e),
                    }
                }
                Frame::IndexKey(pg, i) => match read_cell(self.src, &pg, i, &self.lim) {
                    Ok(c) => {
                        self.overflow_pages.extend(&c.overflow);
                        return Some(Entry {
                            rowid: None,
                            payload: c.payload,
                            page: pg.no,
                            cell: i,
                        });
                    }
                    Err(e) => self.fail(e),
                },
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_sizes() {
        // 4096-byte pages: table leaf X = 4061, M = 489; index X = 1002.
        assert_eq!(local_payload(100, 4096, true), 100);
        assert_eq!(local_payload(4061, 4096, true), 4061);
        let p = 5000u64;
        let k = 489 + (p - 489) % 4092;
        assert_eq!(local_payload(p, 4096, true), k as usize);
        assert_eq!(local_payload(1002, 4096, false), 1002);
        let p = 1003u64;
        let k = 489 + (p - 489) % 4092; // 1003 > X=1002 -> M
        assert!(k > 1002);
        assert_eq!(local_payload(p, 4096, false), 489);
        // 512-byte pages.
        assert_eq!(local_payload(477, 512, true), 477);
        assert_eq!(local_payload(10_000, 512, true), {
            let m = (500 * 32 / 255 - 23) as u64;
            let k = m + (10_000 - m) % 508;
            if k <= 477 { k as usize } else { m as usize }
        });
    }
}
