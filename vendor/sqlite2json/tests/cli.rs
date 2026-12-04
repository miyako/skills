//! End-to-end tests through the sqlite2json binary: outputs, exit codes,
//! stdout purity, file naming, round trips and read-only behaviour.

mod common;

use common::*;
use rusqlite::{Connection, params};
use serde_json::Value as J;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_sqlite2json"))
        .args(args)
        .output()
        .unwrap()
}

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

fn json_of(o: &Output) -> J {
    serde_json::from_slice(&o.stdout).unwrap_or_else(|e| {
        panic!(
            "{e}: {}\n{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        )
    })
}

fn sample(t: &Tmp) -> std::path::PathBuf {
    // No extension: detection is by content.
    let p = t.path("sample");
    make_db(
        &p,
        "PRAGMA foreign_keys=OFF;",
        r#"
        CREATE TABLE customers(id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL, note TEXT, photo BLOB, balance REAL);
        CREATE TABLE "order lines"(order_no INT, line INT, customer_id INT REFERENCES customers(id), qty INT, PRIMARY KEY(order_no, line)) WITHOUT ROWID;
        CREATE TABLE g(a INT, b AS (a * 2));
        CREATE VIRTUAL TABLE docs USING fts5(body);
        CREATE VIEW v AS SELECT name FROM customers;
        INSERT INTO customers(name, note, photo, balance) VALUES
          ('Alice', 'has, comma', X'89504E470D0A1A0A0000', 1.5),
          ('Bob', 'quote "x"' || char(10) || 'line 2', NULL, NULL),
          ('山田', NULL, X'00FF', -2.0);
        INSERT INTO "order lines" VALUES(1, 1, 1, 5), (1, 2, 2, 1), (2, 1, 99, 3);
        INSERT INTO g(a) VALUES(1), (2);
        INSERT INTO docs VALUES('full text');
        "#,
    );
    p
}

#[test]
fn version_and_help() {
    let o = run(&["--version"]);
    assert!(o.status.success());
    assert!(String::from_utf8_lossy(&o.stdout).starts_with("sqlite2json "));
    assert!(run(&["--help"]).status.success());
}

#[test]
fn not_sqlite_files() {
    let t = Tmp::new("cli-not");
    let p = t.path("x.db");
    std::fs::write(
        &p,
        b"Paradox or something else entirely, not SQLite at all......",
    )
    .unwrap();
    let o = run(&["info", s(&p)]);
    assert_eq!(o.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&o.stderr).contains("not an SQLite 3 database"));
    let w = t.path("x.db-wal");
    let mut b = 0x377f0682u32.to_be_bytes().to_vec();
    b.resize(64, 0);
    std::fs::write(&w, &b).unwrap();
    let o = run(&["info", s(&w)]);
    assert!(String::from_utf8_lossy(&o.stderr).contains("write-ahead log"));
}

#[test]
fn info_and_schema() {
    let t = Tmp::new("cli-info");
    let p = sample(&t);
    let o = run(&["info", s(&p)]);
    assert!(o.status.success());
    let j = json_of(&o);
    assert_eq!(j["header"]["pageSize"], 4096);
    let names: Vec<&str> = j["tables"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, vec!["customers", "order lines", "g", "docs"]);
    assert_eq!(j["tables"][0]["rows"], 3);
    let o = run(&["schema", s(&p), "-t", "ORDER LINES"]);
    let j = json_of(&o);
    let t0 = &j["tables"][0];
    assert_eq!(t0["withoutRowid"], true);
    assert_eq!(t0["primaryKey"], serde_json::json!(["order_no", "line"]));
    assert_eq!(t0["foreignKeys"][0]["references"], "customers");
    let o = run(&["schema", s(&p), "--ddl", "sqlite"]);
    let ddl = String::from_utf8(o.stdout).unwrap();
    assert!(ddl.contains("CREATE TABLE customers("));
    assert!(ddl.contains("CREATE VIEW v AS"));
    assert!(
        !ddl.contains("docs_data"),
        "shadow tables are not part of the DDL"
    );
    let o = run(&["schema", s(&p), "-t", "nope"]);
    assert_eq!(o.status.code(), Some(1));
}

