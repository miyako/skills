//! Builds synthetic PC/IXF files for the tests, following the record
//! layouts ixf2json reads (see src/ixf.rs and src/application.rs). Also
//! compiled into the crate's own unit tests (mutation run).

#![allow(dead_code)]

pub fn record(rtype: u8, body: &[u8]) -> Vec<u8> {
    let mut v = format!("{:06}", body.len() + 1).into_bytes();
    v.push(rtype);
    v.extend_from_slice(body);
    v
}

/// A fixed-width character field, blank padded (or cut).
pub fn pad(s: &[u8], w: usize) -> Vec<u8> {
    let mut v = s.to_vec();
    v.resize(w, b' ');
    v.truncate(w);
    v
}

pub fn num(n: u64, w: usize) -> Vec<u8> {
    format!("{n:0w$}").into_bytes()
}

pub fn header(sbcp: u32, dbcp: u32, heading: usize) -> Vec<u8> {
    let mut b = Vec::new();
    b.extend(b"IXF");
    b.extend(b"0002");
    b.extend(pad(b"DB2    11.05", 12));
    b.extend(b"20261204");
    b.extend(b"103000");
    b.extend(num(heading as u64, 5));
    b.extend(num(sbcp as u64, 5));
    b.extend(num(dbcp as u64, 5));
    b.extend(b"  ");
    record(b'H', &b)
}

pub fn table(name: &[u8], schema: &[u8], ncols: usize, pk_name: &[u8]) -> Vec<u8> {
    let mut b = Vec::new();
    b.extend(num(name.len() as u64, 3));
    b.extend(pad(name, 256));
    b.extend(num(schema.len() as u64, 3));
    b.extend(pad(schema, 256));
    b.extend(pad(b"", 12));
    b.push(b'C');
    b.push(b'M');
    b.extend(pad(b"PC", 5));
    b.push(b'I');
    b.extend(num(ncols as u64, 5));
    b.extend(b"  ");
    b.extend(pad(b"test table", 30));
    b.extend(pad(pk_name, 257));
    b.extend(pad(b"", 257 * 3));
    record(b'T', &b)
}

#[derive(Clone)]
pub struct Col {
    pub name: Vec<u8>,
    pub code: u16,
    /// IXFCLENG as written (5 characters, blank for LOBs).
    pub leng: String,
    pub nullable: bool,
    pub drid: u32,
    pub sbcp: u32,
    pub dbcp: u32,
    pub key: u32,
    pub lob_len: Option<u64>,
    /// Bytes reserved in the D record (computed by `Layout`).
    pub width: usize,
    pub posn: usize,
}

pub fn col(name: &str, code: u16, leng: &str) -> Col {
    let width = match code {
        500 => 2,
        496 => 4,
        492 => 8,
        480 | 996 | 452 | 912 => leng.trim().parse().unwrap(),
        468 => leng.trim().parse::<usize>().unwrap() * 2,
        484 => leng[..3].parse::<usize>().unwrap() / 2 + 1,
        384 => 10,
        388 => 8,
        392 => leng.trim().parse().unwrap_or(26),
        448 | 456 | 908 => 2 + leng.trim().parse::<usize>().unwrap(),
        464 | 472 => 2 + 2 * leng.trim().parse::<usize>().unwrap(),
        404 | 408 | 412 => 4 + 64,
        960 | 964 | 968 | 988 => 2 + 254,
        _ => leng.trim().parse().unwrap_or(4),
    };
    let text = matches!(code, 452 | 448 | 456 | 408 | 964);
    let graphic = matches!(code, 468 | 464 | 472 | 412 | 968);
    Col {
        name: name.as_bytes().to_vec(),
        code,
        leng: leng.to_string(),
        nullable: false,
        drid: 1,
        sbcp: if text { 1208 } else { 0 },
        dbcp: if text || graphic { 1200 } else { 0 },
        key: 0,
        lob_len: None,
        width,
        posn: 0,
    }
}

impl Col {
    pub fn null(mut self) -> Col {
        self.nullable = true;
        self
    }
    pub fn drid(mut self, d: u32) -> Col {
        self.drid = d;
        self
    }
    pub fn cp(mut self, s: u32, d: u32) -> Col {
        self.sbcp = s;
        self.dbcp = d;
        self
    }
    pub fn key(mut self, k: u32) -> Col {
        self.key = k;
        self
    }
    pub fn raw_name(mut self, n: &[u8]) -> Col {
        self.name = n.to_vec();
        self
    }
}

pub fn column(c: &Col) -> Vec<u8> {
    let mut b = Vec::new();
    b.extend(num(c.name.len() as u64, 3));
    b.extend(pad(&c.name, 256));
    b.push(if c.nullable { b'Y' } else { b'N' });
    b.push(b'N');
    b.push(b'Y');
    if c.key > 0 {
        b.extend(num(c.key as u64, 2));
    } else {
        b.extend(b"  ");
    }
    b.push(b'R');
    b.extend(num(c.code as u64, 3));
    b.extend(num(c.sbcp as u64, 5));
    b.extend(num(c.dbcp as u64, 5));
    b.extend(pad(c.leng.as_bytes(), 5));
    b.extend(num(c.drid as u64, 3));
    b.extend(num(c.posn as u64, 6));
    b.extend(pad(b"", 30));
    match c.lob_len {
        Some(l) => b.extend(num(l, 20)),
        None => b.extend(pad(b"", 20)),
    }
    b.extend(b"000");
    b.extend(pad(b"", 256));
    b.extend(b"000");
    b.extend(pad(b"", 254));
    b.push(b'D');
    b.extend(b"00");
    record(b'C', &b)
}

