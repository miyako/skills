//! End-to-end tests: synthetic TopSpeed files written by a small writer in
//! this file (multi-table, multi-leaf B+tree, RLE pages, multi-block
//! definitions and MEMOs, BLOBs, DIM/GROUP fields, OWNER encryption, a
//! damaged tree) are read back through the CLI.
//!
//! The writer follows the layout documented in src/page.rs and
//! src/schema.rs. It is not evidence that the layout is right -- that comes
//! from the reference files listed in README.md -- but it pins the CLI's
//! behaviour and output formats.

use serde_json::Value as J;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

// ---------------------------------------------------------------- writer

struct Rec {
    bytes: Vec<u8>,
    hlen: usize,
}

fn be32(v: u32) -> [u8; 4] {
    v.to_be_bytes()
}

fn rle_encode(data: &[u8]) -> Vec<u8> {
    fn count(w: &mut Vec<u8>, n: usize) {
        if n < 0x80 {
            w.push(n as u8);
        } else {
            w.push(0x80 | (n & 0x7f) as u8);
            w.push((n >> 7) as u8);
        }
    }
    let mut w = Vec::new();
    let n = data.len();
    let mut i = 0;
    while i < n {
        let start = i;
        while i < n && !(i + 2 < n && data[i] == data[i + 1] && data[i] == data[i + 2]) {
            i += 1;
        }
        if i < n {
            i += 1;
        }
        count(&mut w, i - start);
        w.extend_from_slice(&data[start..i]);
        if i < n {
            let b = data[i - 1];
            let mut r = 0;
            while i < n && data[i] == b && r < 0x7fff {
                i += 1;
                r += 1;
            }
            count(&mut w, r);
        }
    }
    w
}

fn encode_records(recs: &[&Rec]) -> Vec<u8> {
    let mut w = Vec::new();
    let mut prev: Option<&Rec> = None;
    for r in recs {
        let mut copy = 0;
        if let Some(p) = prev {
            let max = p.bytes.len().min(r.bytes.len()).min(0x3f);
            while copy < max && p.bytes[copy] == r.bytes[copy] {
                copy += 1;
            }
        }
        let new_len = prev.is_none_or(|p| p.bytes.len() != r.bytes.len());
        let new_h = prev.is_none_or(|p| p.hlen != r.hlen);
        w.push((if new_len { 0x80 } else { 0 }) | (if new_h { 0x40 } else { 0 }) | copy as u8);
        if new_len {
            w.extend((r.bytes.len() as u16).to_le_bytes());
        }
        if new_h {
            w.extend((r.hlen as u16).to_le_bytes());
        }
        w.extend_from_slice(&r.bytes[copy..]);
        prev = Some(r);
    }
    w
}

fn page(n: u32, level: u8, recs: &[&Rec], children: &[u32], compress: bool) -> Vec<u8> {
    let mut body = Vec::new();
    for c in children {
        body.extend(c.to_le_bytes());
    }
    let raw = encode_records(recs);
    let packed = rle_encode(&raw);
    let stored = if compress && packed.len() < raw.len() {
        packed
    } else {
        raw.clone()
    };
    let mut p = Vec::new();
    p.extend((0x200 + n * 0x100).to_le_bytes());
    p.extend(((13 + body.len() + stored.len()) as u16).to_le_bytes());
    p.extend(((13 + body.len() + raw.len()) as u16).to_le_bytes());
    p.extend(
        ((13 + body.len() + recs.iter().map(|r| 5 + r.bytes.len()).sum::<usize>()) as u16)
            .to_le_bytes(),
    );
    p.extend((recs.len() as u16).to_le_bytes());
    p.push(level);
    p.extend(body);
    p.extend(stored);
    while p.len() % 0x100 != 0 {
        p.push(0xB0);
    }
    p
}