#[test]
fn export_single_table_formats() {
    let t = Tmp::new("cli-export");
    let p = sample(&t);
    let o = run(&["export", s(&p), "-t", "customers", "--rowid"]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let rows = json_of(&o);
    assert_eq!(rows[0]["_rowid"], 1);
    assert_eq!(rows[0]["photo"]["format"], "png");
    assert_eq!(rows[0]["photo"]["bytes"], 10);
    assert_eq!(rows[0]["balance"], 1.5);
    assert_eq!(rows[2]["balance"].to_string(), "-2.0");
    assert_eq!(rows[1]["photo"], J::Null);
    let o = run(&[
        "export",
        s(&p),
        "-t",
        "customers",
        "-f",
        "csv",
        "--null",
        "NULL",
    ]);
    let csv = String::from_utf8(o.stdout).unwrap();
    let mut lines = csv.lines();
    assert_eq!(lines.next(), Some("id,name,note,photo,balance"));
    assert_eq!(
        lines.next(),
        Some("1,Alice,\"has, comma\",89504e470d0a1a0a0000,1.5")
    );
    assert!(csv.contains("\"quote \"\"x\"\"\nline 2\""));
    assert!(csv.contains("3,山田,NULL,00ff,-2.0"));
    let o = run(&[
        "export",
        s(&p),
        "-t",
        "customers",
        "-f",
        "jsonl",
        "--blobs",
        "base64",
    ]);
    let lines: Vec<J> = o
        .stdout
        .split(|&b| b == b'\n')
        .filter(|l| !l.is_empty())
        .map(|l| serde_json::from_slice(l).unwrap())
        .collect();
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[2]["photo"]["base64"], "AP8=");
    // Generated columns are exported but never INSERTed.
    let o = run(&["export", s(&p), "-t", "g", "-f", "sql"]);
    assert_eq!(
        String::from_utf8(o.stdout).unwrap(),
        "INSERT INTO \"g\"(\"a\") VALUES(1);\nINSERT INTO \"g\"(\"a\") VALUES(2);\n"
    );
    let o = run(&["export", s(&p), "-t", "g"]);
    assert_eq!(json_of(&o)[1]["b"], 4);
}

#[test]
fn export_needs_a_table_or_a_directory() {
    let t = Tmp::new("cli-multi");
    let p = sample(&t);
    let o = run(&["export", s(&p)]);
    assert_eq!(o.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&o.stderr).contains("--output DIR"));
    let out = t.path("out");
    let blobs = t.path("blobs");
    let o = run(&["export", s(&p), "-o", s(&out), "--blobs", s(&blobs)]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let report = json_of(&o);
    assert_eq!(report["complete"], true);
    assert_eq!(report["tablesExtracted"], 4);
    assert_eq!(report["blobsExtracted"], 2);
    let files: Vec<String> = report["outputs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|o| o["file"].as_str().unwrap().to_string())
        .collect();
    assert!(
        files.iter().any(|f| f.contains("order_lines-")),
        "{files:?}"
    );
    let rows: J =
        serde_json::from_slice(&std::fs::read(out.join("customers.json")).unwrap()).unwrap();
    let rel = rows[0]["photo"]["file"].as_str().unwrap();
    assert_eq!(rel, "customers/photo/1.png");
    assert_eq!(
        std::fs::read(blobs.join(rel)).unwrap(),
        vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0]
    );
}

#[test]
fn raw_backend_reports_skipped_virtual_tables() {
    let t = Tmp::new("cli-raw");
    let p = sample(&t);
    let out = t.path("out");
    let o = run(&["-b", "raw", "export", s(&p), "-o", s(&out)]);
    assert_eq!(
        o.status.code(),
        Some(2),
        "skipped tables make the export incomplete"
    );
    let report = json_of(&o);
    assert_eq!(report["complete"], false);
    assert_eq!(report["tablesSkipped"][0]["name"], "docs");
    assert!(String::from_utf8_lossy(&o.stderr).contains("VIRTUAL generated"));
    let o = run(&["-b", "raw", "export", s(&p), "-x", "docs", "-o", s(&out)]);
    assert_eq!(o.status.code(), Some(0));
}

#[test]
fn dump_formats_and_sql_round_trip() {
    let t = Tmp::new("cli-dump");
    let p = sample(&t);
    let o = run(&["dump", s(&p)]);
    assert!(o.status.success());
    let j = json_of(&o);
    assert_eq!(j["tables"][1]["name"], "order lines");
    assert_eq!(j["tables"][1]["rows"].as_array().unwrap().len(), 3);
    assert_eq!(j["report"]["complete"], true);
    assert_eq!(j["views"][0]["name"], "v");
    let o = run(&["dump", s(&p), "-f", "ndjson"]);
    let recs: Vec<J> = o
        .stdout
        .split(|&b| b == b'\n')
        .filter(|l| !l.is_empty())
        .map(|l| serde_json::from_slice(l).unwrap())
        .collect();
    assert_eq!(recs[0]["record"], "database");
    assert_eq!(recs.last().unwrap()["record"], "report");
    assert_eq!(
        recs.iter().filter(|r| r["record"] == "row").count(),
        3 + 3 + 2 + 1
    );
    assert_eq!(recs[1]["table"]["name"], "customers");
    for backend in ["engine", "raw"] {
        let sql = t.path(&format!("dump-{backend}.sql"));
        let o = run(&["-b", backend, "dump", s(&p), "-f", "sql", "-o", s(&sql)]);
        assert!(
            o.status.code() == Some(0) || backend == "raw",
            "{}",
            String::from_utf8_lossy(&o.stderr)
        );
        let r = t.path(&format!("rebuilt-{backend}.db"));
        let c = Connection::open(&r).unwrap();
        c.execute_batch(&std::fs::read_to_string(&sql).unwrap())
            .unwrap();
        drop(c);
        let a = Connection::open(&p).unwrap();
        let b = Connection::open(&r).unwrap();
        for tb in ["customers", "\"order lines\"", "g", "sqlite_sequence"] {
            let q = format!("SELECT * FROM {tb}");
            let read = |c: &Connection| -> Vec<Vec<rusqlite::types::Value>> {
                let mut st = c.prepare(&q).unwrap();
                let n = st.column_count();
                st.query_map([], |r| (0..n).map(|i| r.get(i)).collect())
                    .unwrap()
                    .map(|x| x.unwrap())
                    .collect()
            };
            assert_eq!(read(&a), read(&b), "{backend}: {tb}");
        }
    }
}

