//! End-to-end tests: synthetic Paradox files written to a temporary
//! directory and read back through the px2json binary.

mod fixture;

use fixture::*;
use serde_json::{Value as J, json};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Tmp(PathBuf);

impl Tmp {
    fn new(name: &str) -> Tmp {
        let p = std::env::temp_dir().join(format!("px2json-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        Tmp(p)
    }
    fn write(&self, name: &str, data: &[u8]) -> PathBuf {
        let p = self.0.join(name);
        std::fs::write(&p, data).unwrap();
        p
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn px(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_px2json"))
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

fn rows(o: &Output) -> Vec<J> {
    match json_of(o) {
        J::Array(v) => v,
        other => panic!("not an array: {other}"),
    }
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

/// Every scalar type, one row of values, one of blanks, one of zeros and
/// negatives.
fn scalar_table() -> Db {
    let fields: Vec<(u8, u8, &[u8])> = vec![
        (ALPHA, 10, b"Name"),
        (SHORT, 2, b"S"),
        (LONG, 4, b"L"),
        (NUMBER, 8, b"N"),
        (MONEY, 8, b"M"),
        (DATE, 4, b"D"),
        (TIME, 4, b"T"),
        (TIMESTAMP, 8, b"TS"),
        (LOGICAL, 1, b"B"),
        (AUTOINC, 4, b"ID"),
        (BCD, 2, b"Dec"),
        (BYTES, 4, b"Raw"),
    ];
    let rec = |parts: Vec<Vec<u8>>| parts.concat();
    let records = vec![
        rec(vec![
            alpha(b"  Alice", 10),
            short(256),
            long(70000),
            double(1.34),
            double(13.002),
            date(2024, 2, 29),
            time(13, 5, 9, 250),
            timestamp(1999, 12, 31, 23, 59, 58),
            logical(Some(true)),
            long(1),
            bcd("1234.50", 2),
            vec![0xDE, 0xAD, 0xBE, 0xEF],
        ]),
        rec(vec![
            alpha(b"", 10),
            vec![0; 2],
            vec![0; 4],
            vec![0; 8],
            vec![0; 8],
            vec![0; 4],
            vec![0; 4],
            vec![0; 8],
            logical(None),
            long(2),
            blank_bcd(2),
            vec![0; 4],
        ]),
        rec(vec![
            alpha(b"Zero", 10),
            short(0),
            long(-1),
            double(0.0),
            double(-40.25),
            date(1, 1, 1),
            time(0, 0, 0, 0),
            timestamp(1970, 1, 1, 0, 0, 0),
            logical(Some(false)),
            long(3),
            bcd("-0.05", 2),
            vec![0, 0, 0, 1],
        ]),
    ];
    Db::new(fields, records)
}

#[test]
fn scalar_values_blanks_and_zeros() {
    let t = Tmp::new("scalars");
    let mut db = scalar_table();
    db.auto_inc = 3;
    let p = t.write("SCALARS.DB", &db.build());
    let o = px(&["export", s(&p), "--blobs", "hex", "--recno"]);
    assert!(o.status.success(), "{}", stderr(&o));
    let r = rows(&o);
    assert_eq!(r.len(), 3);
    assert_eq!(
        r[0],
        json!({"_recno": 1, "Name": "  Alice", "S": 256, "L": 70000, "N": 1.34, "M": 13.002,
               "D": "2024-02-29", "T": "13:05:09.250", "TS": "1999-12-31T23:59:58", "B": true,
               "ID": 1, "Dec": serde_json::from_str::<J>("1234.50").unwrap(), "Raw": {"bytes": 4, "hex": "deadbeef"}})
    );
    // Exact BCD text, scale kept.
    assert!(String::from_utf8_lossy(&o.stdout).contains("\"Dec\":1234.50"));
    // Blank is null, not zero or false.
    for k in [
        "Name", "S", "L", "N", "M", "D", "T", "TS", "B", "Dec", "Raw",
    ] {
        assert_eq!(r[1][k], J::Null, "{k}");
    }
    assert_eq!(r[2]["S"], json!(0));
    assert_eq!(r[2]["L"], json!(-1));
    assert_eq!(r[2]["N"], json!(0));
    assert_eq!(r[2]["M"], json!(-40.25));
    assert_eq!(r[2]["D"], json!("0001-01-01"));
    assert_eq!(r[2]["T"], json!("00:00:00"));
    assert_eq!(r[2]["TS"], json!("1970-01-01T00:00:00"));
    assert_eq!(r[2]["B"], json!(false));
    assert!(String::from_utf8_lossy(&o.stdout).contains("\"Dec\":-0.05"));
    assert_eq!(r[2]["Raw"]["hex"], json!("00000001"));

    let info = json_of(&px(&["info", s(&p)]));
    assert_eq!(info["records"]["declared"], json!(3));
    assert_eq!(info["records"]["read"], json!(3));
    assert_eq!(info["format"]["version"], json!("7.x"));
    assert_eq!(info["autoIncrement"], json!(3));
    assert_eq!(info["codePage"]["encoding"], json!("cp1252"));
    assert_eq!(info["sortOrder"]["name"], json!("ascii"));
    assert_eq!(info["complete"], json!(true));
    assert_eq!(info["warnings"], json!([]));
}

#[test]
fn schema_and_ddl() {
    let t = Tmp::new("schema");
    let mut db = scalar_table();
    db.file_type = 0;
    db.key_fields = 2;
    let p = t.write("KEYED.DB", &db.build());
    let sch = json_of(&px(&["schema", s(&p)]));
    assert_eq!(sch["primaryKey"], json!(["Name", "S"]));
    let f = &sch["fields"];
    assert_eq!(f[0]["type"], json!("A"));
    assert_eq!(f[0]["size"], json!(10));
    assert_eq!(f[0]["key"], json!(true));
    assert_eq!(f[10]["typeName"], json!("BCD"));
    assert_eq!(f[10]["scale"], json!(2));
    assert_eq!(f[10]["width"], json!(17));
    assert_eq!(f[11]["offset"], json!(70));
    let ddl = String::from_utf8(px(&["schema", s(&p), "--ddl", "sqlite"]).stdout).unwrap();
    assert!(ddl.contains("\"Dec\" NUMERIC, -- #(32,2) BCD"), "{ddl}");
    assert!(ddl.contains("PRIMARY KEY (\"Name\", \"S\")"), "{ddl}");
}

#[test]
fn csv_and_sql() {
    let t = Tmp::new("csv");
    let db = Db::new(
        vec![(ALPHA, 20, b"Text"), (LONG, 4, b"N")],
        vec![
            [alpha(b"a,\"b\"", 20), long(1)].concat(),
            [alpha(b"it's", 20), vec![0; 4]].concat(),
        ],
    );
    let p = t.write("T.DB", &db.build());
    let csv = String::from_utf8(px(&["export", s(&p), "-f", "csv"]).stdout).unwrap();
    assert_eq!(csv, "Text,N\n\"a,\"\"b\"\"\",1\nit's,\n");
    let tsv = String::from_utf8(
        px(&[
            "export",
            s(&p),
            "-f",
            "csv",
            "--delimiter",
            ";",
            "--null",
            "NULL",
        ])
        .stdout,
    )
    .unwrap();
    assert_eq!(tsv, "Text;N\n\"a,\"\"b\"\"\";1\nit's;NULL\n");
    let sql = String::from_utf8(px(&["export", s(&p), "-f", "sql"]).stdout).unwrap();
    assert!(sql.contains("INSERT INTO \"T\" (\"Text\", \"N\") VALUES ('it''s', NULL);"));
    let nd = String::from_utf8(px(&["export", s(&p), "-f", "jsonl"]).stdout).unwrap();
    assert_eq!(nd.lines().count(), 2);
}

#[test]
fn chain_order_empty_blocks_and_slack() {
    let t = Tmp::new("chain");
    let rec = |n: i32| [alpha(format!("r{n}").as_bytes(), 8), long(n)].concat();
    let mut db = Db::new(vec![(ALPHA, 8, b"K"), (LONG, 4, b"V")], vec![]);
    // Physical blocks 1, 2, 3; chain 1 -> 3 -> 2; block 3 is empty and its
    // slack holds a stale record; block 2 has a stale record after its last.
    db.blocks = vec![
        Block {
            next: 3,
            prev: 0,
            records: vec![rec(1), rec(2)],
            add: None,
            slack: vec![],
        },
        Block {
            next: 0,
            prev: 3,
            records: vec![rec(4)],
            add: None,
            slack: vec![rec(99)],
        },
        Block {
            next: 2,
            prev: 1,
            records: vec![],
            add: Some(-12),
            slack: vec![rec(98)],
        },
    ];
    db.first_block = 1;
    db.num_records = 3;
    let p = t.write("CHAIN.DB", &db.build());
    let o = px(&["export", s(&p), "--location"]);
    assert!(o.status.success(), "{}", stderr(&o));
    let r = rows(&o);
    let vals: Vec<i64> = r.iter().map(|x| x["V"].as_i64().unwrap()).collect();
    assert_eq!(vals, vec![1, 2, 4]);
    assert_eq!(r[2]["_block"], json!(2));

    let o = px(&["export", s(&p), "--deleted", "only"]);
    let r = rows(&o);
    let vals: Vec<i64> = r.iter().map(|x| x["V"].as_i64().unwrap()).collect();
    assert_eq!(vals, vec![98, 99]);
    assert!(r.iter().all(|x| x["_deleted"] == json!(true)));

    let v = json_of(&px(&["verify", s(&p)]));
    assert_eq!(v["ok"], json!(true), "{v}");
}

#[test]
fn broken_chain_is_reported_and_recoverable() {
    let t = Tmp::new("broken");
    let rec = |n: i32| [alpha(b"x", 8), long(n)].concat();
    let mut db = Db::new(vec![(ALPHA, 8, b"K"), (LONG, 4, b"V")], vec![]);
    // A cycle: 1 -> 2 -> 1; block 3 is unreachable.
    db.blocks = vec![
        Block {
            next: 2,
            prev: 0,
            records: vec![rec(1)],
            add: None,
            slack: vec![],
        },
        Block {
            next: 1,
            prev: 1,
            records: vec![rec(2)],
            add: None,
            slack: vec![],
        },
        Block {
            next: 0,
            prev: 2,
            records: vec![rec(3)],
            add: None,
            slack: vec![],
        },
    ];
    db.first_block = 1;
    db.num_records = 3;
    let p = t.write("CYCLE.DB", &db.build());
    let o = px(&["export", s(&p)]);
    assert_eq!(
        o.status.code(),
        Some(2),
        "incomplete output must not exit 0"
    );
    assert_eq!(rows(&o).len(), 2);
    assert!(stderr(&o).contains("cycle"), "{}", stderr(&o));
    assert!(stderr(&o).contains("OUTPUT IS INCOMPLETE"));

    let o = px(&["export", s(&p), "--recover"]);
    let r = rows(&o);
    assert_eq!(r.len(), 3);
    assert_eq!(r[2]["_recovered"], json!(true));
    assert_eq!(r[2]["V"], json!(3));

    let v = px(&["verify", s(&p)]);
    assert_eq!(v.status.code(), Some(2));
    let v = json_of(&v);
    assert_eq!(v["ok"], json!(false));

    // Truncated: the second block is missing from the file.
    let full = db.build();
    let cut = t.write("CUT.DB", &full[..0x800 + 2048]);
    let o = px(&["export", s(&cut)]);
    assert_eq!(o.status.code(), Some(2));
    assert_eq!(rows(&o).len(), 1);
    assert!(stderr(&o).contains("beyond the 1 blocks"), "{}", stderr(&o));
}

#[test]
fn memos_and_blobs() {
    let t = Tmp::new("blobs");
    let mut mb = Mb::new();
    let long_memo = "Line one\r\nZweite Zeile mit Umlaut: \u{e4}".repeat(80);
    let long_memo_bytes: Vec<u8> = long_memo
        .chars()
        .map(|c| if c == '\u{e4}' { 0xE4 } else { c as u8 })
        .collect();
    let p_single = mb.add_single(&long_memo_bytes, 1);
    let small: &[u8] = b"a small memo that does not fit inline";
    let png = {
        let mut v = b"\x89PNG\r\n\x1a\n".to_vec();
        v.extend_from_slice(&[7u8; 40]);
        v
    };
    let mut graphic = vec![1, 0, 0, 0, 0, 0, 0, 0];
    graphic[4..8].copy_from_slice(&(png.len() as u32).to_le_bytes());
    graphic.extend_from_slice(&png);
    let packed = mb.add_packed(&[small, &graphic]);
    let fields: Vec<(u8, u8, &[u8])> = vec![
        (LONG, 4, b"ID"),
        (MEMO, 20, b"Notes"),
        (GRAPHIC, 10, b"../Picture"),
    ];
    let rec = |id: i32, memo: Vec<u8>, pic: Vec<u8>| [long(id), memo, pic].concat();
    let none = blob_field(10, b"", 0, 0, 0);
    let db = Db::new(
        fields,
        vec![
            // inline memo (fits in the 10-byte leader)
            rec(1, blob_field(20, b"short", 0, 5, 0), none.clone()),
            // type 2 block
            rec(
                2,
                blob_field(
                    20,
                    &long_memo_bytes,
                    p_single,
                    long_memo_bytes.len() as u32,
                    1,
                ),
                none.clone(),
            ),
            // type 3 slots: memo and graphic (with its 8-byte prefix)
            rec(
                3,
                blob_field(20, small, packed[0], small.len() as u32, 1),
                blob_field(10, b"", packed[1], graphic.len() as u32, 1),
            ),
            // blank memo
            rec(4, blob_field(20, b"", 0, 0, 0), none.clone()),
        ],
    );
    let p = t.write("BLOBS.DB", &db.build());
    t.write("blobs.mb", &mb.build(0)); // any case is found
    let dir = t.0.join("out");
    let o = px(&["export", s(&p), "--blobs", s(&dir)]);
    assert!(o.status.success(), "{}", stderr(&o));
    let r = rows(&o);
    assert_eq!(r[0]["Notes"], json!("short"));
    assert_eq!(r[1]["Notes"], json!(long_memo));
    assert_eq!(r[2]["Notes"], json!(String::from_utf8_lossy(small)));
    assert_eq!(r[3]["Notes"], J::Null);
    assert_eq!(r[2]["../Picture"]["format"], json!("png"));
    assert_eq!(r[2]["../Picture"]["bytes"], json!(png.len()));
    // Deterministic, sanitized path relative to the blob directory.
    assert_eq!(
        r[2]["../Picture"]["file"],
        json!("BLOBS/___Picture/000003.png")
    );
    assert_eq!(
        std::fs::read(dir.join("BLOBS/___Picture/000003.png")).unwrap(),
        png
    );

    let info = json_of(&px(&["info", s(&p)]));
    assert_eq!(info["blobs"], json!({"read": 3, "errors": 0}));

    // Without the .MB file: values that need it are reported, never dropped
    // silently, and the exit code says the output is incomplete.
    std::fs::remove_file(t.0.join("blobs.mb")).unwrap();
    let o = px(&["export", s(&p)]);
    assert_eq!(o.status.code(), Some(2));
    let r = rows(&o);
    assert_eq!(r[0]["Notes"], json!("short"));
    assert!(
        r[1]["Notes"]["invalid"]
            .as_str()
            .unwrap()
            .contains("not found")
    );
    assert!(stderr(&o).contains("BLOBS.MB not found"));
}

#[test]
fn encrypted_table_and_memo_file() {
    let t = Tmp::new("crypt");
    let key = 0x8848_F16E;
    let mut mb = Mb::new();
    let memo = b"Geheimer Text, der in der MB-Datei steht.".repeat(3);
    let ptr = mb.add_single(&memo, 1);
    let recs: Vec<Vec<u8>> = (1..=200)
        .map(|n| {
            [
                long(n),
                alpha(format!("Name {n}").as_bytes(), 20),
                if n == 7 {
                    blob_field(11, b"", ptr, memo.len() as u32, 1)
                } else {
                    blob_field(11, b"", 0, 0, 0)
                },
            ]
            .concat()
        })
        .collect();
    let mut db = Db::new(
        vec![(LONG, 4, b"ID"), (ALPHA, 20, b"Name"), (MEMO, 11, b"Memo")],
        recs,
    );
    db.key = key;
    db.version = 9;
    let p = t.write("SECRET.DB", &db.build());
    t.write("SECRET.MB", &mb.build(key));
    let o = px(&["export", s(&p), "-f", "ndjson"]);
    assert!(o.status.success(), "{}", stderr(&o));
    let out = String::from_utf8(o.stdout).unwrap();
    let r: Vec<J> = out
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(r.len(), 200);
    assert_eq!(r[199]["Name"], json!("Name 200"));
    assert_eq!(r[6]["Memo"], json!(String::from_utf8_lossy(&memo)));
    let info = json_of(&px(&["info", s(&p)]));
    assert_eq!(info["encrypted"], json!(true));
    assert_eq!(info["format"]["version"], json!("4.x"));
}

#[test]
fn japanese_cp932_and_encoding_override() {
    let t = Tmp::new("sjis");
    // 顧客名 / 山田太郎 / ① (NEC special character, CP932 only)
    let name = b"\x8c\xda\x8b\x71\x96\xbc";
    let db_fields: Vec<(u8, u8, &[u8])> = vec![(ALPHA, 20, name)];
    let mut db = Db::new(
        db_fields,
        vec![
            alpha(b"\x8e\x52\x93\x63\x91\xbe\x98\x59", 20),
            alpha(b"\x87\x40", 20),
        ],
    );
    db.code_page = 932;
    let p = t.write("KOKYAKU.DB", &db.build());
    let r = rows(&px(&["export", s(&p)]));
    assert_eq!(r[0], json!({"顧客名": "山田太郎"}));
    assert_eq!(r[1], json!({"顧客名": "①"}));
    let info = json_of(&px(&["info", s(&p)]));
    assert_eq!(info["codePage"]["encoding"], json!("shift_jis"));
    assert_eq!(info["codePage"]["header"], json!(932));

    // No code page recorded: decoded as cp1252 with a warning; --encoding fixes it.
    db.code_page = 0;
    let p = t.write("NOCP.DB", &db.build());
    let o = px(&["export", s(&p)]);
    assert!(stderr(&o).contains("no code page is recorded"));
    let r = rows(&px(&["export", s(&p), "--encoding", "cp932"]));
    assert_eq!(r[0], json!({"顧客名": "山田太郎"}));
}

#[test]
fn paradox3_layout() {
    let t = Tmp::new("px3");
    let mut db = Db::new(
        vec![(ALPHA, 6, b"Code"), (NUMBER, 8, b"Price")],
        vec![[alpha(b"A1", 6), double(9.99)].concat()],
    );
    db.version = 3;
    db.block_code = 1;
    let p = t.write("OLD.DB", &db.build());
    let o = px(&["export", s(&p)]);
    assert!(o.status.success(), "{}", stderr(&o));
    assert_eq!(rows(&o), vec![json!({"Code": "A1", "Price": 9.99})]);
    let info = json_of(&px(&["info", s(&p)]));
    assert_eq!(info["format"]["version"], json!("3.0"));
    assert_eq!(info["codePage"]["encoding"], json!("cp437"));
    assert_eq!(info["blockSize"], json!(1024));
}

#[test]
fn not_paradox_and_directories() {
    let t = Tmp::new("dir");
    let db = Db::new(vec![(LONG, 4, b"N")], (1..=3).map(long).collect());
    t.write("A.DB", &db.build());
    t.write("b.db", &db.build());
    let sqlite = {
        let mut v = b"SQLite format 3\0".to_vec();
        v.resize(4096, 0);
        v
    };
    t.write("other.db", &sqlite);
    t.write("notes.txt", b"hello");

    let o = px(&["export", s(&t.0.join("other.db"))]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stderr(&o).contains("not a Paradox table"), "{}", stderr(&o));

    let d = json_of(&px(&["dump", s(&t.0), "--no-rows"]));
    assert_eq!(
        d["summary"],
        json!({"candidates": 3, "read": 2, "incomplete": 0, "notParadox": 1})
    );
    assert_eq!(d["tables"][0]["table"], json!("A"));
    assert!(
        d["tables"][2]["error"]
            .as_str()
            .unwrap()
            .contains("not a Paradox table")
    );

    let out = t.0.join("export");
    let o = px(&["export", s(&t.0), "-f", "jsonl", "-o", s(&out)]);
    assert!(o.status.success(), "{}", stderr(&o));
    let rep = json_of(&o);
    assert_eq!(rep["summary"]["exported"], json!(2));
    assert_eq!(rep["summary"]["notParadox"], json!(1));
    let a = std::fs::read_to_string(out.join("A.jsonl")).unwrap();
    assert_eq!(a, "{\"N\":1}\n{\"N\":2}\n{\"N\":3}\n");
    assert!(out.join("b.jsonl").exists());
}

#[test]
fn rejects_inconsistent_schema() {
    let t = Tmp::new("bad");
    let db = Db::new(vec![(LONG, 4, b"N")], vec![long(1)]);
    let mut b = db.build();
    b[0] = 5; // record size no longer matches the field widths
    let p = t.write("BAD.DB", &b);
    let o = px(&["info", s(&p)]);
    assert_eq!(o.status.code(), Some(1));
    assert!(
        stderr(&o).contains("field widths add up to 4"),
        "{}",
        stderr(&o)
    );
    // Garbage and tiny files never crash.
    for (i, junk) in [vec![], vec![0xFFu8; 10], vec![0x41u8; 3000]]
        .iter()
        .enumerate()
    {
        let p = t.write(&format!("J{i}.DB"), junk);
        assert_eq!(px(&["export", s(&p)]).status.code(), Some(1));
    }
}