/// Builds a file from records: leaves of `per_leaf` records, one root
/// branch page when there is more than one leaf.
fn build(mut recs: Vec<Rec>, per_leaf: usize) -> Vec<u8> {
    recs.sort_by(|a, b| {
        a.bytes[..a.hlen]
            .cmp(&b.bytes[..b.hlen])
            .then(a.bytes.cmp(&b.bytes))
    });
    let chunks: Vec<Vec<&Rec>> = recs.chunks(per_leaf).map(|c| c.iter().collect()).collect();
    let mut pages: Vec<u8> = Vec::new();
    let mut leaf_numbers = Vec::new();
    for (i, c) in chunks.iter().enumerate() {
        let n = (pages.len() / 0x100) as u32;
        leaf_numbers.push(n);
        pages.extend(page(n, 0, c, &[], i % 2 == 0));
    }
    let root = if leaf_numbers.len() == 1 {
        leaf_numbers[0]
    } else {
        let n = (pages.len() / 0x100) as u32;
        let firsts: Vec<&Rec> = chunks.iter().map(|c| c[0]).collect();
        pages.extend(page(n, 1, &firsts, &leaf_numbers, false));
        n
    };
    let total = 0x200 + pages.len();
    let mut h = vec![0u8; 0x200];
    h[4..6].copy_from_slice(&0x200u16.to_le_bytes());
    h[6..10].copy_from_slice(&(total as u32).to_le_bytes());
    h[10..14].copy_from_slice(&(total as u32).to_le_bytes());
    h[14..18].copy_from_slice(b"tOpS");
    h[0x14..0x18].copy_from_slice(&be32(99));
    h[0x18..0x1C].copy_from_slice(&7u32.to_le_bytes());
    h[0x1C..0x20].copy_from_slice(&root.to_le_bytes());
    let end_page = (pages.len() / 0x100) as u32;
    for i in 0..60 {
        let (s, e) = if i == 0 {
            (0, end_page)
        } else {
            (end_page, end_page)
        };
        h[0x20 + i * 4..0x24 + i * 4].copy_from_slice(&s.to_le_bytes());
        h[0x110 + i * 4..0x114 + i * 4].copy_from_slice(&e.to_le_bytes());
    }
    h.extend(pages);
    h
}

// Definition writer.
fn zs(w: &mut Vec<u8>, s: &[u8]) {
    w.extend_from_slice(s);
    w.push(0);
}

#[allow(clippy::too_many_arguments)]
fn field(w: &mut Vec<u8>, t: u8, off: u16, name: &str, el: u16, len: u16, places: u8, text: bool) {
    w.push(t);
    w.extend(off.to_le_bytes());
    zs(w, name.as_bytes());
    w.extend(el.to_le_bytes());
    w.extend(len.to_le_bytes());
    w.extend(0u16.to_le_bytes());
    w.extend(0u16.to_le_bytes());
    if t == 0x0A || t == 0x0B {
        w.extend([places, 0]);
    } else if text {
        w.extend(len.to_le_bytes());
        zs(w, b"");
        w.push(1);
    }
}

fn def_header(w: &mut Vec<u8>, reclen: u16, nf: u16, nm: u16, nk: u16) {
    for v in [0x0102u16, reclen, nf, nm, nk] {
        w.extend(v.to_le_bytes());
    }
}

fn memo_def(w: &mut Vec<u8>, name: &str, len: u16, flags: u16) {
    zs(w, b"");
    w.push(1);
    zs(w, name.as_bytes());
    w.extend(len.to_le_bytes());
    w.extend(flags.to_le_bytes());
}

fn key_def(w: &mut Vec<u8>, name: &str, flags: u8, parts: &[(u16, u16)]) {
    zs(w, b"");
    w.push(1);
    zs(w, name.as_bytes());
    w.push(flags);
    w.extend((parts.len() as u16).to_le_bytes());
    for (f, fl) in parts {
        w.extend(f.to_le_bytes());
        w.extend(fl.to_le_bytes());
    }
}

fn rec(head: Vec<u8>, payload: &[u8]) -> Rec {
    let hlen = head.len();
    let mut bytes = head;
    bytes.extend_from_slice(payload);
    Rec { bytes, hlen }
}

fn data_rec(table: u32, recno: u32, payload: &[u8]) -> Rec {
    let mut h = be32(table).to_vec();
    h.push(0xF3);
    h.extend(be32(recno));
    rec(h, payload)
}

fn def_recs(table: u32, def: &[u8], block_size: usize) -> Vec<Rec> {
    def.chunks(block_size)
        .enumerate()
        .map(|(i, c)| {
            let mut h = be32(table).to_vec();
            h.push(0xFA);
            h.extend((i as u16).to_le_bytes());
            rec(h, c)
        })
        .collect()
}

fn memo_recs(table: u32, recno: u32, memo: u8, data: &[u8], block: usize) -> Vec<Rec> {
    data.chunks(block)
        .enumerate()
        .map(|(i, c)| {
            let mut h = be32(table).to_vec();
            h.push(0xFC);
            h.extend(be32(recno));
            h.push(memo);
            h.extend((i as u16).to_be_bytes());
            rec(h, c)
        })
        .collect()
}

