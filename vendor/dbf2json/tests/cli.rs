//! End-to-end tests: build small tables byte by byte, run the binary, check
//! the JSON. The fixtures follow the published layouts (VFP "Table File
//! Structure", dBase III/IV memo files) so they exercise the cases the
//! `dbase` crate alone gets wrong.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

struct F {
    name: &'static str,
    ftype: u8,
    len: u8,
    dec: u8,
    flags: u8,
}

const fn f(name: &'static str, ftype: u8, len: u8, dec: u8, flags: u8) -> F {
    F {
        name,
        ftype,
        len,
        dec,
        flags,
    }
}

/// Builds a table: `records` are raw field bytes (deletion flag first).
fn table(
    version: u8,
    ldid: u8,
    fields: &[F],
    records: &[Vec<u8>],
    backlink: Option<&str>,
) -> Vec<u8> {
    let vfp = (0x30..=0x32).contains(&version);
    let header_len = 32 + 32 * fields.len() + 1 + if vfp { 263 } else { 0 };
    // Clipper long Character fields keep the high length byte in `dec`.
    let width = |f: &F| {
        if f.ftype == b'C' && !vfp {
            f.len as usize + 256 * f.dec as usize
        } else {
            f.len as usize
        }
    };
    let rec_len = 1 + fields.iter().map(width).sum::<usize>();
    let mut d = vec![0u8; 32];
    d[0] = version;
    d[1..4].copy_from_slice(&[124, 3, 15]);
    d[4..8].copy_from_slice(&(records.len() as u32).to_le_bytes());
    d[8..10].copy_from_slice(&(header_len as u16).to_le_bytes());
    d[10..12].copy_from_slice(&(rec_len as u16).to_le_bytes());
    d[29] = ldid;
    let mut off = 1u32;
    for f in fields {
        let mut x = [0u8; 32];
        x[..f.name.len()].copy_from_slice(f.name.as_bytes());
        x[11] = f.ftype;
        x[12..16].copy_from_slice(&off.to_le_bytes());
        x[16] = f.len;
        x[17] = f.dec;
        x[18] = f.flags;
        if f.flags & 0x08 != 0 {
            x[19..23].copy_from_slice(&7u32.to_le_bytes());
            x[23] = 1;
        }
        off += width(f) as u32;
        d.extend_from_slice(&x);
    }
    d.push(0x0D);
    if vfp {
        let mut bl = [0u8; 263];
        if let Some(b) = backlink {
            bl[..b.len()].copy_from_slice(b.as_bytes());
        }
        d.extend_from_slice(&bl);
    }
    for r in records {
        assert_eq!(r.len(), rec_len, "fixture record length");
        d.extend_from_slice(r);
    }
    d.push(0x1A);
    d
}

fn pad(s: &[u8], n: usize) -> Vec<u8> {
    let mut v = s.to_vec();
    v.resize(n, b' ');
    v
}

fn rec(parts: &[&[u8]]) -> Vec<u8> {
    parts.concat()
}

/// FPT memo file with 64-byte blocks; returns (bytes, block numbers).
fn fpt(memos: &[(u32, &[u8])]) -> (Vec<u8>, Vec<u32>) {
    let bs = 64usize;
    let mut d = vec![0u8; 512];
    d[6..8].copy_from_slice(&(bs as u16).to_be_bytes());
    let mut blocks = Vec::new();
    for (ty, m) in memos {
        blocks.push((d.len() / bs) as u32);
        d.extend_from_slice(&ty.to_be_bytes());
        d.extend_from_slice(&(m.len() as u32).to_be_bytes());
        d.extend_from_slice(m);
        d.resize(d.len().div_ceil(bs) * bs, 0);
    }
    let next = (d.len() / bs) as u32;
    d[0..4].copy_from_slice(&next.to_be_bytes());
    (d, blocks)
}

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("dbf2json-test-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn run(args: &[&str]) -> (String, String, bool) {
    let o = Command::new(env!("CARGO_BIN_EXE_dbf2json"))
        .args(args)
        .output()
        .unwrap();
    (
        String::from_utf8(o.stdout).unwrap(),
        String::from_utf8_lossy(&o.stderr).into(),
        o.status.success(),
    )
}

