//! Differential tests: each fixture is written by the official SQLite
//! engine, then read by the bundled engine backend and by the independent
//! raw parser; schema, row counts, values and BLOB bytes must agree.

mod common;

use common::*;
use rusqlite::{Connection, params};

fn fixture(name: &str, pragmas: &str, sql: &str) -> (Tmp, std::path::PathBuf) {
    let t = Tmp::new(name);
    let p = t.path("db.sqlite");
    make_db(&p, pragmas, sql);
    (t, p)
}

#[test]
fn empty_database() {
    let (_t, p) = fixture("empty", "", "");
    assert_same(&p);
    // A zero-byte file is an empty database to SQLite.
    let t = Tmp::new("zero");
    let z = t.path("zero.db");
    std::fs::write(&z, b"").unwrap();
    assert_same(&z);
}

#[test]
fn storage_classes_and_values() {
    let (_t, p) = fixture(
        "classes",
        "",
        "CREATE TABLE t(a, b INTEGER, c REAL, d TEXT, e BLOB, f NUMERIC, g ANYTHING);",
    );
    let c = Connection::open(&p).unwrap();
    let ints: [i64; 16] = [
        0,
        1,
        -1,
        127,
        -128,
        32767,
        -32768,
        8_388_607,
        -8_388_608,
        2_147_483_647,
        -2_147_483_648,
        140_737_488_355_327,
        -140_737_488_355_328,
        i64::MAX,
        i64::MIN,
        1 << 40,
    ];
    for i in ints {
        c.execute(
            "INSERT INTO t VALUES(?1, ?1, ?1, ?1, ?1, ?1, ?1)",
            params![i],
        )
        .unwrap();
    }
    let reals = [
        0.0,
        -0.0,
        1.5,
        -2.25,
        1e300,
        -1e-300,
        5e-324,
        f64::INFINITY,
        f64::NEG_INFINITY,
        3.0,
        1e20,
    ];
    for r in reals {
        c.execute(
            "INSERT INTO t VALUES(?1, ?1, ?1, ?1, ?1, ?1, ?1)",
            params![r],
        )
        .unwrap();
    }
    for s in [
        "",
        "abc",
        "日本語テキスト",
        "emoji 😀",
        "a\0b",
        "  padded  ",
        "12",
        "1.5",
        "line\nbreak",
    ] {
        c.execute(
            "INSERT INTO t VALUES(?1, ?1, ?1, ?1, ?1, ?1, ?1)",
            params![s],
        )
        .unwrap();
    }
    for b in [
        vec![],
        vec![0u8],
        vec![0xff; 10],
        (0..=255).collect::<Vec<u8>>(),
    ] {
        c.execute(
            "INSERT INTO t VALUES(?1, ?1, ?1, ?1, ?1, ?1, ?1)",
            params![b],
        )
        .unwrap();
    }
    c.execute(
        "INSERT INTO t VALUES(NULL, NULL, NULL, NULL, NULL, NULL, NULL)",
        [],
    )
    .unwrap();
    // Invalid UTF-8 stored as TEXT.
    c.execute("INSERT INTO t(d) VALUES(CAST(X'61FF62' AS TEXT))", [])
        .unwrap();
    drop(c);
    assert_same(&p);
}

#[test]
fn large_text_and_blobs_overflow() {
    for ps in [512, 1024, 4096, 65536] {
        let (_t, p) = fixture(
            &format!("overflow{ps}"),
            &format!("PRAGMA page_size={ps};"),
            "CREATE TABLE t(id INTEGER PRIMARY KEY, s TEXT, b BLOB);
             CREATE TABLE w(k TEXT PRIMARY KEY, v BLOB) WITHOUT ROWID;
             CREATE INDEX ix ON t(s);",
        );
        let c = Connection::open(&p).unwrap();
        let mut r = Lcg(ps as u64);
        for i in 0..60 {
            let n = (r.below(200_000) as usize) >> (i % 8);
            let s: String = (0..n)
                .map(|k| char::from(b'a' + ((k + i) % 26) as u8))
                .collect();
            let b: Vec<u8> = (0..n * 2).map(|k| (k * 7 + i) as u8).collect();
            c.execute("INSERT INTO t(s, b) VALUES(?1, ?2)", params![s, b])
                .unwrap();
            // Long keys in an index B-tree overflow too.
            let key = format!("{i:04}{}", "k".repeat((r.below(5000)) as usize));
            c.execute("INSERT INTO w VALUES(?1, ?2)", params![key, b])
                .unwrap();
        }
        drop(c);
        assert_same(&p);
    }
}

