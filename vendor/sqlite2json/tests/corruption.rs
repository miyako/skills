//! Damaged files: targeted corruptions must be reported, never panic, and
//! never be passed off as complete; a mutation run over valid fixtures
//! must not panic either.

mod common;

use common::*;
use rusqlite::{Connection, params};
use sqlite2json::backend::{self, Backend, BackendChoice, Options};
use sqlite2json::raw::RawBackend;
use std::path::Path;

fn base(t: &Tmp) -> std::path::PathBuf {
    let p = t.path("base.db");
    make_db(
        &p,
        "PRAGMA page_size=512;",
        "CREATE TABLE t(id INTEGER PRIMARY KEY, s TEXT, b BLOB);
         CREATE TABLE w(k TEXT PRIMARY KEY, v) WITHOUT ROWID;
         CREATE INDEX ix ON t(s);",
    );
    let c = Connection::open(&p).unwrap();
    c.execute_batch("BEGIN").unwrap();
    for i in 0..300 {
        c.execute(
            "INSERT INTO t(s, b) VALUES(?1, ?2)",
            params![
                format!("row {i} {}", "s".repeat(i % 70)),
                vec![i as u8; (i * 11) % 1500]
            ],
        )
        .unwrap();
        c.execute(
            "INSERT INTO w VALUES(?1, ?2)",
            params![format!("k{i:04}"), i as i64],
        )
        .unwrap();
    }
    c.execute_batch("COMMIT").unwrap();
    c.execute("DELETE FROM t WHERE id % 7 = 0", []).unwrap();
    drop(c);
    p
}

/// Reads everything with the raw backend; returns (rows, complete).
fn read_raw(p: &Path, strict: bool) -> Result<(u64, bool), String> {
    let o = Options {
        backend: BackendChoice::Raw,
        strict,
        ..Default::default()
    };
    let mut op = backend::open(p, &o)?;
    let tables = op.backend.schema().tables.clone();
    let mut rows = 0;
    let mut complete = true;
    for t in &tables {
        if op.backend.readable(t).is_err() {
            continue;
        }
        let s = op.backend.scan(t, None, &mut |_| Ok(()))?;
        rows += s.rows;
        complete &= s.complete();
    }
    let d = sqlite2json::detect::detect(p, true)?;
    if let Ok(rb) = RawBackend::open(p, &d, &o) {
        let _ = sqlite2json::raw::verify::verify(&rb);
    }
    Ok((rows, complete))
}

fn raw_verify_ok(p: &Path) -> bool {
    let d = sqlite2json::detect::detect(p, true).unwrap();
    let rb = RawBackend::open(p, &d, &Default::default()).unwrap();
    rb.schema_errors.is_empty() && sqlite2json::raw::verify::verify(&rb).iter().all(|c| c.ok)
}

fn page_of(p: &Path, table: &str) -> (u32, usize) {
    let d = sqlite2json::detect::detect(p, true).unwrap();
    let rb = RawBackend::open(p, &d, &Default::default()).unwrap();
    let t = rb.schema.table(table).unwrap();
    (t.root_page.unwrap(), rb.pager.page_size as usize)
}

fn patch(p: &Path, off: usize, bytes: &[u8]) {
    let mut b = std::fs::read(p).unwrap();
    b[off..off + bytes.len()].copy_from_slice(bytes);
    std::fs::write(p, b).unwrap();
}

#[test]
fn baseline_is_valid() {
    let t = Tmp::new("c-base");
    let p = base(&t);
    assert!(raw_verify_ok(&p));
    let (rows, complete) = read_raw(&p, false).unwrap();
    assert!(complete);
    assert_eq!(rows, 300 - 42 + 300);
}