fn key_rec(table: u32, index: u8, key: &[u8], recno: u32) -> Rec {
    let mut h = be32(table).to_vec();
    h.push(index);
    h.extend_from_slice(key);
    h.extend(be32(recno));
    let n = h.len();
    Rec { bytes: h, hlen: n }
}

fn name_rec(name: &str, table: u32) -> Rec {
    let mut h = vec![0xFE];
    h.extend(name.as_bytes());
    rec(h, &be32(table))
}

fn pad(s: &[u8], n: usize) -> Vec<u8> {
    let mut v = s.to_vec();
    v.resize(n, b' ');
    v
}

const CUS_LEN: u16 = 65;

/// CUSTOMER row: ID LONG@0, NAME STRING(20)@4, BAL DECIMAL(7,2)@24,
/// BORN DATE@28, AT TIME@32, TAGS SHORT,DIM(3)@36, ADDR GROUP@42
/// { CITY CSTRING(10)@42, ZIP PSTRING(4)@52 }, RATE REAL@56, FLAG BYTE@64.
#[allow(clippy::too_many_arguments)]
fn customer(
    id: i32,
    name: &[u8],
    bal: [u8; 4],
    born: u32,
    at: u32,
    tags: [i16; 3],
    city: &[u8],
    zip: &[u8],
    rate: f64,
    flag: u8,
) -> Vec<u8> {
    let mut p = Vec::new();
    p.extend(id.to_le_bytes());
    p.extend(pad(name, 20));
    p.extend(bal);
    p.extend(born.to_le_bytes());
    p.extend(at.to_le_bytes());
    for t in tags {
        p.extend(t.to_le_bytes());
    }
    let mut c = city.to_vec();
    c.resize(10, 0);
    p.extend(c);
    let mut z = vec![zip.len() as u8];
    z.extend_from_slice(zip);
    z.resize(4, b' ');
    p.extend(z);
    p.extend(rate.to_le_bytes());
    p.push(flag);
    assert_eq!(p.len(), CUS_LEN as usize);
    p
}

fn date(y: u32, m: u32, d: u32) -> u32 {
    y << 16 | m << 8 | d
}

pub const LONG_MEMO: &str = "First line, with a comma.\r\nSecond line \"quoted\". ";

fn records() -> Vec<Rec> {
    let mut v = Vec::new();
    // CUSTOMER (table 1)
    let mut d = Vec::new();
    def_header(&mut d, CUS_LEN, 11, 2, 2);
    field(&mut d, 0x06, 0, "CUS:ID", 1, 4, 0, false);
    field(&mut d, 0x12, 4, "CUS:NAME", 1, 20, 0, true);
    field(&mut d, 0x0A, 24, "CUS:BAL", 1, 4, 2, false);
    field(&mut d, 0x04, 28, "CUS:BORN", 1, 4, 0, false);
    field(&mut d, 0x05, 32, "CUS:AT", 1, 4, 0, false);
    field(&mut d, 0x02, 36, "CUS:TAGS", 3, 6, 0, false);
    field(&mut d, 0x16, 42, "CUS:ADDR", 1, 14, 0, false);
    field(&mut d, 0x13, 42, "CUS:CITY", 1, 10, 0, true);
    field(&mut d, 0x14, 52, "CUS:ZIP", 1, 4, 0, true);
    field(&mut d, 0x09, 56, "CUS:RATE", 1, 8, 0, false);
    field(&mut d, 0x01, 64, "CUS:FLAG", 1, 1, 0, false);
    memo_def(&mut d, "CUS:NOTES", 1000, 0);
    memo_def(&mut d, "CUS:PHOTO", 0, 0x04);
    key_def(&mut d, "CUS:KEYID", 0x12, &[(0, 0)]);
    key_def(&mut d, "CUS:KEYNAME", 0x07, &[(1, 1)]);
    v.extend(def_recs(1, &d, 60));
    v.push(name_rec("CUSTOMER", 1));
    let rows = [
        customer(
            1,
            "Andr\u{e9}, \"A\"".as_bytes(),
            [0x00, 0x01, 0x23, 0x45],
            date(1999, 12, 31),
            13 << 24 | 45 << 16 | 30 << 8 | 12,
            [1, -2, 3],
            b"Paris",
            b"75",
            0.1,
            255,
        ),
        customer(
            2,
            b"Bob",
            [0xF0, 0x00, 0x12, 0x50],
            0,
            0,
            [0, 0, 0],
            b"",
            b"",
            -2.5,
            0,
        ),
        customer(
            3,
            b"  Carol",
            [0x00, 0x00, 0x00, 0x00],
            date(2024, 2, 29),
            1,
            [7, 8, 9],
            b"Lyon",
            b"6900",
            1e300,
            1,
        ),
    ];
    for (i, r) in rows.iter().enumerate() {
        let mut r = r.clone();
        if i == 0 {
            // é in cp1252
            let pos = r[4..24].iter().position(|&b| b == 0xC3).unwrap() + 4;
            r.splice(pos..pos + 2, [0xE9]);
            r.insert(23, b' ');
            r.truncate(CUS_LEN as usize);
        }
        v.push(data_rec(1, i as u32 + 1, &r));
        v.push(key_rec(1, 0, &(i as u32 + 1).to_be_bytes(), i as u32 + 1));
        v.push(key_rec(1, 1, &r[4..24], i as u32 + 1));
    }
    v.extend(memo_recs(1, 1, 0, LONG_MEMO.as_bytes(), 20));
    let mut blob = 6u32.to_le_bytes().to_vec();
    blob.extend([0x89, b'P', 0, 0x0A, 0xFF, 0x20]);
    v.extend(memo_recs(1, 2, 1, &blob, 5));
    // ORDERS (table 2)
    let mut d = Vec::new();
    def_header(&mut d, 12, 3, 0, 1);
    field(&mut d, 0x06, 0, "ORD:NO", 1, 4, 0, false);
    field(&mut d, 0x06, 4, "ORD:CUSTID", 1, 4, 0, false);
    field(&mut d, 0x08, 8, "ORD:AMOUNT", 1, 4, 0, false);
    key_def(&mut d, "ORD:KEYCUST", 0x03, &[(1, 0)]);
    v.extend(def_recs(2, &d, 500));
    v.push(name_rec("ORDERS", 2));
    for (recno, no, cust, amt) in [(4u32, 100i32, 1i32, 9.5f32), (5, 101, 3, 0.25)] {
        let mut p = no.to_le_bytes().to_vec();
        p.extend(cust.to_le_bytes());
        p.extend(amt.to_le_bytes());
        v.push(data_rec(2, recno, &p));
        v.push(key_rec(2, 0, &cust.to_be_bytes(), recno));
    }
    // a 0xF6 metadata record
    let mut h = be32(1).to_vec();
    h.extend([0xF6, 0xF3]);
    v.push(rec(h, &[0, 0, 0, 3]));
    v
}

