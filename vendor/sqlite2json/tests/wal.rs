//! Write-ahead log fixtures: the database and its -wal file are copied
//! while the writing connection is still open (closing it would
//! checkpoint), then read by both backends.

mod common;

use common::*;
use rusqlite::{Connection, params};
use sqlite2json::backend::{self, BackendChoice, Options, WalMode};
use std::path::{Path, PathBuf};

fn writer(dir: &Tmp) -> (Connection, PathBuf) {
    let p = dir.path("live.db");
    let c = Connection::open(&p).unwrap();
    c.execute_batch(
        "PRAGMA journal_mode=WAL; PRAGMA wal_autocheckpoint=0; PRAGMA page_size=1024;
         CREATE TABLE t(id INTEGER PRIMARY KEY, v TEXT, n REAL);
         CREATE INDEX ix ON t(v);",
    )
    .unwrap();
    (c, p)
}

/// Copies the database and its WAL (as they are now) to `name`.
fn snapshot_copy(dir: &Tmp, live: &Path, name: &str) -> PathBuf {
    let d = dir.path(name);
    std::fs::copy(live, &d).unwrap();
    let mut w = live.as_os_str().to_os_string();
    w.push("-wal");
    let mut dw = d.as_os_str().to_os_string();
    dw.push("-wal");
    std::fs::copy(PathBuf::from(w), PathBuf::from(dw)).unwrap();
    d
}

fn wal_of(p: &Path) -> PathBuf {
    let mut w = p.as_os_str().to_os_string();
    w.push("-wal");
    PathBuf::from(w)
}

fn rows(p: &Path, b: BackendChoice, wal: WalMode) -> u64 {
    let o = Options {
        backend: b,
        wal,
        ..Default::default()
    };
    let mut op = backend::open(p, &o).unwrap();
    let Some(t) = op.backend.schema().table("t").cloned() else {
        return 0;
    };
    op.backend.count(&t).unwrap()
}

fn insert(c: &Connection, from: i64, n: i64) {
    c.execute_batch("BEGIN").unwrap();
    for i in from..from + n {
        c.execute(
            "INSERT INTO t(id, v, n) VALUES(?1, ?2, ?3)",
            params![
                i,
                format!("value {i} {}", "x".repeat((i % 40) as usize)),
                i as f64 / 3.0
            ],
        )
        .unwrap();
    }
    c.execute_batch("COMMIT").unwrap();
}

fn digest(p: &Path) -> Vec<u8> {
    std::fs::read(p).unwrap_or_default()
}

#[test]
fn committed_transactions_and_rewritten_pages() {
    let t = Tmp::new("wal-commit");
    let (c, live) = writer(&t);
    insert(&c, 1, 100);
    insert(&c, 101, 100);
    c.execute("UPDATE t SET v = v || '!' WHERE id % 3 = 0", [])
        .unwrap();
    c.execute("DELETE FROM t WHERE id % 10 = 0", []).unwrap();
    let s = snapshot_copy(&t, &live, "snap.db");
    assert!(std::fs::metadata(wal_of(&s)).unwrap().len() > 0);
    assert_same(&s);
    assert_eq!(rows(&s, BackendChoice::Raw, WalMode::Auto), 180);
    assert_eq!(rows(&s, BackendChoice::Engine, WalMode::Auto), 180);
    // Main file alone: the table does not even exist there yet.
    assert_eq!(rows(&s, BackendChoice::Raw, WalMode::Ignore), 0);
    assert_eq!(rows(&s, BackendChoice::Engine, WalMode::Ignore), 0);
    // The raw parser saw several commits.
    let d = sqlite2json::detect::detect(&s, true).unwrap();
    let rb = sqlite2json::raw::RawBackend::open(&s, &d, &Default::default()).unwrap();
    let w = rb.wal.as_ref().unwrap();
    assert!(w.commits >= 4, "{w:?}");
    assert_eq!(w.uncommitted_frames(), 0);
    for ch in sqlite2json::raw::verify::verify(&rb) {
        assert!(ch.ok, "{}: {}", ch.name, ch.detail);
    }
    drop(c);
}