fn json(args: &[&str]) -> Value {
    let (out, err, ok) = run(args);
    assert!(ok, "dbf2json {args:?} failed: {err}");
    serde_json::from_str(&out).unwrap_or_else(|e| panic!("bad JSON ({e}):\n{out}"))
}

fn p(path: &Path) -> &str {
    path.to_str().unwrap()
}

/// A Visual FoxPro table with every VFP-only feature.
fn vfp_fixture(dir: &Path) -> PathBuf {
    let fields = [
        f("ID", b'I', 4, 0, 0x08),    // autoincrement
        f("NAME", b'C', 10, 0, 0x02), // nullable
        f("NOTE", b'V', 8, 0, 0x02),  // varchar, nullable
        f("PRICE", b'Y', 8, 4, 0),    // currency
        f("AMOUNT", b'N', 12, 2, 0),  // numeric, exact text
        f("RATIO", b'B', 8, 2, 0),    // double
        f("STAMP", b'T', 8, 0, 0),    // datetime
        f("BORN", b'D', 8, 0, 0),
        f("ACTIVE", b'L', 1, 0, 0),
        f("MEMO", b'M', 4, 0, 0),
        f("PIC", b'G', 4, 0, 0),
        f("_NullFlags", b'0', 1, 0, 0x05),
    ];
    // Text memo in cp1252 (the table's code page), then an OLE blob.
    let (memo, blocks) = fpt(&[(1, b"h\xE9llo\r\nworld"), (2, &[0, 1, 2, 3, 0, 5])]);
    let jd = 2_451_545i32; // 2000-01-01
    let r1 = rec(&[
        b" ",
        &1i32.to_le_bytes(),
        &pad(b"Alice", 10),
        &[b'a', b'b', b'c', 0, 0, 0, 0, 3], // short varchar: length in last byte
        &123_4500i64.to_le_bytes(),         // 123.4500
        b"     1234.50",
        &2.5f64.to_le_bytes(),
        &[jd.to_le_bytes(), 49_530_000i32.to_le_bytes()].concat(),
        b"19991231",
        b"T",
        &blocks[0].to_le_bytes(),
        &blocks[1].to_le_bytes(),
        // Bits in field order: NAME null (0), NOTE varlength (1), NOTE null (2).
        &[0b0000_0010],
    ]);
    let r2 = rec(&[
        b"*",
        &2i32.to_le_bytes(),
        &pad(b"", 10),
        &pad(b"", 8),
        &(-5i64).to_le_bytes(),
        b"            ",
        &0f64.to_le_bytes(),
        &[0u8; 8],
        b"        ",
        b"?",
        &0u32.to_le_bytes(), // empty memo: must not read the header block
        &0u32.to_le_bytes(),
        &[0b0000_0101], // NAME null, NOTE null
    ]);
    let path = dir.join("ITEMS.DBF");
    std::fs::write(
        &path,
        table(0x30, 0x03, &fields, &[r1, r2], Some("shop.dbc")),
    )
    .unwrap();
    std::fs::write(dir.join("ITEMS.FPT"), memo).unwrap();
    path
}