#[test]
fn many_rows_multilevel_btrees() {
    let (_t, p) = fixture(
        "many",
        "PRAGMA page_size=1024;",
        "CREATE TABLE t(id INTEGER PRIMARY KEY, a TEXT, b REAL, c INT);
         CREATE TABLE w(a INT, b TEXT, c, PRIMARY KEY(b, a)) WITHOUT ROWID;
         CREATE INDEX ix_a ON t(a, c DESC);",
    );
    let mut c = Connection::open(&p).unwrap();
    let tx = c.transaction().unwrap();
    for i in 0..30_000i64 {
        tx.execute(
            "INSERT INTO t(a, b, c) VALUES(?1, ?2, ?3)",
            params![format!("name {i}"), i as f64 / 7.0, i * 31 % 1000],
        )
        .unwrap();
        tx.execute(
            "INSERT INTO w VALUES(?1, ?2, ?3)",
            params![i, format!("key {:08}", i * 7919 % 30_000), i % 3],
        )
        .unwrap();
    }
    tx.commit().unwrap();
    // Free pages and fragmentation.
    c.execute("DELETE FROM t WHERE id % 3 = 0", []).unwrap();
    c.execute("UPDATE t SET a = a || ' updated' WHERE id % 5 = 0", [])
        .unwrap();
    drop(c);
    assert_same(&p);
}