#[test]
fn uncommitted_frames_are_ignored() {
    let t = Tmp::new("wal-uncommitted");
    let (c, live) = writer(&t);
    insert(&c, 1, 50);
    // A large transaction with a tiny cache spills uncommitted pages into
    // the WAL before COMMIT.
    c.execute_batch("PRAGMA cache_size=2; BEGIN").unwrap();
    for i in 1000..3000 {
        c.execute(
            "INSERT INTO t(id, v) VALUES(?1, ?2)",
            params![i, "y".repeat(200)],
        )
        .unwrap();
    }
    let s = snapshot_copy(&t, &live, "snap.db");
    c.execute_batch("ROLLBACK").unwrap();
    let d = sqlite2json::detect::detect(&s, true).unwrap();
    let rb = sqlite2json::raw::RawBackend::open(&s, &d, &Default::default()).unwrap();
    assert!(
        rb.wal.as_ref().unwrap().uncommitted_frames() > 0,
        "the fixture must contain uncommitted frames"
    );
    assert_eq!(rows(&s, BackendChoice::Raw, WalMode::Auto), 50);
    assert_eq!(rows(&s, BackendChoice::Engine, WalMode::Auto), 50);
    assert_same(&s);
    drop(c);
}

/// Two transactions; returns the snapshot and the WAL size after the first.
fn two_transactions(t: &Tmp) -> (Connection, PathBuf, u64) {
    let (c, live) = writer(t);
    insert(&c, 1, 50);
    let size1 = std::fs::metadata(wal_of(&live)).unwrap().len();
    insert(&c, 51, 3);
    let s = snapshot_copy(t, &live, "snap.db");
    (c, s, size1)
}

#[test]
fn truncated_final_frame() {
    let t = Tmp::new("wal-trunc");
    let (c, s, _) = two_transactions(&t);
    let w = wal_of(&s);
    let len = std::fs::metadata(&w).unwrap().len();
    std::fs::OpenOptions::new()
        .write(true)
        .open(&w)
        .unwrap()
        .set_len(len - 100)
        .unwrap();
    assert_eq!(rows(&s, BackendChoice::Raw, WalMode::Auto), 50);
    assert_eq!(rows(&s, BackendChoice::Engine, WalMode::Auto), 50);
    assert_same(&s);
    drop(c);
}

#[test]
fn invalid_checksum_ends_the_log() {
    let t = Tmp::new("wal-cksum");
    let (c, s, size1) = two_transactions(&t);
    let w = wal_of(&s);
    let mut b = std::fs::read(&w).unwrap();
    // A byte inside the page data of the first frame of the second
    // transaction.
    let off = size1 as usize + 24 + 200;
    b[off] ^= 0xFF;
    std::fs::write(&w, &b).unwrap();
    assert_eq!(rows(&s, BackendChoice::Raw, WalMode::Auto), 50);
    assert_eq!(rows(&s, BackendChoice::Engine, WalMode::Auto), 50);
    assert_same(&s);
    let d = sqlite2json::detect::detect(&s, true).unwrap();
    let rb = sqlite2json::raw::RawBackend::open(&s, &d, &Default::default()).unwrap();
    assert!(
        rb.wal
            .as_ref()
            .unwrap()
            .stop_reason
            .as_ref()
            .unwrap()
            .contains("checksum")
    );
    let wal_check = sqlite2json::raw::verify::verify(&rb)
        .into_iter()
        .find(|c| c.name == "wal")
        .unwrap();
    assert!(!wal_check.ok);
    drop(c);
}

#[test]
fn invalid_salt_ends_the_log() {
    let t = Tmp::new("wal-salt");
    let (c, s, size1) = two_transactions(&t);
    let w = wal_of(&s);
    let mut b = std::fs::read(&w).unwrap();
    b[size1 as usize + 8] ^= 0x01; // salt-1 of the first frame of the second transaction
    std::fs::write(&w, &b).unwrap();
    assert_eq!(rows(&s, BackendChoice::Raw, WalMode::Auto), 50);
    assert_eq!(rows(&s, BackendChoice::Engine, WalMode::Auto), 50);
    // A damaged header invalidates the whole log.
    b[16] ^= 0x01;
    std::fs::write(&w, &b).unwrap();
    assert_eq!(rows(&s, BackendChoice::Raw, WalMode::Auto), 0);
    assert_eq!(rows(&s, BackendChoice::Engine, WalMode::Auto), 0);
    drop(c);
}