#[test]
fn vfp_types_nulls_and_memos() {
    let dir = tmp("vfp");
    let path = vfp_fixture(&dir);

    let rows = json(&[
        "export",
        p(&path),
        "--deleted",
        "include",
        "--recno",
        "--blobs",
        "hex",
    ]);
    let r = &rows[0];
    assert_eq!(r["_recno"], 1);
    assert_eq!(r["_deleted"], false);
    assert_eq!(r["ID"], 1);
    assert_eq!(r["NAME"], "Alice");
    assert_eq!(r["NOTE"], "abc");
    assert_eq!(r["PRICE"].to_string(), "123.4500");
    assert_eq!(r["AMOUNT"].to_string(), "1234.50");
    assert_eq!(r["RATIO"].to_string(), "2.5");
    assert_eq!(r["STAMP"], "2000-01-01T13:45:30");
    assert_eq!(r["BORN"], "1999-12-31");
    assert_eq!(r["ACTIVE"], true);
    assert_eq!(r["MEMO"], "héllo\r\nworld");
    assert_eq!(r["PIC"]["hex"], "000102030005");
    assert!(r.get("_NullFlags").is_none());
    // Column order is the table's.
    let keys: Vec<&String> = r.as_object().unwrap().keys().collect();
    assert_eq!(keys[2..5], ["ID", "NAME", "NOTE"]);

    let r = &rows[1];
    assert_eq!(r["_deleted"], true);
    assert_eq!(r["NAME"], Value::Null);
    assert_eq!(r["NOTE"], Value::Null);
    assert_eq!(r["PRICE"].to_string(), "-0.0005");
    assert_eq!(r["AMOUNT"], Value::Null);
    assert_eq!(r["STAMP"], Value::Null);
    assert_eq!(r["BORN"], Value::Null);
    assert_eq!(r["ACTIVE"], Value::Null);
    assert_eq!(r["MEMO"], "");
    assert_eq!(r["PIC"], Value::Null);

    // Default export excludes deleted rows and has no meta columns.
    let rows = json(&["export", p(&path)]);
    assert_eq!(rows.as_array().unwrap().len(), 1);
    assert!(rows[0].get("_deleted").is_none());
    assert_eq!(rows[0]["PIC"]["bytes"], 6);

    let info = json(&["info", p(&path)]);
    assert_eq!(info["records"]["total"], 2);
    assert_eq!(info["records"]["deleted"], 1);
    assert_eq!(info["format"]["version"], "0x30");
    assert_eq!(info["codePage"]["encoding"], "cp1252");
    assert_eq!(info["database"]["backlink"], "shop.dbc");
    assert_eq!(info["memo"]["blockSize"], 64);

    let schema = json(&["schema", p(&path)]);
    let fields = schema["fields"].as_array().unwrap();
    assert_eq!(fields[0]["autoIncrement"]["next"], 7);
    assert_eq!(fields[1]["nullable"], true);
    assert_eq!(fields[3]["typeName"], "Currency");
    assert_eq!(fields[11]["system"], true);
}

#[test]
fn csv_and_sql() {
    let dir = tmp("csv");
    let path = vfp_fixture(&dir);
    let (out, _, ok) = run(&["export", p(&path), "-f", "csv", "--deleted", "include"]);
    assert!(ok);
    let mut lines = out.lines();
    assert_eq!(
        lines.next().unwrap(),
        "_deleted,ID,NAME,NOTE,PRICE,AMOUNT,RATIO,STAMP,BORN,ACTIVE,MEMO,PIC"
    );
    assert!(lines.next().unwrap().starts_with("false,1,Alice,"));
    assert!(out.contains("\"héllo\r\nworld\""));

    let (ddl, _, ok) = run(&["schema", p(&path), "--ddl", "sqlite"]);
    assert!(ok);
    assert!(ddl.starts_with("CREATE TABLE \"ITEMS\" (\n  \"ID\" INTEGER, -- I(4) Integer"));
    let (sql, _, ok) = run(&["export", p(&path), "-f", "sql"]);
    assert!(ok);
    assert!(sql.starts_with("INSERT INTO \"ITEMS\" (\"ID\", \"NAME\""));
    assert!(sql.contains("123.4500"));
}

#[test]
fn blobs_to_directory() {
    let dir = tmp("blobs");
    let path = vfp_fixture(&dir);
    let out = dir.join("out");
    let rows = json(&["export", p(&path), "--blobs", p(&out)]);
    let file = rows[0]["PIC"]["file"].as_str().unwrap();
    assert!(Path::new(file).ends_with("ITEMS/PIC/1.bin"), "{file}");
    assert_eq!(std::fs::read(file).unwrap(), [0, 1, 2, 3, 0, 5]);
}