// Encryption, for the encrypted fixture (an independent implementation of
// the documented algorithm, in the encrypting direction).
fn key_words(pw: &[u8]) -> [u32; 16] {
    let mut p = pw.to_vec();
    p.push(0);
    let mut block = [0u8; 64];
    for t in 0..64usize {
        block[(t * 0x11) & 0x3f] = (t as u8).wrapping_add(p[(t + 1) % p.len()]);
    }
    let mut w = [0u32; 16];
    for i in 0..16 {
        w[i] = u32::from_le_bytes(block[i * 4..i * 4 + 4].try_into().unwrap());
    }
    for _ in 0..2 {
        for t in 0..16 {
            let a = w[t];
            let pb = (a & 0x0f) as usize;
            let b = w[pb];
            w[pb] = a.wrapping_add(a & b);
            w[t] = (a | b).wrapping_add(a);
        }
    }
    w
}

fn encrypt(file: &mut [u8], pw: &[u8]) {
    let k = key_words(pw);
    let enc64 = |b: &mut [u8]| {
        for t in 0..16 {
            let kt = k[t];
            let pb = (kt & 0x0f) as usize;
            let d2 = u32::from_le_bytes(b[t * 4..t * 4 + 4].try_into().unwrap());
            let d1 = u32::from_le_bytes(b[pb * 4..pb * 4 + 4].try_into().unwrap());
            let nk = !kt;
            b[t * 4..t * 4 + 4]
                .copy_from_slice(&kt.wrapping_add((kt & d2) | (nk & d1)).to_le_bytes());
            b[pb * 4..pb * 4 + 4]
                .copy_from_slice(&(((kt & d1) | (nk & d2)).wrapping_add(kt)).to_le_bytes());
        }
    };
    for c in file[0x200..].chunks_exact_mut(64) {
        enc64(c);
    }
    for c in file[..0x200].chunks_exact_mut(64) {
        enc64(c);
    }
}

// ---------------------------------------------------------------- harness

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_tps2json"))
}

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("tps2json-test-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn fixture(dir: &Path, per_leaf: usize) -> PathBuf {
    let p = dir.join("SHOP.TPS");
    std::fs::write(&p, build(records(), per_leaf)).unwrap();
    p
}

