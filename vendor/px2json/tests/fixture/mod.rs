//! Builds synthetic Paradox `.DB` and `.MB` files for the tests, following
//! the layout px2json reads (see src/header.rs, src/table.rs, src/blob.rs).
//! Also compiled into the crate's own unit tests (encryption round trips).

#![allow(dead_code)]

pub const ALPHA: u8 = 0x01;
pub const DATE: u8 = 0x02;
pub const SHORT: u8 = 0x03;
pub const LONG: u8 = 0x04;
pub const MONEY: u8 = 0x05;
pub const NUMBER: u8 = 0x06;
pub const LOGICAL: u8 = 0x09;
pub const MEMO: u8 = 0x0C;
pub const BINARY: u8 = 0x0D;
pub const FMEMO: u8 = 0x0E;
pub const GRAPHIC: u8 = 0x10;
pub const TIME: u8 = 0x14;
pub const TIMESTAMP: u8 = 0x15;
pub const AUTOINC: u8 = 0x16;
pub const BCD: u8 = 0x17;
pub const BYTES: u8 = 0x18;

pub fn width(code: u8, size: u8) -> usize {
    match code {
        BCD => 17,
        _ => size as usize,
    }
}

// ---- value encoders (big-endian, sign bit inverted) ----

pub fn alpha(s: &[u8], w: usize) -> Vec<u8> {
    let mut v = s.to_vec();
    v.resize(w, 0);
    v
}

pub fn short(v: i16) -> Vec<u8> {
    ((v as u16) ^ 0x8000).to_be_bytes().to_vec()
}

pub fn long(v: i32) -> Vec<u8> {
    ((v as u32) ^ 0x8000_0000).to_be_bytes().to_vec()
}

pub fn double(v: f64) -> Vec<u8> {
    let mut b = v.to_be_bytes();
    if v.is_sign_negative() {
        for x in &mut b {
            *x = !*x;
        }
    } else {
        b[0] |= 0x80;
    }
    b.to_vec()
}

/// Days since 0001-01-01 = day 1.
pub fn rata_die(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468 + 719_163
}

pub fn date(y: i64, m: i64, d: i64) -> Vec<u8> {
    long(rata_die(y, m, d) as i32)
}

pub fn time(h: i64, m: i64, s: i64, ms: i64) -> Vec<u8> {
    long((h * 3_600_000 + m * 60_000 + s * 1000 + ms) as i32)
}

pub fn timestamp(y: i64, mo: i64, d: i64, h: i64, mi: i64, s: i64) -> Vec<u8> {
    let ms = rata_die(y, mo, d) * 86_400_000 + h * 3_600_000 + mi * 60_000 + s * 1000;
    double(ms as f64)
}

pub fn logical(b: Option<bool>) -> Vec<u8> {
    vec![match b {
        None => 0,
        Some(false) => 0x80,
        Some(true) => 0x81,
    }]
}

/// `digits` like "-1234.50"; `scale` digits after the point.
pub fn bcd(digits: &str, scale: u8) -> Vec<u8> {
    let neg = digits.starts_with('-');
    let d = digits.trim_start_matches('-');
    let (int, frac) = d.split_once('.').unwrap_or((d, ""));
    let mut frac = frac.to_string();
    frac.truncate(scale as usize);
    while frac.len() < scale as usize {
        frac.push('0');
    }
    let all = format!("{:0>width$}{frac}", int, width = 32 - scale as usize);
    let mut b = vec![0u8; 17];
    b[0] = scale | 0x40 | if neg { 0 } else { 0x80 };
    for (i, c) in all.bytes().enumerate() {
        let mut n = c - b'0';
        if neg {
            n ^= 0x0F;
        }
        let k = i + 2;
        if k % 2 == 0 {
            b[k / 2] |= n << 4;
        } else {
            b[k / 2] |= n;
        }
    }
    b
}

pub fn blank_bcd(scale: u8) -> Vec<u8> {
    let mut b = vec![0u8; 17];
    b[0] = scale;
    b
}

/// A BLOB field: `inline` bytes stored in the record (the leader), then
/// the trailer pointing at `mb_ptr` (offset | slot index).
pub fn blob_field(size: u8, inline: &[u8], mb_ptr: u32, len: u32, modnr: u16) -> Vec<u8> {
    let leader = size as usize - 10;
    let mut v = inline[..inline.len().min(leader)].to_vec();
    v.resize(leader, 0);
    v.extend_from_slice(&mb_ptr.to_le_bytes());
    v.extend_from_slice(&len.to_le_bytes());
    v.extend_from_slice(&modnr.to_le_bytes());
    v
}

// ---- .DB file ----

pub struct Block {
    pub next: u16,
    pub prev: u16,
    pub records: Vec<Vec<u8>>,
    /// Override of addDataSize (e.g. negative for an empty block).
    pub add: Option<i16>,
    /// Bytes written after the live records (stale "deleted" records).
    pub slack: Vec<Vec<u8>>,
}