#[test]
fn dbase3_multiblock_memo_and_long_char() {
    let dir = tmp("db3");
    let long = "x".repeat(300) + "END";
    // Clipper long C: length 303 = 47 + 1*256 -> len byte 47, dec byte 1.
    let fields = [
        f("CODE", b'C', 6, 0, 0),
        f("BIG", b'C', 47, 1, 0),
        f("TEXT", b'M', 10, 0, 0),
    ];
    let mut dbt = vec![0u8; 512];
    dbt[0..4].copy_from_slice(&3u32.to_le_bytes());
    let memo_text = "A".repeat(700) + "Z"; // spans two 512-byte blocks
    dbt.extend_from_slice(memo_text.as_bytes());
    dbt.extend_from_slice(&[0x1A, 0x1A]);
    dbt.resize(1536, 0);
    let r1 = rec(&[b" ", b"  0042", &pad(long.as_bytes(), 303), b"         1"]);
    let r2 = rec(&[b" ", b"ABC   ", &pad(b"", 303), b"          "]);
    let path = dir.join("legacy.dbf");
    std::fs::write(&path, table(0x83, 0x00, &fields, &[r1, r2], None)).unwrap();
    std::fs::write(dir.join("legacy.dbt"), dbt).unwrap();

    let rows = json(&["export", p(&path)]);
    // Leading spaces are data (right-aligned codes); trailing padding is not.
    assert_eq!(rows[0]["CODE"], "  0042");
    assert_eq!(rows[0]["BIG"], long);
    assert_eq!(rows[0]["TEXT"].as_str().unwrap().len(), 701);
    assert_eq!(rows[1]["CODE"], "ABC");
    assert_eq!(rows[1]["BIG"], "");
    assert_eq!(rows[1]["TEXT"], "");
    let schema = json(&["schema", p(&path)]);
    assert_eq!(schema["fields"][1]["length"], 303);
    assert_eq!(schema["fields"][1]["decimals"], 0);
}

#[test]
fn encodings_and_bad_values() {
    let dir = tmp("enc");
    let fields = [
        f("NAME", b'C', 8, 0, 0),
        f("D", b'D', 8, 0, 0),
        f("N", b'N', 5, 0, 0),
    ];
    // "日本" in Shift_JIS, invalid date, numeric overflow.
    let r1 = rec(&[b" ", &pad(b"\x93\xFA\x96\x7B", 8), b"20241399", b"*****"]);
    let path = dir.join("jp.dbf");
    std::fs::write(&path, table(0x03, 0x13, &fields, &[r1], None)).unwrap();
    let (out, err, ok) = run(&["export", p(&path)]);
    assert!(ok, "{err}");
    let rows: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(rows[0]["NAME"], "日本");
    assert_eq!(rows[0]["D"], "20241399");
    assert_eq!(rows[0]["N"], Value::Null);
    assert!(err.contains("invalid date"), "{err}");
    assert!(err.contains("numeric overflow"), "{err}");

    // Same bytes, no code page in the header, forced with --encoding.
    let mut data = std::fs::read(&path).unwrap();
    data[29] = 0;
    std::fs::write(&path, data).unwrap();
    let rows = json(&["export", p(&path), "--encoding", "cp932"]);
    assert_eq!(rows[0]["NAME"], "日本");
    let info = json(&["info", p(&path)]);
    assert!(
        info["warnings"][0]
            .as_str()
            .unwrap()
            .contains("no code page")
    );
}

#[test]
fn truncated_file_is_reported() {
    let dir = tmp("trunc");
    let fields = [f("A", b'C', 4, 0, 0)];
    let mut data = table(
        0x03,
        0x03,
        &fields,
        &[rec(&[b" ", b"abcd"]), rec(&[b" ", b"efgh"])],
        None,
    );
    data.truncate(data.len() - 6); // drop most of record 2 and the EOF marker
    let path = dir.join("t.dbf");
    std::fs::write(&path, data).unwrap();
    let info = json(&["info", p(&path)]);
    assert_eq!(info["records"]["total"], 1);
    assert!(info["warnings"][0].as_str().unwrap().contains("truncated"));
}