fn run(args: &[&str]) -> Output {
    Command::new(bin()).args(args).output().unwrap()
}

fn run_env(args: &[&str], env: &[(&str, &str)]) -> Output {
    let mut c = Command::new(bin());
    c.args(args).env_remove("TPS_PASSWORD");
    for (k, v) in env {
        c.env(k, v);
    }
    c.output().unwrap()
}

fn ok_json(o: Output) -> J {
    assert!(
        o.status.success(),
        "status {:?}\nstderr: {}",
        o.status,
        String::from_utf8_lossy(&o.stderr)
    );
    serde_json::from_slice(&o.stdout).unwrap()
}

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

// ---------------------------------------------------------------- tests

#[test]
fn info_lists_tables_and_counts() {
    let d = tmp("info");
    let f = fixture(&d, 6);
    let j = ok_json(run(&["info", s(&f)]));
    assert_eq!(j["format"], "TopSpeed");
    assert_eq!(j["encrypted"], false);
    assert_eq!(j["header"]["lastRecordNumber"], 99);
    assert_eq!(j["tree"]["depth"], 2);
    let t = j["tables"].as_array().unwrap();
    assert_eq!(t.len(), 2);
    assert_eq!(t[0]["name"], "CUSTOMER");
    assert_eq!(t[0]["rows"], 3);
    assert_eq!(t[0]["keys"][1]["entries"], 3);
    assert_eq!(t[1]["name"], "ORDERS");
    assert_eq!(t[1]["rows"], 2);
    let tables = ok_json(run(&["tables", s(&f)]));
    assert_eq!(tables[1]["fields"], 3);
}

#[test]
fn export_values() {
    let d = tmp("values");
    // Small leaves: CUSTOMER rows span several pages.
    for per_leaf in [3, 6, 1000] {
        let f = fixture(&d, per_leaf);
        let j = ok_json(run(&["export", s(&f), "-t", "customer", "--recno"]));
        let rows = j.as_array().unwrap();
        assert_eq!(rows.len(), 3, "per_leaf {per_leaf}");
        let r = &rows[0];
        assert_eq!(r["_recno"], 1);
        assert_eq!(r["ID"], 1);
        assert_eq!(r["NAME"], "Andr\u{e9}, \"A\"");
        assert_eq!(r["BAL"].to_string(), "123.45");
        assert_eq!(r["BORN"], "1999-12-31");
        assert_eq!(r["AT"], "13:45:30.12");
        assert_eq!(r["TAGS"], serde_json::json!([1, -2, 3]));
        assert_eq!(r["CITY"], "Paris");
        assert_eq!(r["ZIP"], "75");
        assert_eq!(r["RATE"].to_string(), "0.1");
        assert_eq!(r["FLAG"], 255);
        assert_eq!(r["NOTES"], LONG_MEMO.trim_end());
        assert_eq!(r["PHOTO"], J::Null);
        let r = &rows[1];
        assert_eq!(r["BAL"].to_string(), "-12.50");
        assert_eq!(r["BORN"], J::Null);
        assert_eq!(r["AT"], J::Null);
        assert_eq!(r["CITY"], "");
        assert_eq!(r["NOTES"], J::Null);
        assert_eq!(r["PHOTO"], serde_json::json!({"bytes": 6}));
        let r = &rows[2];
        assert_eq!(r["NAME"], "  Carol");
        assert_eq!(r["BAL"].to_string(), "0.00");
        assert_eq!(r["BORN"], "2024-02-29");
        assert_eq!(r["AT"], "00:00:00.01");
        assert_eq!(r["RATE"].as_f64(), Some(1e300));
    }
}

#[test]
fn multiple_tables_need_a_choice() {
    let d = tmp("choice");
    let f = fixture(&d, 6);
    let o = run(&["export", s(&f)]);
    assert_eq!(o.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&o.stderr).contains("CUSTOMER, ORDERS"));
    let j = ok_json(run(&["export", s(&f), "-t", "2"]));
    assert_eq!(j[1]["AMOUNT"].to_string(), "0.25");
    let o = run(&["export", s(&f), "-t", "NOPE"]);
    assert_eq!(o.status.code(), Some(2));
}