pub struct Db {
    /// File version byte (0x39): 3 = 3.0, 9 = 4.x, 11 = 5.x, 12 = 7.
    pub version: u8,
    /// 0 keyed, 2 unkeyed.
    pub file_type: u8,
    pub block_code: u8,
    pub fields: Vec<(u8, u8, Vec<u8>)>,
    pub key_fields: u16,
    pub code_page: u16,
    pub table_name: Vec<u8>,
    /// Physical blocks in file order (block number = index + 1).
    pub blocks: Vec<Block>,
    pub first_block: u16,
    pub num_records: u32,
    pub auto_inc: u32,
    /// Encryption key; 0 = not encrypted.
    pub key: u32,
}

impl Db {
    pub fn record_size(&self) -> usize {
        self.fields.iter().map(|(c, s, _)| width(*c, *s)).sum()
    }

    pub fn block_size(&self) -> usize {
        self.block_code as usize * 1024
    }

    /// A table with the records packed into as many blocks as needed,
    /// linked in file order.
    pub fn new(fields: Vec<(u8, u8, &[u8])>, records: Vec<Vec<u8>>) -> Db {
        let mut db = Db {
            version: 12,
            file_type: 2,
            block_code: 2,
            fields: fields
                .into_iter()
                .map(|(c, s, n)| (c, s, n.to_vec()))
                .collect(),
            key_fields: 0,
            code_page: 1252,
            table_name: b"TEST.DB".to_vec(),
            blocks: Vec::new(),
            first_block: 0,
            num_records: records.len() as u32,
            auto_inc: 0,
            key: 0,
        };
        for r in &records {
            assert_eq!(r.len(), db.record_size(), "record width");
        }
        let per = (db.block_size() - 6) / db.record_size();
        let chunks: Vec<Vec<Vec<u8>>> = records.chunks(per).map(|c| c.to_vec()).collect();
        let n = chunks.len();
        for (i, c) in chunks.into_iter().enumerate() {
            db.blocks.push(Block {
                next: if i + 1 < n { i as u16 + 2 } else { 0 },
                prev: i as u16,
                records: c,
                add: None,
                slack: Vec::new(),
            });
        }
        db.first_block = if n > 0 { 1 } else { 0 };
        db
    }

    pub fn build(&self) -> Vec<u8> {
        let rs = self.record_size();
        let bs = self.block_size();
        let mut h = vec![0u8; 0x800];
        let put16 =
            |h: &mut Vec<u8>, o: usize, v: u16| h[o..o + 2].copy_from_slice(&v.to_le_bytes());
        let put32 =
            |h: &mut Vec<u8>, o: usize, v: u32| h[o..o + 4].copy_from_slice(&v.to_le_bytes());
        put16(&mut h, 0x00, rs as u16);
        put16(&mut h, 0x02, 0x800);
        h[0x04] = self.file_type;
        h[0x05] = self.block_code;
        put32(&mut h, 0x06, self.num_records);
        let nb = self.blocks.len() as u16;
        put16(&mut h, 0x0A, nb);
        put16(&mut h, 0x0C, nb);
        put16(&mut h, 0x0E, self.first_block);
        put16(&mut h, 0x10, nb);
        put16(&mut h, 0x21, self.fields.len() as u16);
        put16(&mut h, 0x23, self.key_fields);
        let v4 = self.version >= 5;
        put32(
            &mut h,
            0x25,
            if self.key != 0 {
                self.key
            } else if v4 {
                0xFF00_FF00
            } else {
                0
            },
        );
        h[0x29] = 0x54;
        h[0x39] = self.version;
        put32(&mut h, 0x49, self.auto_inc);
        let mut pos = 0x58;
        if v4 {
            put16(&mut h, 0x58, 0x0100 | self.version as u16);
            put16(&mut h, 0x5A, 0x0100 | self.version as u16);
            put32(&mut h, 0x5C, self.key);
            put16(&mut h, 0x64, self.fields.len() as u16 + 1);
            put16(&mut h, 0x6A, self.code_page);
            pos = 0x78;
        }
        for (c, s, _) in &self.fields {
            h[pos] = *c;
            h[pos + 1] = *s;
            pos += 2;
        }
        pos += 4 + 4 * self.fields.len();
        let name_len = if self.version >= 12 { 261 } else { 79 };
        h[pos..pos + self.table_name.len()].copy_from_slice(&self.table_name);
        pos += name_len;
        for (_, _, n) in &self.fields {
            h[pos..pos + n.len()].copy_from_slice(n);
            pos += n.len() + 1;
        }
        for i in 0..self.fields.len() {
            put16(&mut h, pos, i as u16 + 1);
            pos += 2;
        }
        h[pos..pos + 5].copy_from_slice(b"ascii");

        let mut out = h;
        for (i, b) in self.blocks.iter().enumerate() {
            let mut blk = vec![0u8; bs];
            blk[0..2].copy_from_slice(&b.next.to_le_bytes());
            blk[2..4].copy_from_slice(&b.prev.to_le_bytes());
            let add = b.add.unwrap_or((b.records.len() as i16 - 1) * rs as i16);
            blk[4..6].copy_from_slice(&add.to_le_bytes());
            let mut p = 6;
            for r in b.records.iter().chain(b.slack.iter()) {
                blk[p..p + rs].copy_from_slice(r);
                p += rs;
            }
            if self.key != 0 {
                encrypt_block(&mut blk, self.key, i as u16 + 1);
            }
            out.extend_from_slice(&blk);
        }
        out
    }
}