#[test]
fn after_checkpoint_and_missing_sidecar() {
    let t = Tmp::new("wal-ckpt");
    let (c, live) = writer(&t);
    insert(&c, 1, 75);
    c.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);").unwrap();
    let s = snapshot_copy(&t, &live, "snap.db");
    assert_eq!(std::fs::metadata(wal_of(&s)).unwrap().len(), 0);
    assert_eq!(rows(&s, BackendChoice::Raw, WalMode::Auto), 75);
    assert_same(&s);
    insert(&c, 100, 5);
    let s2 = snapshot_copy(&t, &live, "snap2.db");
    std::fs::remove_file(wal_of(&s2)).unwrap();
    assert_eq!(rows(&s2, BackendChoice::Raw, WalMode::Auto), 75);
    assert_eq!(rows(&s2, BackendChoice::Engine, WalMode::Auto), 75);
    assert_same(&s2);
    let o = Options {
        wal: WalMode::Require,
        ..Default::default()
    };
    assert!(backend::open(&s2, &o).is_err());
    drop(c);
}

#[test]
fn reading_never_modifies_the_source() {
    let t = Tmp::new("wal-readonly");
    let (c, live) = writer(&t);
    insert(&c, 1, 40);
    let s = snapshot_copy(&t, &live, "snap.db");
    let before = (digest(&s), digest(&wal_of(&s)));
    let list = |d: &Path| {
        let mut v: Vec<String> = std::fs::read_dir(d)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        v.sort();
        v
    };
    let files_before = list(&t.0);
    for b in [BackendChoice::Engine, BackendChoice::Raw] {
        for w in [WalMode::Auto, WalMode::Ignore] {
            let _ = rows(&s, b, w);
        }
    }
    let _ = snapshot(&s, &opts(BackendChoice::Engine));
    assert_eq!(before, (digest(&s), digest(&wal_of(&s))), "files changed");
    assert_eq!(files_before, list(&t.0), "files created or removed");
    drop(c);
}

#[test]
fn rollback_journal_detected_not_applied() {
    let t = Tmp::new("journal");
    let p = t.path("j.db");
    make_db(
        &p,
        "",
        "CREATE TABLE t(x); INSERT INTO t VALUES(1),(2),(3);",
    );
    // Simulate an interrupted transaction: a journal holding the original
    // pages, while the database was already partly changed.
    let c = Connection::open(&p).unwrap();
    c.execute_batch("PRAGMA journal_mode=PERSIST; PRAGMA cache_size=1; BEGIN; DELETE FROM t;")
        .unwrap();
    for i in 0..300 {
        c.execute("INSERT INTO t VALUES(?1)", params!["z".repeat(500 + i)])
            .unwrap();
    }
    let crash = t.path("crash.db");
    std::fs::copy(&p, &crash).unwrap();
    let mut j = p.as_os_str().to_os_string();
    j.push("-journal");
    let mut cj = crash.as_os_str().to_os_string();
    cj.push("-journal");
    std::fs::copy(PathBuf::from(&j), PathBuf::from(&cj)).unwrap();
    c.execute_batch("ROLLBACK").unwrap();
    drop(c);
    let d = sqlite2json::detect::detect(&crash, true).unwrap();
    assert!(d.hot_journal(), "{:?}", d.journal);
    let before = digest(&crash);
    // Default: not applied; --recover-journal: applied to a copy only.
    let o = Options {
        backend: BackendChoice::Engine,
        recover_journal: true,
        ..Default::default()
    };
    let mut op = backend::open(&crash, &o).unwrap();
    let tt = op.backend.schema().table("t").unwrap().clone();
    assert_eq!(op.backend.count(&tt).unwrap(), 3);
    drop(op);
    assert_eq!(before, digest(&crash));
    assert!(PathBuf::from(&cj).exists());
}