#[test]
fn schema_features() {
    let (_t, p) = fixture(
        "features",
        "PRAGMA foreign_keys=OFF;",
        r#"
        CREATE TABLE "odd ""name"""("a b" INTEGER PRIMARY KEY, [c] TEXT, `d` INT);
        CREATE TABLE parent(id INTEGER PRIMARY KEY AUTOINCREMENT, code TEXT UNIQUE COLLATE NOCASE, name TEXT NOT NULL DEFAULT 'n/a');
        CREATE TABLE child(
            id INTEGER PRIMARY KEY,
            parent_id INTEGER NOT NULL REFERENCES parent(id) ON DELETE CASCADE ON UPDATE SET NULL,
            code TEXT,
            qty INT DEFAULT -1 CHECK (qty <> 0),
            price NUMERIC(10, 2) DEFAULT 0.5,
            flag BOOLEAN DEFAULT TRUE,
            stamp TEXT DEFAULT CURRENT_TIMESTAMP,
            UNIQUE (parent_id, code),
            FOREIGN KEY (code) REFERENCES parent(code) DEFERRABLE INITIALLY DEFERRED
        );
        CREATE TABLE composite(a TEXT, b INT, c BLOB, PRIMARY KEY(a, b));
        CREATE TABLE desc_quirk(x INTEGER PRIMARY KEY DESC, y);
        CREATE TABLE desc_alias(x INTEGER, y, PRIMARY KEY(x DESC));
        CREATE TABLE intpk(x INT PRIMARY KEY, y);
        CREATE TABLE strict_t(a INTEGER PRIMARY KEY, b TEXT, c REAL, d ANY, e BLOB, f INT) STRICT;
        CREATE TABLE wr(a TEXT, b INT, c REAL, PRIMARY KEY(b DESC, a)) WITHOUT ROWID, STRICT;
        CREATE TABLE gen(a INT, b INT GENERATED ALWAYS AS (a * 2) VIRTUAL, c TEXT AS (upper(d)) STORED, d TEXT, e AS (a + 1));
        CREATE TABLE gen_wr(k INT PRIMARY KEY, v AS (k * 10) VIRTUAL, s AS (k || 'x') STORED, z) WITHOUT ROWID;
        CREATE TABLE shadowed(rowid TEXT, oid TEXT, _rowid_ TEXT);
        CREATE TABLE typeless(a, b, c);
        CREATE TABLE "日本語"("名前" TEXT, "値" INTEGER);
        CREATE UNIQUE INDEX ux ON child(code COLLATE NOCASE DESC, qty);
        CREATE INDEX ix_expr ON child(lower(code), qty + 1);
        CREATE INDEX ix_partial ON child(price) WHERE price > 0;
        CREATE INDEX IF NOT EXISTS ix_q ON "odd ""name"""(c);
        CREATE VIEW v AS SELECT p.name, c.qty FROM parent p JOIN child c ON c.parent_id = p.id;
        CREATE VIEW v2 AS SELECT * FROM v;
        CREATE TRIGGER t_ins AFTER INSERT ON child BEGIN UPDATE parent SET name = name WHERE id = NEW.parent_id; END;
        CREATE TRIGGER t_del BEFORE DELETE ON parent FOR EACH ROW BEGIN SELECT 1; END;
        INSERT INTO "odd ""name""" VALUES(1, 'x', 2), (5, 'y', 3);
        INSERT INTO parent(code, name) VALUES('A', 'Alpha'), ('B', 'Beta'), ('C', 'Gamma');
        DELETE FROM parent WHERE code = 'C';
        INSERT INTO child(parent_id, code, qty, price) VALUES(1, 'a', 3, 1.25), (2, 'B', 4, 0), (1, 'c', 5, 10);
        INSERT INTO child(parent_id, code) VALUES(2, 'd');
        INSERT INTO composite VALUES('k', 1, X'00'), ('k', 2, X'01'), ('j', 1, NULL);
        INSERT INTO desc_quirk VALUES(3, 'a'), (1, 'b');
        INSERT INTO desc_alias VALUES(3, 'a'), (1, 'b');
        INSERT INTO intpk VALUES(3, 'a'), (1, 'b');
        INSERT INTO strict_t VALUES(1, 't', 2.0, X'AB', X'CD', 7), (2, NULL, 3, 'any text', NULL, NULL);
        INSERT INTO wr VALUES('a', 1, 1.0), ('b', 1, 2.5), ('a', 2, -0.0);
        INSERT INTO gen(a, d) VALUES(1, 'x'), (2, NULL);
        INSERT INTO gen_wr(k, z) VALUES(2, 'two'), (1, 'one');
        INSERT INTO shadowed VALUES('r', 'o', 'u');
        INSERT INTO typeless VALUES(1, 2.0, '3'), (X'04', NULL, 6);
        INSERT INTO "日本語" VALUES('山田', 1), ('髙橋', 2);
        "#,
    );
    assert_same(&p);
}

#[test]
fn alter_table_add_column_defaults() {
    let (_t, p) = fixture(
        "alter",
        "",
        "CREATE TABLE t(a INTEGER PRIMARY KEY, b TEXT);
         INSERT INTO t(b) VALUES('old1'), ('old2');
         ALTER TABLE t ADD COLUMN c INTEGER DEFAULT 42;
         ALTER TABLE t ADD COLUMN d TEXT DEFAULT 'dflt';
         ALTER TABLE t ADD COLUMN e REAL DEFAULT -1.5;
         ALTER TABLE t ADD COLUMN f;
         ALTER TABLE t ADD COLUMN g BLOB DEFAULT X'BEEF';
         ALTER TABLE t ADD COLUMN h INT DEFAULT (7);
         INSERT INTO t(b, c, d) VALUES('new', 1, 'x');
         ALTER TABLE t RENAME COLUMN b TO bb;
         ALTER TABLE t DROP COLUMN f;",
    );
    assert_same(&p);
}

#[test]
fn utf16_databases() {
    for enc in ["UTF-16le", "UTF-16be"] {
        let (_t, p) = fixture(
            enc,
            &format!("PRAGMA encoding='{enc}';"),
            "CREATE TABLE \"表\"(id INTEGER PRIMARY KEY, \"名前\" TEXT, note TEXT COLLATE NOCASE);
             CREATE INDEX ix ON \"表\"(\"名前\");
             CREATE VIEW v AS SELECT \"名前\" FROM \"表\";",
        );
        let c = Connection::open(&p).unwrap();
        for s in ["山田", "😀 emoji", "", "plain ascii", &"長い".repeat(3000)] {
            c.execute(
                "INSERT INTO \"表\"(\"名前\", note) VALUES(?1, ?1)",
                params![s],
            )
            .unwrap();
        }
        drop(c);
        assert_same(&p);
    }
}