#[test]
fn truncated_and_invalid_headers() {
    let t = Tmp::new("c-header");
    let p = base(&t);
    let b = std::fs::read(&p).unwrap();
    let q = t.path("short.db");
    std::fs::write(&q, &b[..60]).unwrap();
    assert!(backend::open(&q, &Options::default()).is_err());
    std::fs::write(&q, &b[..600]).unwrap();
    // Readable header, missing pages: errors, not panics, not complete.
    if let Ok((_, complete)) = read_raw(&q, false) {
        assert!(!complete);
    }
    let mut bad = b.clone();
    bad[16..18].copy_from_slice(&1000u16.to_be_bytes());
    std::fs::write(&q, &bad).unwrap();
    assert!(backend::open(&q, &opts(BackendChoice::Raw)).is_err());
    let mut bad = b.clone();
    bad[0] = b'X';
    std::fs::write(&q, &bad).unwrap();
    let e = backend::open(&q, &Options::default()).err().unwrap();
    assert!(e.contains("not an SQLite"), "{e}");
}

#[test]
fn invalid_child_pointer_and_cycle() {
    let t = Tmp::new("c-child");
    let p = base(&t);
    let (root, ps) = page_of(&p, "t");
    let off = (root as usize - 1) * ps;
    let b = std::fs::read(&p).unwrap();
    assert_eq!(b[off], 0x05, "root of t is an interior page");
    // Right-most child beyond the end of the file.
    let q = t.path("child.db");
    std::fs::copy(&p, &q).unwrap();
    patch(&q, off + 8, &999_999u32.to_be_bytes());
    let (_, complete) = read_raw(&q, false).unwrap();
    assert!(!complete);
    assert!(!raw_verify_ok(&q));
    assert!(read_raw(&q, true).is_err(), "--strict stops");
    // Right-most child pointing back to the root: a cycle.
    std::fs::copy(&p, &q).unwrap();
    patch(&q, off + 8, &root.to_be_bytes());
    let (_, complete) = read_raw(&q, false).unwrap();
    assert!(!complete);
    assert!(!raw_verify_ok(&q));
}

#[test]
fn invalid_cell_offset_and_serial_type() {
    let t = Tmp::new("c-cell");
    let p = base(&t);
    let (root, ps) = page_of(&p, "w");
    let b = std::fs::read(&p).unwrap();
    // A leaf page of w (index B-tree leaf, 0x0A).
    let d = sqlite2json::detect::detect(&p, true).unwrap();
    let rb = RawBackend::open(&p, &d, &Default::default()).unwrap();
    let mut wk = rb.walker(root, false);
    for _ in wk.by_ref() {}
    let leaf = *wk
        .btree_pages
        .iter()
        .find(|&&pg| b[(pg as usize - 1) * ps] == 0x0A)
        .expect("a leaf page") as usize;
    drop(wk);
    let off = (leaf - 1) * ps;
    let q = t.path("cell.db");
    std::fs::copy(&p, &q).unwrap();
    patch(&q, off + 8, &0xFFF0u16.to_be_bytes()); // first cell pointer out of the page
    let (_, complete) = read_raw(&q, false).unwrap();
    assert!(!complete);
    // Reserved serial type 10 in the first record of the leaf.
    std::fs::copy(&p, &q).unwrap();
    let cell = u16::from_be_bytes([b[off + 8], b[off + 9]]) as usize;
    // index leaf cell: payload size varint (1 byte here), then the record
    // header: header size, serial types.
    patch(&q, off + cell + 2, &[10]);
    let (_, complete) = read_raw(&q, false).unwrap();
    assert!(!complete);
    assert!(!raw_verify_ok(&q));
}

#[test]
fn broken_overflow_chain_and_freelist() {
    let t = Tmp::new("c-ovfl");
    let p = base(&t);
    let b = std::fs::read(&p).unwrap();
    let ps = 512;
    let d = sqlite2json::detect::detect(&p, true).unwrap();
    let rb = RawBackend::open(&p, &d, &Default::default()).unwrap();
    let tt = rb.schema.table("t").unwrap();
    let mut w = rb.walker(tt.root_page.unwrap(), true);
    for _ in w.by_ref() {}
    // An overflow page that is not the last of its chain.
    let ovfl = *w
        .overflow_pages
        .iter()
        .find(|&&pg| {
            let o = (pg as usize - 1) * ps;
            u32::from_be_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) != 0
        })
        .expect("a chain of two overflow pages") as usize;
    drop(w);
    let q = t.path("ovfl.db");
    std::fs::copy(&p, &q).unwrap();
    // Point the overflow page at itself: a cycle.
    patch(&q, (ovfl - 1) * ps, &(ovfl as u32).to_be_bytes());
    let (_, complete) = read_raw(&q, false).unwrap();
    assert!(!complete);
    // End the chain early.
    std::fs::copy(&p, &q).unwrap();
    patch(&q, (ovfl - 1) * ps, &0u32.to_be_bytes());
    let (_, complete) = read_raw(&q, false).unwrap();
    assert!(!complete);
    // Freelist count that does not match.
    let h = rb.header.freelist_count;
    assert!(h > 0, "the fixture has free pages");
    std::fs::copy(&p, &q).unwrap();
    patch(&q, 36, &(h + 5).to_be_bytes());
    assert!(!raw_verify_ok(&q));
}