#[test]
fn ndjson_csv_sql() {
    let d = tmp("formats");
    let f = fixture(&d, 6);
    let o = run(&[
        "export",
        s(&f),
        "-t",
        "CUSTOMER",
        "-f",
        "ndjson",
        "--limit",
        "2",
    ]);
    let text = String::from_utf8(o.stdout).unwrap();
    assert_eq!(text.lines().count(), 2);
    let o = run(&["export", s(&f), "-t", "CUSTOMER", "-f", "csv", "--recno"]);
    let csv = String::from_utf8(o.stdout).unwrap();
    let mut lines = csv.lines();
    assert_eq!(
        lines.next().unwrap(),
        "_recno,ID,NAME,BAL,BORN,AT,TAGS,CITY,ZIP,RATE,FLAG,NOTES,PHOTO"
    );
    assert!(lines.next().unwrap().starts_with("1,1,\"Andr\u{e9}, \"\"A\"\"\",123.45,1999-12-31,13:45:30.12,\"[1,-2,3]\",Paris,75,0.1,255,\"First line"));
    let o = run(&[
        "export",
        s(&f),
        "-t",
        "CUSTOMER",
        "-f",
        "sql",
        "--blobs",
        "hex",
    ]);
    let sql = String::from_utf8(o.stdout).unwrap();
    assert!(sql.contains("INSERT INTO \"CUSTOMER\" (\"ID\", \"NAME\""));
    assert!(sql.contains("'Andr\u{e9}, \"A\"', 123.45, '1999-12-31'"));
    assert!(sql.contains("X'8950000aff20'"));
    let ddl = String::from_utf8(run(&["schema", s(&f), "--ddl", "sqlite"]).stdout).unwrap();
    assert!(ddl.contains("\"BAL\" DECIMAL(7,2)"));
    assert!(ddl.contains("\"PHOTO\" BLOB"));
    assert!(ddl.contains("CREATE UNIQUE INDEX \"CUSTOMER_KEYID\" ON \"CUSTOMER\" (\"ID\");"));
    assert!(ddl.contains(
        "CREATE INDEX \"CUSTOMER_KEYNAME\" ON \"CUSTOMER\" (\"NAME\" COLLATE NOCASE DESC);"
    ));
    assert!(ddl.contains("CREATE TABLE \"ORDERS\""));
}

#[test]
fn schema_json() {
    let d = tmp("schema");
    let f = fixture(&d, 6);
    let j = ok_json(run(&["schema", s(&f), "-t", "CUSTOMER"]));
    assert_eq!(j["recordLength"], 65);
    let fields = j["fields"].as_array().unwrap();
    assert_eq!(fields[2]["type"], "DECIMAL");
    assert_eq!(fields[2]["digits"], 7);
    assert_eq!(fields[2]["places"], 2);
    assert_eq!(fields[5]["dim"], 3);
    assert_eq!(fields[6]["type"], "GROUP");
    assert_eq!(fields[6]["column"], J::Null);
    assert_eq!(fields[7]["group"], "ADDR");
    assert_eq!(j["memos"][1]["type"], "BLOB");
    assert_eq!(j["keys"][0]["primary"], true);
    assert_eq!(j["keys"][0]["unique"], true);
    assert_eq!(j["keys"][1]["nocase"], true);
    assert_eq!(j["keys"][1]["fields"][0]["descending"], true);
    let all = ok_json(run(&["schema", s(&f)]));
    assert_eq!(all["tables"].as_array().unwrap().len(), 2);
}

#[test]
fn nested_and_clarion_dates() {
    let d = tmp("nested");
    let f = fixture(&d, 6);
    let j = ok_json(run(&[
        "export",
        s(&f),
        "-t",
        "CUSTOMER",
        "--nested",
        "--no-memos",
    ]));
    assert_eq!(
        j[0]["ADDR"],
        serde_json::json!({"CITY": "Paris", "ZIP": "75"})
    );
    assert!(j[0].get("NOTES").is_none());
    // ORD:NO as a Clarion standard date: 100 -> 1801-04-07
    let j = ok_json(run(&[
        "export",
        s(&f),
        "-t",
        "ORDERS",
        "--clarion-date",
        "no",
    ]));
    assert_eq!(j[0]["NO"], "1801-04-07");
    let ddl = String::from_utf8(
        run(&[
            "schema",
            s(&f),
            "-t",
            "ORDERS",
            "--ddl",
            "sqlite",
            "--clarion-time",
            "CUSTID",
        ])
        .stdout,
    )
    .unwrap();
    assert!(ddl.contains("\"CUSTID\" TIME"));
}