pub fn data(rid: u32, cols: &[u8]) -> Vec<u8> {
    let mut b = num(rid as u64, 3);
    b.extend(b"    ");
    b.extend_from_slice(cols);
    record(b'D', &b)
}

pub fn app(id: &[u8], data: &[u8]) -> Vec<u8> {
    let mut b = pad(id, 12);
    b.extend_from_slice(data);
    record(b'A', &b)
}

/// A Db2 index application record.
pub fn index_record(name: &str, table: &str, uniq: u8, cols: &str) -> Vec<u8> {
    let mut b = vec![b'I'];
    b.extend(b"20261204");
    b.extend(b"103000");
    for (s, _) in [(name, 0), ("APP", 0), (table, 0), ("APP", 0)] {
        b.extend(num(s.len() as u64, 2));
        b.extend(pad(s.as_bytes(), 256));
    }
    b.push(uniq);
    b.extend(num(cols.matches(['+', '-']).count() as u64, 2));
    b.push(b'Y');
    b.push(b'R');
    b.extend(b"10");
    b.extend(b"00");
    b.push(b' ');
    b.extend(num(cols.len() as u64, 6));
    b.extend(cols.as_bytes());
    app(b"DB2    02.00", &b)
}

/// Columns with their positions, and rows encoded into D records.
pub struct Layout {
    pub cols: Vec<Col>,
    pub max_drid: u32,
    pub sizes: Vec<usize>,
}

impl Layout {
    pub fn new(mut cols: Vec<Col>) -> Layout {
        let max = cols.iter().map(|c| c.drid).max().unwrap_or(1);
        let mut sizes = vec![0usize; max as usize];
        for c in cols.iter_mut() {
            let k = c.drid as usize - 1;
            c.posn = sizes[k] + 1;
            sizes[k] += c.width + if c.nullable { 2 } else { 0 };
        }
        Layout {
            cols,
            max_drid: max,
            sizes,
        }
    }

    pub fn heading(&self, name: &[u8], sbcp: u32, dbcp: u32) -> Vec<u8> {
        let mut v = header(sbcp, dbcp, 2 + self.cols.len());
        v.extend(table(name, b"APP", self.cols.len(), b"PK_TEST"));
        for c in &self.cols {
            v.extend(column(c));
        }
        v
    }

    /// D records for one row; `None` = NULL. Values are the encoded bytes
    /// of each column (length prefixes included).
    pub fn row(&self, values: &[Option<Vec<u8>>]) -> Vec<u8> {
        assert_eq!(values.len(), self.cols.len());
        let mut recs: Vec<Vec<u8>> = self.sizes.iter().map(|&n| vec![0u8; n]).collect();
        for (c, v) in self.cols.iter().zip(values) {
            let r = &mut recs[c.drid as usize - 1];
            let mut p = c.posn - 1;
            if c.nullable {
                let ind: [u8; 2] = if v.is_some() { [0, 0] } else { [0xFF, 0xFF] };
                r[p..p + 2].copy_from_slice(&ind);
                p += 2;
            } else {
                assert!(v.is_some(), "NULL in a NOT NULL column");
            }
            if let Some(v) = v {
                assert!(v.len() <= c.width, "value too wide for {:?}", c.name);
                r[p..p + v.len()].copy_from_slice(v);
            }
        }
        recs.iter()
            .enumerate()
            .flat_map(|(i, r)| data(i as u32 + 1, r))
            .collect()
    }
}

// ---- value encoders ----

pub fn i16le(v: i16) -> Option<Vec<u8>> {
    Some(v.to_le_bytes().to_vec())
}
pub fn i32le(v: i32) -> Option<Vec<u8>> {
    Some(v.to_le_bytes().to_vec())
}
pub fn i64le(v: i64) -> Option<Vec<u8>> {
    Some(v.to_le_bytes().to_vec())
}
pub fn f64le(v: f64) -> Option<Vec<u8>> {
    Some(v.to_le_bytes().to_vec())
}
pub fn f64be(v: f64) -> Option<Vec<u8>> {
    Some(v.to_be_bytes().to_vec())
}
pub fn f32le(v: f32) -> Option<Vec<u8>> {
    Some(v.to_le_bytes().to_vec())
}
pub fn fixed(s: &[u8], w: usize) -> Option<Vec<u8>> {
    Some(pad(s, w))
}
pub fn var(s: &[u8]) -> Option<Vec<u8>> {
    let mut v = (s.len() as u16).to_le_bytes().to_vec();
    v.extend_from_slice(s);
    Some(v)
}
/// VARGRAPHIC: the length counts double-byte characters.
pub fn vargraphic(utf16be: &[u8]) -> Option<Vec<u8>> {
    let mut v = ((utf16be.len() / 2) as u16).to_le_bytes().to_vec();
    v.extend_from_slice(utf16be);
    Some(v)
}
pub fn lob(s: &[u8]) -> Option<Vec<u8>> {
    let mut v = (s.len() as u32).to_le_bytes().to_vec();
    v.extend_from_slice(s);
    Some(v)
}
pub fn utf16be(s: &str) -> Vec<u8> {
    s.encode_utf16().flat_map(|u| u.to_be_bytes()).collect()
}

/// Packed decimal of the digit string `digits` (no point), `negative`,
/// for `precision` digits.
pub fn packed(digits: &str, negative: bool, precision: usize) -> Option<Vec<u8>> {
    let n = precision / 2 + 1;
    let mut d: Vec<u8> = digits.bytes().map(|c| c - b'0').collect();
    while d.len() < 2 * n - 1 {
        d.insert(0, 0);
    }
    d.push(if negative { 0xD } else { 0xC });
    Some(d.chunks(2).map(|p| (p[0] << 4) | p[1]).collect())
}
