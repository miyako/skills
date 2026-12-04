//! End-to-end tests: synthetic PC/IXF files written to a temporary
//! directory and read back through the ixf2json binary.

mod fixture;

use fixture::*;
use serde_json::{Value as J, json};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

struct Tmp(PathBuf);

impl Tmp {
    fn new(name: &str) -> Tmp {
        let p = std::env::temp_dir().join(format!("ixf2json-test-{}-{name}", std::process::id()));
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

fn ixf(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ixf2json"))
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

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

/// One column of every common type, a row of values, a row of NULLs and
/// negatives/zeros, plus a Db2 index record.
fn scalar_file() -> Vec<u8> {
    let l = Layout::new(vec![
        col("ID", 496, "").key(1),
        col("S", 500, "").null(),
        col("BIG", 492, "").null(),
        col("PRICE", 484, "00902").null(),
        col("RATE", 480, "00008").null(),
        col("R4", 480, "00004").null(),
        col("CODE", 452, "00010").null(),
        col("NAME", 448, "00040").null(),
        col("BORN", 384, "").null(),
        col("AT", 388, "").null(),
        col("TS", 392, "00026").null(),
        col("KANA", 464, "00010").null(),
        col("RAW", 912, "00004").null(),
        col("BITS", 448, "00008").cp(0, 0).null(),
        col("NOTE", 408, "").null(),
    ]);
    let mut f = l.heading(b"CUSTOMERS", 1208, 1200);
    f.extend(index_record(
        "CUST_NAME_IX",
        "CUSTOMERS",
        b'D',
        "+NAME-BORN",
    ));
    f.extend(l.row(&[
        i32le(1001),
        i16le(7),
        i64le(9_007_199_254_740_993),
        packed("1234567", false, 9),
        f64le(19.68503937007874),
        f32le(0.1),
        fixed(b"AB", 10),
        var("山田 太郎".as_bytes()),
        fixed(b"1987-06-05", 10),
        fixed(b"23.59.58", 8),
        fixed(b"2024-01-31-12.34.56.123456", 26),
        vargraphic(&utf16be("ヤマダ")),
        Some(vec![0xde, 0xad, 0xbe, 0xef]),
        var(&[0x00, 0xff]),
        lob("memo, with \"quotes\"\nand a newline".as_bytes()),
    ]));
    f.extend(l.row(&[
        i32le(1002),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ]));
    f.extend(l.row(&[
        i32le(-1),
        i16le(-32768),
        i64le(0),
        packed("5", true, 9),
        f64le(-0.0),
        f32le(-2.5),
        fixed(b"", 10),
        var(b""),
        fixed(b"2000-02-29", 10),
        fixed(b"00.00.00", 8),
        fixed(b"0001-01-01-00.00.00.000000", 26),
        vargraphic(b""),
        Some(vec![0, 0, 0, 0]),
        var(b""),
        lob(b""),
    ]));
    f
}

#[test]
fn scalar_types_json() {
    let t = Tmp::new("scalar");
    let p = t.write("customers.ixf", &scalar_file());
    let o = ixf(&["export", s(&p)]);
    assert_eq!(o.status.code(), Some(0), "{}", stderr(&o));
    let r = rows(&o);
    assert_eq!(r.len(), 3);
    assert_eq!(
        r[0],
        json!({
            "ID": 1001, "S": 7, "BIG": 9007199254740993u64, "PRICE": 12345.67,
            "RATE": 19.68503937007874, "R4": 0.1, "CODE": "AB        ",
            "NAME": "山田 太郎", "BORN": "1987-06-05", "AT": "23:59:58",
            "TS": "2024-01-31T12:34:56.123456", "KANA": "ヤマダ",
            "RAW": {"bytes": 4, "hex": "deadbeef"},
            "BITS": {"bytes": 2, "hex": "00ff"},
            "NOTE": "memo, with \"quotes\"\nand a newline",
        })
    );
    // Exact: the text of the numbers is kept (arbitrary precision).
    let text = stdout(&o);
    assert!(text.contains("\"PRICE\":12345.67"), "{text}");
    assert!(text.contains("\"BIG\":9007199254740993"));
    assert_eq!(r[1]["ID"], 1002);
    for k in [
        "S", "BIG", "PRICE", "RATE", "CODE", "NAME", "BORN", "TS", "KANA", "RAW", "NOTE",
    ] {
        assert_eq!(r[1][k], J::Null, "{k}");
    }
    assert_eq!(r[2]["S"], -32768);
    assert!(text.contains("\"PRICE\":-0.05"));
    assert!(text.contains("\"RATE\":-0.0"));
    assert_eq!(r[2]["R4"], -2.5);
    assert_eq!(r[2]["CODE"], "          ");
    assert_eq!(r[2]["NAME"], "");
    assert_eq!(r[2]["NOTE"], "");
    assert_eq!(r[2]["BORN"], "2000-02-29");

    let o = ixf(&[
        "export",
        s(&p),
        "--trim",
        "--limit",
        "1",
        "--recno",
        "--location",
    ]);
    let r = rows(&o);
    assert_eq!(r.len(), 1);
    assert_eq!(r[0]["CODE"], "AB");
    assert_eq!(r[0]["_recno"], 1);
    assert!(r[0]["_offset"].as_u64().unwrap() > 0);
}

#[test]
fn csv_sql_ndjson() {
    let t = Tmp::new("formats");
    let p = t.write("c.ixf", &scalar_file());
    let o = ixf(&["export", s(&p), "-f", "csv", "--null", "\\N", "--trim"]);
    assert_eq!(o.status.code(), Some(0), "{}", stderr(&o));
    let csv = stdout(&o);
    let lines: Vec<&str> = csv.split("\r\n").collect();
    assert_eq!(
        lines[0],
        "ID,S,BIG,PRICE,RATE,R4,CODE,NAME,BORN,AT,TS,KANA,RAW,BITS,NOTE"
    );
    assert!(lines[1].starts_with("1001,7,9007199254740993,12345.67,19.68503937007874,0.1,AB,山田 太郎,1987-06-05,23:59:58,2024-01-31T12:34:56.123456,ヤマダ,deadbeef,00ff,\"memo, with \"\"quotes\"\"\nand a newline\""), "{}", lines[1]);
    assert_eq!(
        lines[2],
        "1002,\\N,\\N,\\N,\\N,\\N,\\N,\\N,\\N,\\N,\\N,\\N,\\N,\\N,\\N"
    );
    let o = ixf(&[
        "export",
        s(&p),
        "-f",
        "csv",
        "--delimiter",
        ";",
        "--no-header",
        "--binary",
        "base64",
    ]);
    assert!(stdout(&o).starts_with("1001;7;"));
    assert!(stdout(&o).contains(";3q2+7w==;"));

    let o = ixf(&["export", s(&p), "-f", "sql"]);
    let sql = stdout(&o);
    assert!(
        sql.contains("INSERT INTO \"CUSTOMERS\" (\"ID\", \"S\""),
        "{sql}"
    );
    assert!(sql.contains("12345.67, 19.68503937007874"));
    assert!(sql.contains("X'deadbeef'"));
    assert!(sql.contains("'memo, with \"quotes\"\nand a newline'"));
    assert!(sql.contains("(1002, NULL, NULL"));

    let o = ixf(&["export", s(&p), "-f", "jsonl"]);
    let lines: Vec<J> = stdout(&o)
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[2]["ID"], -1);
}

#[test]
fn schema_indexes_ddl_info_verify() {
    let t = Tmp::new("schema");
    let p = t.write("c.ixf", &scalar_file());
    let o = ixf(&["schema", s(&p)]);
    assert_eq!(o.status.code(), Some(0), "{}", stderr(&o));
    let j = json_of(&o);
    assert_eq!(j["table"], "CUSTOMERS");
    assert_eq!(j["schema"], "APP");
    assert_eq!(j["primaryKey"], json!(["ID"]));
    assert_eq!(j["primaryKeyName"], "PK_TEST");
    let cols = j["columns"].as_array().unwrap();
    assert_eq!(cols.len(), 15);
    assert_eq!(cols[0]["type"], "INTEGER");
    assert_eq!(cols[0]["nullable"], false);
    assert_eq!(cols[0]["keyPosition"], 1);
    assert_eq!(cols[3]["type"], "DECIMAL(9,2)");
    assert_eq!(
        (cols[3]["precision"].clone(), cols[3]["scale"].clone()),
        (json!(9), json!(2))
    );
    assert_eq!(cols[4]["type"], "DOUBLE");
    assert_eq!(cols[5]["type"], "REAL");
    assert_eq!(cols[7]["type"], "VARCHAR(40)");
    assert_eq!(cols[7]["codePage"]["encoding"], "utf-8");
    assert_eq!(cols[10]["type"], "TIMESTAMP(6)");
    assert_eq!(cols[11]["codePage"]["encoding"], "utf-16be");
    assert_eq!(cols[13]["type"], "VARCHAR(8) FOR BIT DATA");
    assert_eq!(cols[13]["forBitData"], true);
    assert_eq!(cols[14]["ixfTypeCode"], 408);
    let ix = &j["indexes"][0];
    assert_eq!(ix["name"], "CUST_NAME_IX");
    assert_eq!(ix["unique"], false);
    assert_eq!(
        ix["columns"],
        json!([{"name": "NAME", "order": "ASC"}, {"name": "BORN", "order": "DESC"}])
    );

    let o = ixf(&["schema", s(&p), "--ddl", "sqlite"]);
    let ddl = stdout(&o);
    assert!(ddl.contains("\"ID\" INTEGER NOT NULL, -- INTEGER"), "{ddl}");
    assert!(ddl.contains("\"PRICE\" NUMERIC, -- DECIMAL(9,2)"));
    assert!(ddl.contains("PRIMARY KEY (\"ID\")"));
    assert!(
        ddl.contains(
            "CREATE INDEX \"CUST_NAME_IX\" ON \"CUSTOMERS\" (\"NAME\" ASC, \"BORN\" DESC);"
        )
    );

    let o = ixf(&["info", s(&p)]);
    let j = json_of(&o);
    assert_eq!(j["format"]["version"], "0002");
    assert_eq!(j["format"]["product"], "DB2    11.05");
    assert_eq!(j["codePage"]["encoding"], "utf-8");
    assert_eq!(j["tableRecord"]["machineFormat"], "PC");
    assert_eq!(j["rows"]["read"], 3);
    assert_eq!(j["records"]["data"], 3);
    assert_eq!(j["records"]["application"], 1);
    assert_eq!(j["applicationRecords"][0]["subtypeName"], "index");
    assert_eq!(j["lobs"]["inline"], 2); // non-NULL inline LOB values
    assert_eq!(j["complete"], true);
    assert_eq!(j["warnings"], json!([]));

    let o = ixf(&["verify", s(&p)]);
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    assert_eq!(json_of(&o)["ok"], true);

    let o = ixf(&["records", s(&p)]);
    let txt = stdout(&o);
    assert!(txt.contains("Header: IXF 0002"), "{txt}");
    assert!(txt.contains("Table CUSTOMERS (schema APP)"));
    assert!(txt.contains("Column 15: NOTE type 408"));
    assert!(txt.contains("Application \"DB2    02.00\" subtype I"));
    assert!(txt.contains("Data, identifier 001"));
    let o = ixf(&["records", s(&p), "--json"]);
    let first: J = serde_json::from_str(stdout(&o).lines().next().unwrap()).unwrap();
    assert_eq!(first["type"], "H");
    assert_eq!(first["offset"], 0);
}

/// Columns spread over three D records per row.
fn multi_layout() -> Layout {
    Layout::new(vec![
        col("K", 496, ""),
        col("A", 452, "00005"),
        col("B", 448, "00010").drid(2).null(),
        col("C", 500, "").drid(3),
    ])
}

#[test]
fn rows_across_d_records() {
    let t = Tmp::new("multi");
    let l = multi_layout();
    let mut f = l.heading(b"WIDE", 1252, 0);
    f.extend(l.row(&[i32le(1), fixed(b"abc", 5), var(b"x"), i16le(10)]));
    // An application record between rows is allowed.
    f.extend(app(b"OTHERAPP", b"anything"));
    f.extend(l.row(&[i32le(2), fixed(b"def", 5), None, i16le(20)]));
    let p = t.write("wide.ixf", &f);
    let o = ixf(&["export", s(&p), "--trim"]);
    assert_eq!(o.status.code(), Some(0), "{}", stderr(&o));
    assert_eq!(
        rows(&o),
        vec![
            json!({"K": 1, "A": "abc", "B": "x", "C": 10}),
            json!({"K": 2, "A": "def", "B": null, "C": 20}),
        ]
    );
    let j = json_of(&ixf(&["info", s(&p)]));
    assert_eq!(j["dataRecordsPerRow"], 3);
    assert_eq!(j["records"]["data"], 6);
    assert_eq!(j["applicationRecords"][0]["applicationId"], "OTHERAPP");

    // Drop the second D record of row 1 and the first one of row 2.
    let recs: Vec<Vec<u8>> = {
        let mut v = Vec::new();
        let mut rest = &f[..];
        while !rest.is_empty() {
            let n: usize = std::str::from_utf8(&rest[..6]).unwrap().parse().unwrap();
            v.push(rest[..6 + n].to_vec());
            rest = &rest[6 + n..];
        }
        v
    };
    let heading = 2 + 4;
    let mut g: Vec<u8> = recs[..heading].concat();
    g.extend(&recs[heading]); // row 1, D1
    g.extend(&recs[heading + 2]); // row 1, D3 (D2 missing)
    g.extend(&recs[heading + 3]); // A
    g.extend(&recs[heading + 5]); // row 2, D2 without D1: orphan
    g.extend(&recs[heading + 6]); // row 2, D3: orphan
    let p = t.write("broken.ixf", &g);
    let o = ixf(&["export", s(&p)]);
    assert_eq!(o.status.code(), Some(2));
    let r = rows(&o);
    assert_eq!(r.len(), 1);
    assert_eq!(r[0]["_incomplete"], true);
    assert_eq!(r[0]["C"], 10);
    assert!(r[0]["B"]["invalid"].as_str().unwrap().contains("missing"));
    let e = stderr(&o);
    assert!(e.contains("D record(s) 2 missing"), "{e}");
    assert!(e.contains("continuation record without a row start"), "{e}");
    let v = json_of(&ixf(&["verify", s(&p)]));
    assert_eq!(v["ok"], false);
}

#[test]
fn truncated_and_not_ixf() {
    let t = Tmp::new("trunc");
    let l = multi_layout();
    let mut f = l.heading(b"WIDE", 1252, 0);
    f.extend(l.row(&[i32le(1), fixed(b"abc", 5), var(b"x"), i16le(10)]));
    f.extend(l.row(&[i32le(2), fixed(b"def", 5), var(b"y"), i16le(20)]));
    let cut = &f[..f.len() - 3];
    let p = t.write("cut.ixf", cut);
    let o = ixf(&["export", s(&p)]);
    assert_eq!(o.status.code(), Some(2));
    let r = rows(&o);
    assert_eq!(r.len(), 2);
    assert_eq!(r[1]["_incomplete"], true);
    assert!(stderr(&o).contains("OUTPUT IS INCOMPLETE"));
    assert!(stderr(&o).contains("truncated"));
    let o = ixf(&["records", s(&p)]);
    assert_eq!(o.status.code(), Some(2));
    assert!(stdout(&o).contains("ERROR"));

    let p = t.write("x.ixf", b"SQLite format 3\0........");
    let o = ixf(&["export", s(&p)]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stderr(&o).contains("not a PC/IXF file"));
    let p = t.write("y.ixf", &record(b'H', b"XYZ0002"));
    assert!(stderr(&ixf(&["info", s(&p)])).contains("format identifier"));
    let p = t.write("z.ixf", b"");
    assert_eq!(ixf(&["schema", s(&p)]).status.code(), Some(1));
}

fn lob_file(dir: &Tmp) -> PathBuf {
    let l = Layout::new(vec![
        col("ID", 496, ""),
        {
            let mut c = col("DOC", 964, "").null();
            c.lob_len = Some(1_048_576);
            c
        },
        col("PIC", 960, "").null(),
        col("X", 988, "").null(),
    ]);
    // LOB file: text then a PNG signature; XML file with two documents.
    let mut lobs = "Hello, 世界".as_bytes().to_vec();
    let png_off = lobs.len();
    lobs.extend(b"\x89PNG\r\n\x1a\nrest-of-image");
    dir.write("export.001.lob", &lobs);
    let doc1 = "<a>1</a>";
    let doc2 = "<b>é</b>";
    dir.write("export.001.xml", format!("{doc1}{doc2}").as_bytes());
    let lls = |s: &str| var(s.as_bytes());
    let mut f = l.heading(b"DOCS", 1208, 1200);
    f.extend(l.row(&[
        i32le(1),
        lls("export.001.lob.0.13/"),
        lls(&format!("export.001.lob.{png_off}.21/")),
        var(b"<XDS FIL='export.001.xml' OFF='0' LEN='8' SCH='APP.S1' />"),
    ]));
    f.extend(l.row(&[
        i32le(2),
        lls("export.001.lob.0.-1/"),
        None,
        var(format!("<XDS FIL='export.001.xml' OFF='8' LEN='{}' />", doc2.len()).as_bytes()),
    ]));
    dir.write("docs.ixf", &f)
}

#[test]
fn lob_and_xml_references() {
    let t = Tmp::new("lobs");
    let p = lob_file(&t);
    let o = ixf(&["export", s(&p)]);
    assert_eq!(o.status.code(), Some(0), "{}", stderr(&o));
    let r = rows(&o);
    assert_eq!(r[0]["DOC"], "Hello, 世界");
    assert_eq!(r[0]["PIC"]["bytes"], 21);
    assert_eq!(r[0]["PIC"]["file"], "export.001.lob");
    assert!(r[0]["PIC"].get("hex").is_none());
    assert_eq!(r[0]["X"], "<a>1</a>");
    assert_eq!(r[1]["DOC"], J::Null);
    assert_eq!(r[1]["PIC"], J::Null);
    assert_eq!(r[1]["X"], "<b>é</b>");

    let o = ixf(&["export", s(&p), "--blobs", "base64"]);
    let r = rows(&o);
    assert_eq!(r[0]["PIC"]["format"], "png");
    assert!(
        r[0]["PIC"]["base64"]
            .as_str()
            .unwrap()
            .starts_with("iVBORw0K")
    );

    let out = t.0.join("blobs");
    let o = ixf(&["export", s(&p), "--blobs", s(&out)]);
    assert_eq!(o.status.code(), Some(0), "{}", stderr(&o));
    let r = rows(&o);
    assert_eq!(r[0]["PIC"]["path"], "DOCS/PIC/000001.png");
    let written = std::fs::read(out.join("DOCS/PIC/000001.png")).unwrap();
    assert!(written.starts_with(b"\x89PNG") && written.len() == 21);

    let o = ixf(&["export", s(&p), "--no-resolve"]);
    assert_eq!(o.status.code(), Some(0));
    let r = rows(&o);
    assert_eq!(
        r[0]["DOC"],
        json!({"lls": "export.001.lob.0.13/", "file": "export.001.lob", "offset": 0, "length": 13})
    );
    assert_eq!(r[0]["X"]["schema"], "APP.S1");

    let j = json_of(&ixf(&["info", s(&p)]));
    assert_eq!(j["lobs"]["references"], 3); // the NULL-indicator one is not a reference
    assert_eq!(j["lobs"]["resolved"], 2);
    assert_eq!(j["xml"]["resolved"], 2);

    // Resources elsewhere: missing, then found with --resource-dir.
    let moved = Tmp::new("lobs-moved");
    let q = moved.write("docs.ixf", &std::fs::read(&p).unwrap());
    let o = ixf(&["export", s(&q)]);
    assert_eq!(o.status.code(), Some(2));
    let r = rows(&o);
    assert!(
        r[0]["DOC"]["problem"]
            .as_str()
            .unwrap()
            .contains("not found")
    );
    assert_eq!(r[0]["DOC"]["lls"], "export.001.lob.0.13/");
    assert!(r[0]["X"]["problem"].is_string());
    let v = json_of(&ixf(&["verify", s(&q)]));
    assert_eq!(v["ok"], false);
    let o = ixf(&["export", s(&q), "--resource-dir", s(&t.0)]);
    assert_eq!(o.status.code(), Some(0), "{}", stderr(&o));
}

#[test]
fn references_cannot_escape_the_resource_directory() {
    let t = Tmp::new("escape");
    t.write("secret.txt", b"top secret");
    let inner = t.0.join("inner");
    std::fs::create_dir_all(&inner).unwrap();
    let l = Layout::new(vec![col("DOC", 964, "").null(), col("X", 988, "").null()]);
    let mut f = l.heading(b"T", 1208, 1200);
    f.extend(l.row(&[
        var(b"../secret.txt.0.10/"),
        var(b"<XDS FIL='/etc/passwd' />"),
    ]));
    f.extend(l.row(&[var(b"secret.txt.5.100/"), None]));
    let p = inner.join("t.ixf");
    std::fs::write(&p, &f).unwrap();
    std::fs::copy(t.0.join("secret.txt"), inner.join("secret.txt")).unwrap();
    let o = ixf(&["export", s(&p)]);
    assert_eq!(o.status.code(), Some(2));
    let r = rows(&o);
    assert!(r[0]["DOC"]["problem"].as_str().unwrap().contains("refused"));
    assert!(r[0]["X"]["problem"].as_str().unwrap().contains("refused"));
    assert!(
        r[1]["DOC"]["problem"]
            .as_str()
            .unwrap()
            .contains("beyond the end")
    );
    assert!(!stdout(&o).contains("top secret"));
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(t.0.join("secret.txt"), inner.join("link.lob")).unwrap();
        let mut f = l.heading(b"T", 1208, 1200);
        f.extend(l.row(&[var(b"link.lob.0.10/"), None]));
        std::fs::write(&p, &f).unwrap();
        let o = ixf(&["export", s(&p)]);
        assert!(
            rows(&o)[0]["DOC"]["problem"]
                .as_str()
                .unwrap()
                .contains("outside")
        );
    }
}

#[test]
fn japanese_code_pages() {
    let t = Tmp::new("sjis");
    let l = Layout::new(vec![
        col("ID", 496, "").raw_name(b"\x94\xd4\x8d\x86"), // 番号
        col("NAME", 448, "00020")
            .cp(943, 941)
            .raw_name(b"\x96\xbc\x91\x4f"), // 名前
        col("KANA", 468, "00003").cp(0, 941),
    ]);
    let mut f = l.heading(b"\x8c\xda\x8b\x71", 943, 941); // 顧客
    f.extend(l.row(&[
        i32le(1),
        var(b"\x8eR\x93c \x87\x40"),           // 山田 ①
        fixed(b"\x83\x5e\x83\x8d\x81\x5b", 6), // タロー
    ]));
    let p = t.write("kokyaku.ixf", &f);
    let o = ixf(&["export", s(&p)]);
    assert_eq!(o.status.code(), Some(0), "{}", stderr(&o));
    assert_eq!(
        rows(&o),
        vec![json!({"番号": 1, "名前": "山田 ①", "KANA": "タロー"})]
    );
    let j = json_of(&ixf(&["schema", s(&p)]));
    assert_eq!(j["table"], "顧客");
    assert_eq!(j["columns"][1]["codePage"]["encoding"], "shift_jis");
    assert_eq!(j["columns"][0]["rawName"], "94d48d86");
    // Overriding with a wrong encoding shows invalid text, kept as raw.
    let o = ixf(&["export", s(&p), "--encoding", "utf-8"]);
    assert_eq!(o.status.code(), Some(2));
    let r = rows(&o);
    assert!(
        r[0].as_object()
            .unwrap()
            .values()
            .any(|v| v.get("raw").is_some())
    );
}

#[test]
fn unsupported_code_page_and_type() {
    let t = Tmp::new("unsup");
    let l = Layout::new(vec![
        col("E", 452, "00003").cp(37, 0), // EBCDIC: not guessed
        col("Q", 777, "00004"),
    ]);
    let mut f = l.heading(b"T", 1252, 0);
    f.extend(l.row(&[fixed(b"\xc1\xc2\xc3", 3), Some(vec![1, 2, 3, 4])]));
    let p = t.write("u.ixf", &f);
    let o = ixf(&["export", s(&p)]);
    assert_eq!(o.status.code(), Some(2));
    let r = rows(&o);
    assert_eq!(
        r[0]["E"],
        json!({"invalid": "unsupported code page 37/0", "raw": "c1c2c3"})
    );
    assert_eq!(r[0]["Q"], json!({"unsupported": "777", "raw": "01020304"}));
    let o = ixf(&["export", s(&p), "--encoding", "cp1252"]);
    assert_eq!(rows(&o)[0]["E"], "ÁÂÃ");
    let v = json_of(&ixf(&["verify", s(&p)]));
    assert_eq!(v["ok"], false);
}

#[test]
fn float_byte_order() {
    let t = Tmp::new("float");
    let l = Layout::new(vec![col("F", 480, "00008").null()]);
    let mut f = l.heading(b"T", 1252, 0);
    f.extend(l.row(&[f64be(0.0)]));
    f.extend(l.row(&[f64be(123.45)]));
    f.extend(l.row(&[f64be(-7.25)]));
    let p = t.write("be.ixf", &f);
    let o = ixf(&["export", s(&p)]);
    assert_eq!(
        rows(&o),
        vec![json!({"F": 0.0}), json!({"F": 123.45}), json!({"F": -7.25})]
    );
    let j = json_of(&ixf(&["schema", s(&p)]));
    assert_eq!(j["columns"][0]["byteOrder"], "little-endian (undecided)");
    let j = json_of(&ixf(&["info", s(&p)]));
    assert_eq!(j["warnings"], json!([]));
    let o = ixf(&["export", s(&p), "--float-order", "little"]);
    assert!(
        stderr(&o).contains("look implausible in little-endian"),
        "{}",
        stderr(&o)
    );
    // NaN and infinities are strings.
    let mut f = l.heading(b"T", 1252, 0);
    f.extend(l.row(&[f64le(f64::INFINITY)]));
    f.extend(l.row(&[f64le(f64::NAN)]));
    let p = t.write("nan.ixf", &f);
    let o = ixf(&["export", s(&p), "--float-order", "little"]);
    assert_eq!(
        rows(&o),
        vec![json!({"F": "Infinity"}), json!({"F": "NaN"})]
    );
}

#[test]
fn stdin_and_directories() {
    let t = Tmp::new("dirs");
    t.write("a.ixf", &scalar_file());
    let l = multi_layout();
    let mut f = l.heading(b"WIDE", 1252, 0);
    f.extend(l.row(&[i32le(1), fixed(b"abc", 5), var(b"x"), i16le(10)]));
    t.write("B.IXF", &f);
    t.write("notes.txt", b"ignored");
    t.write("bad.ixf", b"garbage!");

    let mut child = Command::new(env!("CARGO_BIN_EXE_ixf2json"))
        .args(["export", "-", "-f", "ndjson"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(&f).unwrap();
    let o = child.wait_with_output().unwrap();
    assert_eq!(o.status.code(), Some(0), "{}", stderr(&o));
    assert_eq!(stdout(&o).lines().count(), 1);

    let out = t.0.join("out");
    let o = ixf(&["export", s(&t.0), "-f", "csv", "-o", s(&out)]);
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));
    let j = json_of(&o);
    assert_eq!(j["summary"]["exported"], 2);
    assert_eq!(j["summary"]["notIxf"], 1);
    assert!(out.join("a.csv").exists() && out.join("B.csv").exists());

    let o = ixf(&["dump", s(&t.0), "--no-rows"]);
    let j = json_of(&o);
    let tables = j["tables"].as_array().unwrap();
    assert_eq!(tables.len(), 3);
    let c = tables.iter().find(|t| t["table"] == "CUSTOMERS").unwrap();
    assert_eq!(c["rows"], J::Null);
    assert_eq!(c["info"]["rows"]["read"], 3);
    assert_eq!(j["summary"]["notIxf"], 1);
    let o = ixf(&["dump", s(&t.0.join("B.IXF"))]);
    assert_eq!(o.status.code(), Some(0));
    assert_eq!(json_of(&o)["tables"][0]["rows"][0]["K"], 1);
}

#[test]
fn malformed_d_records() {
    let t = Tmp::new("malformed");
    let l = Layout::new(vec![
        col("N", 448, "00004").null(),
        col("D", 484, "00502"),
        col("DT", 384, ""),
    ]);
    let mut f = l.heading(b"T", 1208, 1200);
    // VARCHAR length larger than its maximum; bad sign nibble; bad date.
    let mut row = l.row(&[
        var(b"abcd"),
        packed("12345", false, 5),
        fixed(b"2024-13-01", 10),
    ]);
    let p = 6 + 1 + 3 + 4; // start of IXFDCOLS
    row[p + 2] = 9; // length 9 > 4
    let dpos = p + 2 + 2 + 4;
    row[dpos + 2] = 0x51; // sign nibble 1
    f.extend(row);
    // A short D record: columns beyond its end.
    f.extend(data(1, &[0, 0, 1, 0]));
    // Invalid null indicator.
    f.extend(data(1, &[0x12, 0x34]));
    let path = t.write("m.ixf", &f);
    let o = ixf(&["export", s(&path)]);
    assert_eq!(o.status.code(), Some(2));
    let r = rows(&o);
    assert!(r[0]["N"]["invalid"].as_str().unwrap().contains("exceeds"));
    assert!(r[0]["D"]["invalid"].as_str().unwrap().contains("sign"));
    assert_eq!(r[0]["DT"]["text"], "2024-13-01");
    assert!(
        r[1]["D"]["invalid"]
            .as_str()
            .unwrap()
            .contains("beyond the end")
    );
    assert!(
        r[2]["N"]["invalid"]
            .as_str()
            .unwrap()
            .contains("null indicator")
    );
}