#[test]
fn blobs_to_directory_with_manifest() {
    let d = tmp("blobs");
    let f = fixture(&d, 6);
    let out = d.join("out");
    let j = ok_json(run(&[
        "export",
        s(&f),
        "-t",
        "CUSTOMER",
        "--blobs",
        s(&out),
    ]));
    let p = j[1]["PHOTO"].as_str().unwrap();
    assert_eq!(std::fs::read(p).unwrap(), [0x89, b'P', 0, 0x0A, 0xFF, 0x20]);
    let m: J = serde_json::from_slice(&std::fs::read(out.join("CUSTOMER/manifest.json")).unwrap())
        .unwrap();
    assert_eq!(m[0]["record"], 2);
    assert_eq!(m[0]["bytes"], 6);
    assert_eq!(m[0]["file"], "CUSTOMER/PHOTO/2.bin");
    assert_eq!(m[0]["sha256"].as_str().unwrap().len(), 64);
    let j = ok_json(run(&[
        "export",
        s(&f),
        "-t",
        "CUSTOMER",
        "--blobs",
        "base64",
    ]));
    assert_eq!(j[1]["PHOTO"], "iVAACv8g");
}

#[test]
fn encrypted_files() {
    let d = tmp("enc");
    let mut bytes = build(records(), 6);
    let plain = d.join("PLAIN.TPS");
    std::fs::write(&plain, &bytes).unwrap();
    encrypt(&mut bytes, b"s\xe9cret");
    let f = d.join("SECRET.TPS");
    std::fs::write(&f, &bytes).unwrap();
    let o = run_env(&["info", s(&f)], &[]);
    assert_eq!(o.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&o.stderr).contains("OWNER password"));
    let pw = d.join("pw.txt");
    std::fs::write(&pw, "s\u{e9}cret\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&pw, std::fs::Permissions::from_mode(0o600)).unwrap();
    }
    let a = ok_json(run_env(
        &["export", s(&f), "-t", "CUSTOMER", "--password-file", s(&pw)],
        &[],
    ));
    let b = ok_json(run_env(&["export", s(&plain), "-t", "CUSTOMER"], &[]));
    assert_eq!(a, b);
    let i = ok_json(run_env(
        &["info", s(&f)],
        &[("TPS_PASSWORD", "s\u{e9}cret")],
    ));
    assert_eq!(i["encrypted"], true);
    let o = run_env(&["info", s(&f)], &[("TPS_PASSWORD", "wrong")]);
    assert_eq!(o.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&o.stderr).contains("wrong password"));
}

#[test]
fn damaged_tree_and_recovery() {
    let d = tmp("recovery");
    let mut bytes = build(records(), 6);
    // Point the root at a page that does not exist.
    bytes[0x1C..0x20].copy_from_slice(&500u32.to_le_bytes());
    let f = d.join("BROKEN.TPS");
    std::fs::write(&f, &bytes).unwrap();
    let o = run(&["info", s(&f)]);
    assert_eq!(o.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&o.stderr).contains("--recovery"));
    let j = ok_json(run(&["--recovery", "export", s(&f), "-t", "CUSTOMER"]));
    assert_eq!(j.as_array().unwrap().len(), 3);
    assert_eq!(j[0]["NOTES"], LONG_MEMO.trim_end());
    let i = ok_json(run(&["info", "--recovery", s(&f)]));
    assert_eq!(i["recovery"], true);
    assert!(i["warnings"].to_string().contains("recovery"));
}

#[test]
fn verify_reports() {
    let d = tmp("verify");
    let f = fixture(&d, 6);
    let o = run(&["verify", s(&f)]);
    let j: J = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(o.status.code(), Some(0), "{j:#}");
    assert_eq!(j["ok"], true);
    assert_eq!(j["tables"][0]["keys"][0]["entries"], 3);
    // A key entry pointing to a missing row is an error (exit 3).
    let mut recs = records();
    recs.push(key_rec(1, 0, &9u32.to_be_bytes(), 9));
    let g = d.join("DANGLING.TPS");
    std::fs::write(&g, build(recs, 6)).unwrap();
    let o = run(&["verify", s(&g)]);
    assert_eq!(o.status.code(), Some(3));
    let j: J = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(j["tables"][0]["keys"][0]["dangling"], 1);
}

#[test]
fn inspect_page_and_record() {
    let d = tmp("inspect");
    let f = fixture(&d, 6);
    let j = ok_json(run(&["inspect", s(&f), "--page", "0"]));
    assert_eq!(j["level"], 0);
    assert_eq!(j["inTree"], true);
    assert!(j["records"].as_array().unwrap().len() <= 6);
    let j = ok_json(run(&["inspect", s(&f), "--offset", "0x200"]));
    assert_eq!(j["page"], 0);
    let o = run(&["inspect", s(&f), "--offset", "0x210"]);
    assert_eq!(o.status.code(), Some(2));
    let j = ok_json(run(&["inspect", s(&f), "-t", "CUSTOMER", "--record", "2"]));
    assert_eq!(j["values"]["NAME"], "Bob");
    assert_eq!(j["values"]["ADDR"]["CITY"], "");
    assert_eq!(j["values"]["PHOTO"], "iVAACv8g");
    assert_eq!(j["payloadLength"], 65);
}