/// DBC: a VFP table with OBJECTID/PARENTID/OBJECTTYPE/OBJECTNAME/PROPERTY/CODE/RIINFO.
#[test]
fn dbc_long_names() {
    let dir = tmp("dbc");
    let fields = [
        f("OBJECTID", b'I', 4, 0, 0),
        f("PARENTID", b'I', 4, 0, 0),
        f("OBJECTTYPE", b'C', 10, 0, 0),
        f("OBJECTNAME", b'C', 128, 0, 0),
        f("PROPERTY", b'M', 4, 0, 0x04),
        f("CODE", b'M', 4, 0, 0x04),
        f("RIINFO", b'C', 6, 0, 0),
    ];
    let mut prop = Vec::new();
    let path_prop = b"items.dbf\0";
    prop.extend_from_slice(&((7 + path_prop.len()) as u32).to_le_bytes());
    prop.extend_from_slice(&[1, 0, 1]);
    prop.extend_from_slice(path_prop);
    let mut view_prop = Vec::new();
    let sql = b"SELECT * FROM items WHERE active\0";
    view_prop.extend_from_slice(&((7 + sql.len()) as u32).to_le_bytes());
    view_prop.extend_from_slice(&[1, 0, 2]);
    view_prop.extend_from_slice(sql);
    let (memo, b) = fpt(&[
        (1, &prop),
        (1, b"PROCEDURE hello\r\nRETURN 1\r\nENDPROC"),
        (1, &view_prop),
    ]);
    let obj = |id: i32, parent: i32, ty: &str, name: &str, propblk: u32, codeblk: u32| {
        rec(&[
            b" ",
            &id.to_le_bytes(),
            &parent.to_le_bytes(),
            &pad(ty.as_bytes(), 10),
            &pad(name.as_bytes(), 128),
            &propblk.to_le_bytes(),
            &codeblk.to_le_bytes(),
            &pad(b"", 6),
        ])
    };
    let names = [
        "identifier",
        "customer_name",
        "NOTE",
        "PRICE",
        "AMOUNT",
        "RATIO",
        "STAMP",
        "BORN",
        "ACTIVE",
        "MEMO",
        "PIC",
    ];
    let mut records = vec![
        obj(1, 1, "Database", "Database", 0, 0),
        obj(2, 1, "Database", "StoredProceduresSource", 0, b[1]),
        obj(3, 1, "Table", "inventory_items", b[0], 0),
    ];
    for (k, n) in names.iter().enumerate() {
        records.push(obj(10 + k as i32, 3, "Field", n, 0, 0));
    }
    records.push(obj(40, 1, "View", "active_items", b[2], 0));
    std::fs::write(
        dir.join("shop.dbc"),
        table(0x30, 0x03, &fields, &records, None),
    )
    .unwrap();
    std::fs::write(dir.join("shop.dct"), memo).unwrap();

    let d = json(&["dbc", p(&dir.join("shop.dbc"))]);
    assert_eq!(d["tables"][0]["name"], "inventory_items");
    assert_eq!(d["tables"][0]["fields"][1]["name"], "customer_name");
    assert_eq!(d["tables"][0]["path"], "items.dbf");
    assert_eq!(d["views"][0]["sql"], "SELECT * FROM items WHERE active");
    assert!(
        d["storedProcedures"]
            .as_str()
            .unwrap()
            .starts_with("PROCEDURE hello")
    );
    assert_eq!(d["objects"][2]["properties"][0]["value"], "items.dbf");
    assert_eq!(d["objects"][2]["properties"][0]["name"], "path");

    // The table's backlink points at shop.dbc; the long table name differs
    // from the file name, so it is matched through the stored path.
    let path = vfp_fixture(&dir);
    let schema = json(&["schema", p(&path)]);
    assert_eq!(schema["fields"][0]["longName"], "identifier");
    // "NAME" is not a prefix of "customer_name": not applied.
    assert!(schema["fields"][1].get("longName").is_none());
    let info = json(&["info", p(&path)]);
    assert_eq!(info["database"]["table"], "inventory_items");
    let rows = json(&["export", p(&path)]);
    assert_eq!(rows[0]["identifier"], 1);
    let rows = json(&["export", p(&path), "--short-names"]);
    assert_eq!(rows[0]["ID"], 1);
}