#[test]
fn huge_payload_is_limited() {
    let t = Tmp::new("c-limit");
    let p = base(&t);
    let o = Options {
        backend: BackendChoice::Raw,
        limits: sqlite2json::raw::btree::Limits {
            max_payload: 100,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut op = backend::open(&p, &o).unwrap();
    let tt = op.backend.schema().table("t").unwrap().clone();
    let s = op.backend.scan(&tt, None, &mut |_| Ok(())).unwrap();
    assert!(!s.complete());
    assert!(
        s.errors.iter().any(|e| e.contains("LimitExceeded")),
        "{:?}",
        s.errors
    );
}

#[test]
fn mutation_run_never_panics() {
    let t = Tmp::new("c-mutate");
    let p = base(&t);
    let orig = std::fs::read(&p).unwrap();
    let q = t.path("m.db");
    let mut r = Lcg(0x5eed);
    let n = if cfg!(debug_assertions) { 600 } else { 2000 };
    for i in 0..n {
        let mut b = orig.clone();
        let flips = 1 + r.below(8);
        for _ in 0..flips {
            // Half the mutations hit the header and page headers.
            let pos = if r.below(2) == 0 {
                let page = r.below((b.len() / 512) as u64) as usize;
                page * 512 + r.below(if page == 0 { 120 } else { 16 }) as usize
            } else {
                r.below(b.len() as u64) as usize
            };
            b[pos] = r.next() as u8;
        }
        if i % 10 == 0 {
            b.truncate(r.below(b.len() as u64) as usize);
        }
        std::fs::write(&q, &b).unwrap();
        let _ = read_raw(&q, false);
        if i % 20 == 0 {
            // The engine must cope too (SQLite reports corruption).
            if let Ok(mut op) = backend::open(&q, &opts(BackendChoice::Engine)) {
                let tables = op.backend.schema().tables.clone();
                for tb in &tables {
                    let _ = op.backend.scan(tb, None, &mut |_| Ok(()));
                }
            }
        }
    }
}

#[test]
fn mutated_wal_never_panics() {
    let t = Tmp::new("c-walmut");
    let p = t.path("live.db");
    let c = Connection::open(&p).unwrap();
    c.execute_batch(
        "PRAGMA journal_mode=WAL; PRAGMA wal_autocheckpoint=0; PRAGMA page_size=512;
         CREATE TABLE t(x TEXT);",
    )
    .unwrap();
    for i in 0..50 {
        c.execute("INSERT INTO t VALUES(?1)", params!["v".repeat(i * 13)])
            .unwrap();
    }
    let db = std::fs::read(&p).unwrap();
    let mut wp = p.as_os_str().to_os_string();
    wp.push("-wal");
    let wal = std::fs::read(std::path::PathBuf::from(&wp)).unwrap();
    drop(c);
    let q = t.path("m.db");
    let mut qw = q.as_os_str().to_os_string();
    qw.push("-wal");
    let mut r = Lcg(42);
    for i in 0..400 {
        let mut w = wal.clone();
        for _ in 0..1 + r.below(4) {
            let pos = r.below(w.len() as u64) as usize;
            w[pos] = r.next() as u8;
        }
        if i % 7 == 0 {
            w.truncate(r.below(w.len() as u64) as usize);
        }
        std::fs::write(&q, &db).unwrap();
        std::fs::write(std::path::PathBuf::from(&qw), &w).unwrap();
        let _ = read_raw(&q, false);
    }
}

#[allow(dead_code)]
fn unused(_: &dyn Backend) {}