#[test]
fn dump_directory() {
    let d = tmp("dump");
    fixture(&d, 6);
    std::fs::write(d.join("junk.tps"), b"not a topspeed file").unwrap();
    std::fs::write(d.join("other.txt"), b"ignored").unwrap();
    let j = ok_json(run(&["dump", s(&d)]));
    let t = j["tables"].as_array().unwrap();
    assert_eq!(t.len(), 3);
    assert_eq!(t[0]["table"], "CUSTOMER");
    assert_eq!(t[0]["rows"].as_array().unwrap().len(), 3);
    assert_eq!(t[0]["schema"]["fields"].as_array().unwrap().len(), 11);
    assert_eq!(t[1]["table"], "ORDERS");
    assert!(t[2]["error"].as_str().unwrap().contains("not a TopSpeed"));
    let j = ok_json(run(&["dump", s(&d), "--no-rows"]));
    assert_eq!(j["tables"][0]["rows"], J::Null);
}

#[test]
fn encodings() {
    let d = tmp("encoding");
    let f = fixture(&d, 6);
    let j = ok_json(run(&[
        "export",
        s(&f),
        "-t",
        "CUSTOMER",
        "-e",
        "cp850",
        "--limit",
        "1",
    ]));
    // 0xE9 is "Ú" in cp850
    assert_eq!(j[0]["NAME"], "Andr\u{da}, \"A\"");
    let o = run(&["info", s(&f), "-e", "klingon"]);
    assert_eq!(o.status.code(), Some(2));
}

#[test]
fn rejects_other_files() {
    let d = tmp("reject");
    let p = d.join("x.tps");
    std::fs::write(&p, vec![0u8; 0x400]).unwrap();
    let o = run(&["info", s(&p)]);
    assert_eq!(o.status.code(), Some(1));
    std::fs::write(&p, b"short").unwrap();
    assert_eq!(run(&["info", s(&p)]).status.code(), Some(1));
    assert_eq!(
        run(&["info", s(&d.join("missing.tps"))]).status.code(),
        Some(1)
    );
}

#[test]
fn source_file_is_never_modified() {
    let d = tmp("readonly");
    let f = fixture(&d, 3);
    let before = std::fs::read(&f).unwrap();
    let mtime = std::fs::metadata(&f).unwrap().modified().unwrap();
    for args in [
        vec!["info", s(&f)],
        vec!["verify", s(&f)],
        vec!["--recovery", "export", s(&f), "-t", "CUSTOMER"],
        vec!["export", s(&f), "-t", "CUSTOMER", "--blobs", s(&d)],
    ] {
        run(&args);
    }
    assert_eq!(std::fs::read(&f).unwrap(), before);
    assert_eq!(std::fs::metadata(&f).unwrap().modified().unwrap(), mtime);
}

/// Malformed input must produce an error, never a panic (exit 101) or a hang.
#[test]
fn mutated_files_never_panic() {
    let d = tmp("mutate");
    let base = build(records(), 3);
    let mut seed: u64 = 0x9E3779B97F4A7C15;
    let mut rnd = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let p = d.join("M.TPS");
    for i in 0..120 {
        let mut b = base.clone();
        let flips = 1 + (rnd() % 8) as usize;
        for _ in 0..flips {
            let at = (rnd() as usize) % b.len();
            b[at] = rnd() as u8;
        }
        if i % 10 == 0 {
            let cut = (rnd() as usize) % b.len();
            b.truncate(cut.max(0x200));
        }
        std::fs::write(&p, &b).unwrap();
        for args in [
            vec!["verify", s(&p)],
            vec!["export", s(&p), "-t", "CUSTOMER", "--blobs", "hex"],
            vec!["--recovery", "dump", s(&p)],
            vec!["inspect", s(&p), "--page", "1"],
        ] {
            let o = run(&args);
            assert_ne!(
                o.status.code(),
                Some(101),
                "panic on mutation {i} with {args:?}: {}",
                String::from_utf8_lossy(&o.stderr)
            );
            assert!(o.status.code().is_some(), "killed by a signal: {args:?}");
        }
    }
}