#[test]
fn stdin_and_output_guard() {
    let t = Tmp::new("cli-stdin");
    let p = sample(&t);
    let mut child = Command::new(env!("CARGO_BIN_EXE_sqlite2json"))
        .args(["export", "-", "-t", "customers", "-f", "csv"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(&std::fs::read(&p).unwrap())
        .unwrap();
    let o = child.wait_with_output().unwrap();
    assert!(o.status.success());
    assert_eq!(String::from_utf8(o.stdout).unwrap().lines().count(), 5);
    assert!(String::from_utf8_lossy(&o.stderr).contains("stdin"));
    let before = std::fs::read(&p).unwrap();
    let o = run(&["export", s(&p), "-t", "customers", "-o", s(&p)]);
    assert_eq!(o.status.code(), Some(1));
    assert_eq!(before, std::fs::read(&p).unwrap());
}

#[test]
fn verify_exit_codes() {
    let t = Tmp::new("cli-verify");
    let p = t.path("ok.db");
    make_db(
        &p,
        "",
        "CREATE TABLE a(id INTEGER PRIMARY KEY); CREATE TABLE b(a_id INT REFERENCES a(id)); INSERT INTO a VALUES(1); INSERT INTO b VALUES(1);",
    );
    let o = run(&["verify", s(&p)]);
    assert_eq!(
        o.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&o.stdout)
    );
    let j = json_of(&o);
    assert_eq!(j["crossCheck"]["ok"], true);
    // The sample has an order line referencing a missing customer.
    let q = sample(&t);
    let o = run(&["verify", s(&q)]);
    assert_eq!(o.status.code(), Some(2));
    let j = json_of(&o);
    let fk = j["engine"]["checks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["check"] == "foreign_key_check")
        .unwrap();
    assert_eq!(fk["ok"], false);
    let o = run(&["-b", "raw", "verify", s(&q)]);
    assert_eq!(o.status.code(), Some(0));
}

#[test]
fn wal_options_and_profile() {
    let t = Tmp::new("cli-wal");
    let p = sample(&t);
    let o = run(&["--wal", "require", "info", s(&p)]);
    assert_eq!(o.status.code(), Some(1));
    let o = run(&["profile", s(&p), "-t", "customers"]);
    assert!(o.status.success());
    let j = json_of(&o);
    let cols = &j["tables"][0]["columns"];
    assert_eq!(cols[4]["storage"], "real");
    assert_eq!(cols[3]["blob"]["formats"]["png"], 1);
    assert_eq!(cols[2]["counts"]["null"], 1);
}

#[test]
fn scan_finds_databases_by_content() {
    let t = Tmp::new("cli-scan");
    let _ = sample(&t);
    std::fs::write(t.path("fake.sqlite"), b"nope").unwrap();
    std::fs::write(t.path("readme.txt"), b"text").unwrap();
    let sub = t.path("sub");
    std::fs::create_dir_all(&sub).unwrap();
    make_db(&sub.join("inner.bin"), "", "CREATE TABLE z(x);");
    let o = run(&["scan", s(&t.0), "-r"]);
    let j = json_of(&o);
    let found: Vec<&str> = j["databases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["file"].as_str().unwrap())
        .collect();
    assert_eq!(found.len(), 2, "{found:?}");
    assert_eq!(j["notSqlite"].as_array().unwrap().len(), 1);
}

#[test]
fn fallback_encoding_and_text_policies() {
    let t = Tmp::new("cli-enc");
    let p = t.path("legacy.db");
    make_db(&p, "", "CREATE TABLE t(s TEXT);");
    let c = Connection::open(&p).unwrap();
    // Shift_JIS bytes stored as TEXT by a legacy application.
    c.execute(
        "INSERT INTO t VALUES(CAST(?1 AS TEXT))",
        params![vec![0x8Eu8, 0x52, 0x93, 0x63]],
    )
    .unwrap();
    drop(c);
    let o = run(&["export", s(&p), "-t", "t"]);
    assert!(json_of(&o)[0]["s"].as_str().unwrap().contains('\u{FFFD}'));
    assert!(String::from_utf8_lossy(&o.stderr).contains("not valid in the database encoding"));
    let o = run(&["--fallback-encoding", "cp932", "export", s(&p), "-t", "t"]);
    assert_eq!(json_of(&o)[0]["s"], "山田");
    let o = run(&["--text", "preserve", "export", s(&p), "-t", "t"]);
    assert_eq!(json_of(&o)[0]["s"]["raw"], "8e529363");
    let o = run(&["--text", "strict", "export", s(&p), "-t", "t"]);
    assert_eq!(o.status.code(), Some(1));
}