/// DBC PROPERTY memo: `[u32 LE length][u16][u8 id][value]` entries.
fn dbc_props(entries: &[(u8, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    for (id, v) in entries {
        out.extend_from_slice(&((7 + v.len()) as u32).to_le_bytes());
        out.extend_from_slice(&[1, 0, *id]);
        out.extend_from_slice(v);
    }
    out
}

/// A FoxPro compact index page holding one leaf of `keys` (sorted, padded
/// to `key_len`), as written for a CDX tag directory. Layout per Harbour's
/// hbrddcdx.h: record/dup/trail bit masks at 14..20, entries from 24, key
/// bytes packed from the end of the page.
fn cdx_leaf(keys: &[(&[u8], u32)], key_len: usize) -> Vec<u8> {
    const PAGE: usize = 512;
    let mut n = vec![0u8; PAGE];
    n[0] = 3; // root + leaf
    n[2..4].copy_from_slice(&(keys.len() as u16).to_le_bytes());
    n[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
    n[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
    n[14..18].copy_from_slice(&0xFFFFu32.to_le_bytes());
    n[18] = 0x0F;
    n[19] = 0x0F;
    n[20] = 16;
    n[21] = 4;
    n[22] = 4;
    n[23] = 3;
    let mut src = PAGE;
    let mut prev: &[u8] = &[];
    for (i, (k, at)) in keys.iter().enumerate() {
        let trimmed = k.iter().rposition(|&c| c != b' ').map_or(0, |p| p + 1);
        let dup = if i == 0 {
            0
        } else {
            k.iter()
                .zip(prev)
                .take_while(|(a, b)| a == b)
                .count()
                .min(trimmed)
        };
        let new = &k[dup..trimmed];
        src -= new.len();
        n[src..src + new.len()].copy_from_slice(new);
        let info: u32 = *at | (dup as u32) << 16 | ((key_len - trimmed) as u32) << 20;
        n[24 + i * 3..27 + i * 3].copy_from_slice(&info.to_le_bytes()[..3]);
        prev = k;
    }
    n
}

/// A 1024-byte compact index tag header with key and FOR expressions.
fn cdx_tag(key: &str, cond: Option<&str>, key_len: u16, opt: u8, descending: bool) -> Vec<u8> {
    let mut h = vec![0u8; 1024];
    h[12..14].copy_from_slice(&key_len.to_le_bytes());
    h[14] = opt | if cond.is_some() { 0x08 } else { 0 };
    h[502..504].copy_from_slice(&(descending as u16).to_le_bytes());
    let mut pool = format!("{key}\0").into_bytes();
    let key_size = pool.len() as u16;
    if let Some(c) = cond {
        pool.extend_from_slice(format!("{c}\0").as_bytes());
        h[504..506].copy_from_slice(&key_size.to_le_bytes());
        h[506..508].copy_from_slice(&((c.len() + 1) as u16).to_le_bytes());
    }
    h[510..512].copy_from_slice(&key_size.to_le_bytes());
    h[512..512 + pool.len()].copy_from_slice(&pool);
    h
}

/// A compound (.cdx) index: header, tag directory leaf, then the given
/// (tag name, tag header) pairs.
fn cdx(tags: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut d = vec![0u8; 1024];
    d[0..4].copy_from_slice(&1024u32.to_le_bytes());
    d[12..14].copy_from_slice(&10u16.to_le_bytes());
    let names: Vec<Vec<u8>> = tags.iter().map(|t| pad(t.0.as_bytes(), 10)).collect();
    let mut dir: Vec<(&[u8], u32)> = names
        .iter()
        .enumerate()
        .map(|(i, n)| (n.as_slice(), (1536 + 1024 * i) as u32))
        .collect();
    dir.sort_by(|a, b| a.0.cmp(b.0));
    d.extend(cdx_leaf(&dir, 10));
    for (_, header) in tags {
        d.extend_from_slice(header);
    }
    d
}

#[test]
fn dbc_keys_relations_and_indexes() {
    let dir = tmp("dbc-rel");
    let fields = [
        f("OBJECTID", b'I', 4, 0, 0),
        f("PARENTID", b'I', 4, 0, 0),
        f("OBJECTTYPE", b'C', 10, 0, 0),
        f("OBJECTNAME", b'C', 128, 0, 0),
        f("PROPERTY", b'M', 4, 0, 0x04),
        f("CODE", b'M', 4, 0, 0x04),
        f("RIINFO", b'C', 6, 0, 0),
    ];
    // Property ids as found in real containers: Table 1 = path,
    // 20 = primary key tag; Field 56 = caption; Index 17 = primary flag;
    // Relation 13 = child tag, 18 = parent table, 19 = parent tag; plus an
    // unnamed id (a field rule) that must come through with its raw value.
    let customers = dbc_props(&[(1, b"customers.dbf\0"), (20, b"custid\0")]);
    let orders = dbc_props(&[(1, b"data\\orders.dbf\0"), (20, b"orderid\0")]);
    let cust_name = dbc_props(&[(56, b"Customer name\0"), (9, b"!EMPTY(name)\0")]);
    let primary = dbc_props(&[(17, &[1])]);
    let relation = dbc_props(&[(13, b"custid\0"), (18, b"customers\0"), (19, b"custid\0")]);
    let (memo, b) = fpt(&[
        (1, &customers),
        (1, &orders),
        (1, &cust_name),
        (1, &primary),
        (1, &relation),
    ]);
    let obj = |id: i32, parent: i32, ty: &str, name: &str, prop: u32, ri: &str| {
        rec(&[
            b" ",
            &id.to_le_bytes(),
            &parent.to_le_bytes(),
            &pad(ty.as_bytes(), 10),
            &pad(name.as_bytes(), 128),
            &prop.to_le_bytes(),
            &0u32.to_le_bytes(),
            &pad(ri.as_bytes(), 6),
        ])
    };
    let records = [
        obj(1, 1, "Database", "Database", 0, ""),
        obj(2, 1, "Table", "customers", b[0], ""),
        obj(3, 2, "Field", "custid", 0, ""),
        obj(4, 2, "Field", "name", b[2], ""),
        obj(5, 2, "Index", "custid", b[3], ""),
        obj(6, 2, "Index", "name", 0, ""),
        obj(7, 1, "Table", "orders", b[1], ""),
        obj(8, 7, "Field", "orderid", 0, ""),
        obj(9, 7, "Field", "custid", 0, ""),
        obj(10, 7, "Index", "orderid", b[3], ""),
        obj(11, 7, "Index", "custid", 0, ""),
        // A relation's parent object is the child table.
        obj(12, 7, "Relation", "Relation 1", b[4], "CRI"),
    ];
    std::fs::write(
        dir.join("sales.dbc"),
        table(0x30, 0x03, &fields, &records, None),
    )
    .unwrap();
    std::fs::write(dir.join("sales.dct"), memo).unwrap();

    let d = json(&["dbc", p(&dir.join("sales.dbc"))]);
    let t = &d["tables"];
    assert_eq!(t.as_array().unwrap().len(), 2);
    assert_eq!(t[0]["name"], "customers");
    assert_eq!(t[0]["primaryKey"], "custid");
    assert_eq!(t[0]["indexes"], serde_json::json!(["custid", "name"]));
    assert_eq!(t[0]["fields"][1]["name"], "name");
    assert_eq!(t[0]["fields"][1]["caption"], "Customer name");
    assert!(t[0]["fields"][0]["caption"].is_null());
    assert_eq!(t[1]["path"], "data\\orders.dbf");
    assert_eq!(t[1]["primaryKey"], "orderid");

    let r = &d["relations"];
    assert_eq!(r.as_array().unwrap().len(), 1);
    assert_eq!(r[0]["childTable"], "orders");
    assert_eq!(r[0]["childTag"], "custid");
    assert_eq!(r[0]["parentTable"], "customers");
    assert_eq!(r[0]["parentTag"], "custid");
    assert_eq!(r[0]["riinfo"], "CRI");

    // Raw objects: named and unnamed ids, binary values as hex.
    let objects = d["objects"].as_array().unwrap();
    let by_id = |id: i64| objects.iter().find(|o| o["id"] == id).unwrap();
    let name_props = &by_id(4)["properties"];
    assert_eq!(name_props[0]["id"], 56);
    assert_eq!(name_props[0]["name"], "caption");
    assert_eq!(name_props[1]["id"], 9);
    assert!(name_props[1].get("name").is_none());
    assert_eq!(name_props[1]["value"], "!EMPTY(name)");
    assert_eq!(by_id(5)["properties"][0]["name"], "isPrimary");
    assert_eq!(by_id(5)["properties"][0]["value"]["hex"], "01");
    assert_eq!(by_id(12)["riinfo"], "CRI");

    // The structural index of a table: `index` on the file, and
    // `info.indexes` picking it up beside the table (any case).
    std::fs::write(
        dir.join("CUSTOMERS.CDX"),
        cdx(&[
            ("CUSTID", cdx_tag("CUSTID", None, 4, 0x01, false)),
            (
                "NAME",
                cdx_tag("UPPER(NAME)", Some(".NOT.DELETED()"), 30, 0, true),
            ),
        ]),
    )
    .unwrap();
    let ix = json(&["index", p(&dir.join("CUSTOMERS.CDX"))]);
    assert_eq!(ix["format"], "cdx");
    let tags = ix["tags"].as_array().unwrap();
    assert_eq!(tags.len(), 2);
    assert_eq!(tags[0]["tag"], "CUSTID");
    assert_eq!(tags[0]["key"], "CUSTID");
    assert_eq!(tags[0]["unique"], true);
    assert!(tags[0]["for"].is_null());
    assert_eq!(tags[0]["keyLength"], 4);
    assert_eq!(tags[1]["tag"], "NAME");
    assert_eq!(tags[1]["key"], "UPPER(NAME)");
    assert_eq!(tags[1]["for"], ".NOT.DELETED()");
    assert_eq!(tags[1]["unique"], false);
    assert_eq!(tags[1]["descending"], true);

    let cust = [f("CUSTID", b'I', 4, 0, 0), f("NAME", b'C', 30, 0, 0)];
    std::fs::write(
        dir.join("customers.dbf"),
        table(
            0x30,
            0x03,
            &cust,
            &[rec(&[b" ", &1i32.to_le_bytes(), &pad(b"Ada", 30)])],
            Some("sales.dbc"),
        ),
    )
    .unwrap();
    let info = json(&["info", p(&dir.join("customers.dbf"))]);
    assert_eq!(info["database"]["table"], "customers");
    assert_eq!(info["indexes"][0]["format"], "cdx");
    assert_eq!(info["indexes"][0]["tags"][1]["key"], "UPPER(NAME)");

    // Single-tag index files.
    std::fs::write(
        dir.join("ordcust.idx"),
        cdx_tag("CUSTID", Some("CUSTID > 0"), 4, 0, false),
    )
    .unwrap();
    let ix = json(&["index", p(&dir.join("ordcust.idx"))]);
    assert_eq!(ix["format"], "idx");
    assert_eq!(ix["tags"][0]["key"], "CUSTID");
    assert_eq!(ix["tags"][0]["for"], "CUSTID > 0");

    // dBase III .ndx: key length at 12, unique at 23, expression at 24.
    let mut ndx = vec![0u8; 512];
    ndx[12..14].copy_from_slice(&8u16.to_le_bytes());
    ndx[23] = 1;
    ndx[24..24 + 15].copy_from_slice(b"CUSTNO+DTOS(D)\0");
    std::fs::write(dir.join("orders.ndx"), ndx).unwrap();
    let ix = json(&["index", p(&dir.join("orders.ndx"))]);
    assert_eq!(ix["format"], "ndx");
    assert_eq!(ix["tags"][0]["key"], "CUSTNO+DTOS(D)");
    assert_eq!(ix["tags"][0]["unique"], true);
    assert_eq!(ix["tags"][0]["keyLength"], 8);

    // Clipper .ntx: key length at 14, expression at 22, unique at 278.
    let mut ntx = vec![0u8; 1024];
    ntx[14..16].copy_from_slice(&20u16.to_le_bytes());
    ntx[22..22 + 12].copy_from_slice(b"UPPER(NAME)\0");
    std::fs::write(dir.join("custname.ntx"), ntx).unwrap();
    let ix = json(&["index", p(&dir.join("custname.ntx"))]);
    assert_eq!(ix["format"], "ntx");
    assert_eq!(ix["tags"][0]["key"], "UPPER(NAME)");
    assert_eq!(ix["tags"][0]["unique"], false);
    assert_eq!(ix["tags"][0]["keyLength"], 20);
}

#[test]
fn dump_directory() {
    let dir = tmp("dump");
    vfp_fixture(&dir);
    let fields = [f("A", b'C', 4, 0, 0)];
    std::fs::write(
        dir.join("other.dbf"),
        table(0x03, 0x03, &fields, &[rec(&[b" ", b"abcd"])], None),
    )
    .unwrap();
    std::fs::write(dir.join("broken.dbf"), b"nope").unwrap();
    let d = json(&["dump", p(&dir)]);
    let tables = d["tables"].as_array().unwrap();
    assert_eq!(tables.len(), 3);
    let by = |n: &str| {
        tables
            .iter()
            .find(|t| t["table"] == n || t["file"].as_str().unwrap().ends_with(n))
            .unwrap()
    };
    assert_eq!(by("ITEMS")["rows"].as_array().unwrap().len(), 1);
    assert_eq!(by("other")["rows"][0]["A"], "abcd");
    assert!(by("broken.dbf")["error"].is_string());
    assert_eq!(by("ITEMS")["info"]["records"]["deleted"], 1);
}