// ---- .MB file ----

pub struct Mb {
    pub data: Vec<u8>,
}

impl Mb {
    pub fn new() -> Mb {
        let mut data = vec![0u8; 4096];
        data[0] = 0; // header block
        data[1..3].copy_from_slice(&1u16.to_le_bytes());
        Mb { data }
    }

    /// A type 2 block holding one value; returns the record pointer.
    pub fn add_single(&mut self, value: &[u8], modnr: u16) -> u32 {
        let off = self.data.len();
        let blocks = (9 + value.len()).div_ceil(4096);
        let mut b = vec![0u8; blocks * 4096];
        b[0] = 2;
        b[1..3].copy_from_slice(&(blocks as u16).to_le_bytes());
        b[3..7].copy_from_slice(&(value.len() as u32).to_le_bytes());
        b[7..9].copy_from_slice(&modnr.to_le_bytes());
        b[9..9 + value.len()].copy_from_slice(value);
        self.data.extend_from_slice(&b);
        off as u32 | 0xFF
    }

    /// A type 3 block holding several small values; returns their record
    /// pointers.
    pub fn add_packed(&mut self, values: &[&[u8]]) -> Vec<u32> {
        let off = self.data.len();
        let mut b = vec![0u8; 4096];
        b[0] = 3;
        b[1..3].copy_from_slice(&1u16.to_le_bytes());
        let mut next16 = (12 + 64 * 5usize).div_ceil(16);
        let mut ptrs = Vec::new();
        for (i, v) in values.iter().enumerate() {
            let len16 = v.len().div_ceil(16).max(1);
            let slot = 12 + i * 5;
            b[slot] = next16 as u8;
            b[slot + 1] = len16 as u8;
            b[slot + 2..slot + 4].copy_from_slice(&1u16.to_le_bytes());
            b[slot + 4] = (v.len() - (len16 - 1) * 16) as u8;
            b[next16 * 16..next16 * 16 + v.len()].copy_from_slice(v);
            next16 += len16;
            ptrs.push(off as u32 | i as u32);
        }
        self.data.extend_from_slice(&b);
        ptrs
    }

    pub fn build(&self, key: u32) -> Vec<u8> {
        let mut d = self.data.clone();
        if key != 0 {
            let (a, b) = (key as u8, (key >> 8) as u8);
            for c in d.chunks_exact_mut(256) {
                encrypt_chunk(c, a, b, a.wrapping_add(1), b.wrapping_add(1));
            }
        }
        d
    }
}

fn encrypt_block(blk: &mut [u8], key: u32, n: u16) {
    let (a, b) = (key as u8, (key >> 8) as u8);
    for (k, c) in blk.chunks_exact_mut(256).enumerate() {
        encrypt_chunk(c, a, b, k as u8, n as u8);
    }
}

/// Paradox's chunk scrambling (the inverse of what px2json undoes). The
/// tables are loaded from the crate source so that they are not repeated.
fn encrypt_chunk(chunk: &mut [u8], a: u8, b: u8, c: u8, d: u8) {
    let t = tables();
    let mut tmp = [0u8; 256];
    for x in 0..256 {
        let y = t[2][x].wrapping_sub(d) as usize;
        tmp[y] = chunk[x]
            ^ t[0][(x as u8).wrapping_add(a) as usize]
            ^ t[1][(y as u8).wrapping_add(b) as usize]
            ^ t[2][(y as u8).wrapping_add(c) as usize];
    }
    chunk.copy_from_slice(&tmp);
}

fn tables() -> [Vec<u8>; 3] {
    let src = include_str!("../../src/crypt.rs");
    let table = |name: &str| -> Vec<u8> {
        let start = src.find(&format!("const {name}: [u8; 256] = [")).unwrap();
        let body = &src[start..];
        let body = &body[body.find('[').unwrap() + 1..];
        let body = &body[body.find('[').unwrap() + 1..body.find("];").unwrap()];
        body.split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| u8::from_str_radix(s.trim_start_matches("0x"), 16).unwrap())
            .collect()
    };
    [table("TABLE_A"), table("TABLE_B"), table("TABLE_C")]
}