#[test]
fn auto_vacuum_and_freelist() {
    for mode in ["FULL", "INCREMENTAL", "NONE"] {
        let (_t, p) = fixture(
            &format!("av{mode}"),
            &format!("PRAGMA page_size=512; PRAGMA auto_vacuum={mode};"),
            "CREATE TABLE t(id INTEGER PRIMARY KEY, v BLOB);
             CREATE TABLE u(x TEXT);
             CREATE INDEX ixu ON u(x);",
        );
        let c = Connection::open(&p).unwrap();
        for i in 0..400 {
            c.execute(
                "INSERT INTO t(v) VALUES(zeroblob(?1))",
                params![i * 13 % 3000],
            )
            .unwrap();
            c.execute("INSERT INTO u VALUES(?1)", params![format!("{i:05}")])
                .unwrap();
        }
        c.execute("DELETE FROM t WHERE id % 2 = 0", []).unwrap();
        if mode == "INCREMENTAL" {
            c.execute_batch("PRAGMA incremental_vacuum(5);").unwrap();
        }
        drop(c);
        assert_same(&p);
        // The raw verifier accounts for every page (pointer map, freelist).
        let mut o = sqlite2json::backend::open(&p, &opts(sqlite2json::backend::BackendChoice::Raw))
            .unwrap();
        let _ = o.backend.take_warnings();
        let d = sqlite2json::detect::detect(&p, true).unwrap();
        let rb = sqlite2json::raw::RawBackend::open(&p, &d, &Default::default()).unwrap();
        for c in sqlite2json::raw::verify::verify(&rb) {
            assert!(c.ok, "{mode}: {}: {}", c.name, c.detail);
        }
    }
}

#[test]
fn virtual_tables() {
    let (_t, p) = fixture(
        "vtab",
        "",
        "CREATE VIRTUAL TABLE docs USING fts5(title, body);
         CREATE VIRTUAL TABLE old USING fts4(content);
         CREATE VIRTUAL TABLE geo USING rtree(id, minx, maxx);
         INSERT INTO docs VALUES('hello', 'world'), ('foo', 'bar');
         INSERT INTO old VALUES('legacy text');
         INSERT INTO geo VALUES(1, 0.5, 1.5);
         CREATE TABLE plain(x);",
    );
    assert_same(&p);
    // The raw backend refuses virtual tables explicitly.
    let o =
        sqlite2json::backend::open(&p, &opts(sqlite2json::backend::BackendChoice::Raw)).unwrap();
    let docs = o.backend.schema().table("docs").unwrap().clone();
    assert!(o.backend.readable(&docs).is_err());
    assert_eq!(docs.module.as_deref(), Some("fts5"));
}

#[test]
fn reals_in_real_affinity_columns() {
    // Integral REAL values are stored as integers on disk.
    let (_t, p) = fixture(
        "realaff",
        "",
        "CREATE TABLE t(a REAL, b FLOAT, c DOUBLE, d INT, e);
         INSERT INTO t VALUES(1.0, 2.0, -3.0, 4.0, 5.0), (1.5, 1e15, 0.0, 2.5, 6);",
    );
    assert_same(&p);
}

#[test]
fn page_sizes() {
    for ps in [512, 1024, 2048, 4096, 8192, 16384, 32768, 65536] {
        let (_t, p) = fixture(
            &format!("ps{ps}"),
            &format!("PRAGMA page_size={ps};"),
            "CREATE TABLE t(id INTEGER PRIMARY KEY, s TEXT, n REAL);",
        );
        let c = Connection::open(&p).unwrap();
        for i in 0..2000 {
            c.execute(
                "INSERT INTO t(s, n) VALUES(?1, ?2)",
                params![format!("{i}").repeat(i % 50), i as f64 * 0.1],
            )
            .unwrap();
        }
        drop(c);
        assert_same(&p);
    }
}
