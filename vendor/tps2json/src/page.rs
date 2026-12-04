//! Pages: the 13-byte page header, RLE decompression, and the prefix-shared
//! record encoding inside a page.
//!
//! Page header (all little-endian):
//!
//! | off | size | meaning |
//! |----:|-----:|---|
//! | 0 | 4 | absolute file offset of this page (self-check) |
//! | 4 | 2 | stored size, header included |
//! | 6 | 2 | unpacked size, header included (== stored when not compressed) |
//! | 8 | 2 | size without record prefix sharing (informational) |
//! | 10 | 2 | record count |
//! | 12 | 1 | B+tree level: 0 = leaf |
//!
//! Branch pages (level > 0) start with `count` little-endian u32 child page
//! numbers, stored uncompressed, followed by `count` records (the first key
//! of each child). Leaf pages hold `count` records.
//!
//! Each record starts with a flag byte: 0x80 = a u16 record length follows,
//! 0x40 = a u16 key (header) length follows; the low six bits are the
//! number of leading bytes copied from the previous record of the page.
//! Lengths that are not present are inherited from the previous record.

use crate::bytes::{Reader, be16, be32, le16, le32};
use crate::error::{Kind, Result, TpsError, err};
use crate::source::{Source, page_offset};

pub const PAGE_HEADER: usize = 13;

#[derive(Clone, Debug)]
pub struct PageHeader {
    pub offset: u64,
    pub size: u16,
    pub unpacked: u16,
    pub expanded: u16,
    pub count: u16,
    pub level: u8,
}

impl PageHeader {
    pub fn compressed(&self) -> bool {
        self.size != self.unpacked
    }
    /// Bytes the page occupies on disk, rounded up to 0x100.
    pub fn allocated(&self) -> u64 {
        (self.size as u64).div_ceil(0x100) * 0x100
    }
}

#[derive(Clone, Debug)]
pub struct Record {
    pub bytes: Vec<u8>,
    pub header_len: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecKind {
    /// The empty record that opens the leftmost leaf.
    Empty,
    /// Table name: key is 0xFE + name, payload is the table number.
    TableName {
        table: u32,
    },
    Data {
        table: u32,
        recno: u32,
    },
    /// Per-table counters (0xF6).
    Metadata {
        table: u32,
        about: u8,
    },
    /// One block of a table definition (0xFA).
    TableDef {
        table: u32,
        block: u16,
    },
    /// Collation tables for NOCASE keys (0xFB).
    Locale {
        table: u32,
    },
    /// One block of a MEMO/BLOB value (0xFC).
    Memo {
        table: u32,
        recno: u32,
        memo: u8,
        seq: u16,
    },
    /// An entry of key/index number `index` (type byte below 0xF3).
    Index {
        table: u32,
        index: u8,
        recno: u32,
    },
    /// Too short or of an unrecognized type; kept as raw bytes.
    Unknown {
        typ: Option<u8>,
    },
}

impl Record {
    pub fn key(&self) -> &[u8] {
        &self.bytes[..self.header_len.min(self.bytes.len())]
    }
    pub fn payload(&self) -> &[u8] {
        &self.bytes[self.header_len.min(self.bytes.len())..]
    }

    pub fn kind(&self) -> RecKind {
        let b = &self.bytes;
        if b.is_empty() {
            return RecKind::Empty;
        }
        if b[0] == 0xFE {
            return match be32(self.payload(), 0) {
                Some(table) => RecKind::TableName { table },
                None => RecKind::Unknown { typ: Some(0xFE) },
            };
        }
        let (Some(table), Some(&typ)) = (be32(b, 0), b.get(4)) else {
            return RecKind::Unknown { typ: None };
        };
        let unknown = RecKind::Unknown { typ: Some(typ) };
        match typ {
            0xF3 => be32(b, 5).map_or(unknown, |recno| RecKind::Data { table, recno }),
            0xF6 => RecKind::Metadata {
                table,
                about: b.get(5).copied().unwrap_or(0),
            },
            0xFA => le16(b, 5).map_or(unknown, |block| RecKind::TableDef { table, block }),
            0xFB => RecKind::Locale { table },
            0xFC => match (be32(b, 5), b.get(9), be16(b, 10)) {
                (Some(recno), Some(&memo), Some(seq)) => RecKind::Memo {
                    table,
                    recno,
                    memo,
                    seq,
                },
                _ => unknown,
            },
            t if t < 0xF3 => match b.len().checked_sub(4).and_then(|at| be32(b, at)) {
                Some(recno) if b.len() >= 9 => RecKind::Index {
                    table,
                    index: t,
                    recno,
                },
                _ => unknown,
            },
            _ => unknown,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Page {
    pub hdr: PageHeader,
    pub children: Vec<u32>,
    pub records: Vec<Record>,
    /// Bytes left over after `count` records (should be 0).
    pub trailing: usize,
}

/// Decodes TopSpeed page compression: repeated
/// `[count][count literal bytes][repeat]` segments where `repeat` copies of
/// the last literal byte follow. Counts above 0x7F take two bytes:
/// `0x80 | (n & 0x7F)`, then `n >> 7`.
pub fn rle_decode(src: &[u8], out_len: usize) -> Result<Vec<u8>> {
    fn count(src: &[u8], p: &mut usize) -> Result<usize> {
        let n = *src.get(*p).ok_or_else(|| bad("count past end of input"))? as usize;
        *p += 1;
        if n > 0x7F {
            let msb = *src
                .get(*p)
                .ok_or_else(|| bad("two-byte count past end of input"))?
                as usize;
            *p += 1;
            return Ok((msb << 7) + (n & 0x7F));
        }
        Ok(n)
    }
    fn bad(m: &str) -> TpsError {
        TpsError::new(Kind::InvalidCompression, format!("RLE: {m}"))
    }
    let mut out = Vec::with_capacity(out_len);
    let mut p = 0usize;
    while p < src.len() && out.len() < out_len {
        let skip = count(src, &mut p)?;
        if skip == 0 {
            return Err(bad("zero-length literal run"));
        }
        let lit = src
            .get(p..p + skip)
            .ok_or_else(|| bad("literal run past end of input"))?;
        if out.len() + skip > out_len {
            return Err(bad("literal run past the unpacked page size"));
        }
        out.extend_from_slice(lit);
        p += skip;
        if p < src.len() && out.len() < out_len {
            let repeat = count(src, &mut p)?;
            if out.len() + repeat > out_len {
                return Err(bad("repeat run past the unpacked page size"));
            }
            let last = *out
                .last()
                .ok_or_else(|| bad("repeat with nothing to repeat"))?;
            out.resize(out.len() + repeat, last);
        }
    }
    if out.len() != out_len {
        return Err(bad(&format!(
            "unpacked {} bytes, page header says {out_len}",
            out.len()
        )));
    }
    // Writers leave a padding byte after the last segment at times; like
    // the reference readers, input after a complete page is ignored.
    Ok(out)
}

/// Decodes `count` prefix-shared records.
pub fn decode_records(data: &[u8], count: usize) -> Result<(Vec<Record>, usize)> {
    let mut r = Reader::new(data, Kind::InvalidRecord);
    let mut out: Vec<Record> = Vec::with_capacity(count.min(4096));
    let (mut len, mut hlen) = (0usize, 0usize);
    for i in 0..count {
        let flags = r.u8()?;
        if flags & 0x80 != 0 {
            len = r.le16()? as usize;
        }
        if flags & 0x40 != 0 {
            hlen = r.le16()? as usize;
        }
        let copy = (flags & 0x3F) as usize;
        let prev: &[u8] = out.last().map(|x| x.bytes.as_slice()).unwrap_or(&[]);
        if copy > prev.len() || copy > len {
            return err(
                Kind::InvalidRecord,
                format!(
                    "record {i} copies {copy} bytes from a previous record of {} bytes (length {len})",
                    prev.len()
                ),
            );
        }
        if hlen > len {
            return err(
                Kind::InvalidRecord,
                format!("record {i}: key length {hlen} exceeds record length {len}"),
            );
        }
        let mut bytes = Vec::with_capacity(len);
        bytes.extend_from_slice(&prev[..copy]);
        bytes.extend_from_slice(r.take(len - copy)?);
        out.push(Record {
            bytes,
            header_len: hlen,
        });
    }
    Ok((out, r.remaining()))
}

/// Reads the 13-byte header of page `n` and checks its self-offset.
pub fn read_page_header(src: &mut Source, n: u32) -> Result<PageHeader> {
    let offset = page_offset(n);
    let h = src.read_at(offset, PAGE_HEADER)?;
    let addr = le32(&h, 0).unwrap_or(0) as u64;
    if addr != offset {
        return err(
            Kind::InvalidPageReference,
            format!("no page at 0x{offset:x} (page {n}): self-offset field is 0x{addr:x}"),
        );
    }
    let hdr = PageHeader {
        offset,
        size: le16(&h, 4).unwrap_or(0),
        unpacked: le16(&h, 6).unwrap_or(0),
        expanded: le16(&h, 8).unwrap_or(0),
        count: le16(&h, 10).unwrap_or(0),
        level: h[12],
    };
    if (hdr.size as usize) < PAGE_HEADER || (hdr.unpacked as usize) < PAGE_HEADER {
        return err(
            Kind::InvalidPage,
            format!(
                "page {n}: sizes {} / {} are smaller than the page header",
                hdr.size, hdr.unpacked
            ),
        );
    }
    Ok(hdr)
}

/// Reads and decodes page `n`.
pub fn read_page(src: &mut Source, n: u32) -> Result<Page> {
    let hdr = read_page_header(src, n)?;
    let raw = src.read_at(hdr.offset, hdr.size as usize)?;
    let body = &raw[PAGE_HEADER..];
    let child_bytes = if hdr.level > 0 {
        hdr.count as usize * 4
    } else {
        0
    };
    let ctx = |e: TpsError| TpsError::new(e.kind, format!("page {n}: {}", e.msg));
    if child_bytes > body.len() {
        return err(
            Kind::InvalidPage,
            format!("page {n}: {} children do not fit in the page", hdr.count),
        );
    }
    let children = (0..hdr.count as usize)
        .take(if hdr.level > 0 { usize::MAX } else { 0 })
        .map(|i| le32(body, i * 4).unwrap_or(0))
        .collect();
    let rest = &body[child_bytes..];
    let unpacked_body = (hdr.unpacked as usize)
        .checked_sub(PAGE_HEADER + child_bytes)
        .ok_or_else(|| {
            TpsError::new(
                Kind::InvalidPage,
                format!("page {n}: unpacked size smaller than its child list"),
            )
        })?;
    let data = if hdr.compressed() {
        rle_decode(rest, unpacked_body).map_err(ctx)?
    } else {
        rest.to_vec()
    };
    let (records, trailing) = decode_records(&data, hdr.count as usize).map_err(ctx)?;
    Ok(Page {
        hdr,
        children,
        records,
        trailing,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rle_literal_only() {
        assert_eq!(rle_decode(&[3, 1, 2, 3], 3).unwrap(), vec![1, 2, 3]);
    }

    #[test]
    fn rle_repeat_and_alternate() {
        // "ab" then 4 more 'b', then "c"
        let out = rle_decode(&[2, b'a', b'b', 4, 1, b'c'], 7).unwrap();
        assert_eq!(out, b"abbbbbc");
    }

    #[test]
    fn rle_two_byte_counts() {
        // literal of 1 byte, then repeat 300 = 0x80|(300&0x7f), 300>>7
        let n = 300usize;
        let src = [1, 0x20, 0x80 | (n & 0x7F) as u8, (n >> 7) as u8];
        let out = rle_decode(&src, 301).unwrap();
        assert_eq!(out.len(), 301);
        assert!(out.iter().all(|&b| b == 0x20));
        // two-byte literal count
        let mut src = vec![0x80 | (200 & 0x7F) as u8, 1];
        src.extend(std::iter::repeat_n(7u8, 200));
        assert_eq!(rle_decode(&src, 200).unwrap().len(), 200);
    }

    #[test]
    fn rle_errors() {
        assert!(rle_decode(&[0], 1).is_err()); // zero literal
        assert!(rle_decode(&[5, 1, 2], 5).is_err()); // truncated
        assert!(rle_decode(&[2, 1, 2], 3).is_err()); // short output
        assert!(rle_decode(&[2, 1, 2, 9], 4).is_err()); // repeat overflows
        assert!(rle_decode(&[2, 1, 2], 1).is_err()); // literal overflows
        assert!(rle_decode(&[0x85], 5).is_err()); // two-byte count truncated
        assert_eq!(rle_decode(&[1, 1, 1, 0], 2).unwrap(), vec![1, 1]); // trailing input ignored
    }

    #[test]
    fn records_inherit() {
        // r0: C0 len=5 hlen=2 "ABCDE"; r1: copy 3, no lengths -> "ABC" + "XY"
        let data = [
            0xC0, 5, 0, 2, 0, b'A', b'B', b'C', b'D', b'E', 0x03, b'X', b'Y', // r1
            0x81, 3, 0, b'Z', b'Q', // r2: new length 3, copy 1 -> "AZQ"
        ];
        let (recs, rest) = decode_records(&data, 3).unwrap();
        assert_eq!(rest, 0);
        assert_eq!(recs[0].bytes, b"ABCDE");
        assert_eq!(recs[1].bytes, b"ABCXY");
        assert_eq!(recs[1].header_len, 2);
        assert_eq!(recs[2].bytes, b"AZQ");
        assert!(decode_records(&data, 4).is_err());
        // copy beyond previous record
        assert!(decode_records(&[0xC0, 1, 0, 0, 0, b'a', 0x05, b'b'], 2).is_err());
        // key longer than record
        assert!(decode_records(&[0xC0, 1, 0, 2, 0, b'a'], 1).is_err());
    }

    #[test]
    fn kinds() {
        let rec = |b: &[u8], h| Record {
            bytes: b.to_vec(),
            header_len: h,
        };
        let data = rec(&[0, 0, 0, 1, 0xF3, 0, 0, 0, 7, 0xAA], 9);
        assert_eq!(data.kind(), RecKind::Data { table: 1, recno: 7 });
        assert_eq!(data.payload(), &[0xAA]);
        let name = rec(&[0xFE, b'T', 0, 0, 0, 2], 2);
        assert_eq!(name.kind(), RecKind::TableName { table: 2 });
        let memo = rec(&[0, 0, 0, 1, 0xFC, 0, 0, 0, 7, 1, 0, 2, b'x'], 12);
        assert_eq!(
            memo.kind(),
            RecKind::Memo {
                table: 1,
                recno: 7,
                memo: 1,
                seq: 2
            }
        );
        let idx = rec(&[0, 0, 0, 1, 0x00, b'k', 0, 0, 0, 9], 10);
        assert_eq!(
            idx.kind(),
            RecKind::Index {
                table: 1,
                index: 0,
                recno: 9
            }
        );
        let def = rec(&[0, 0, 0, 1, 0xFA, 1, 0], 7);
        assert_eq!(def.kind(), RecKind::TableDef { table: 1, block: 1 });
        assert_eq!(rec(&[], 0).kind(), RecKind::Empty);
        assert_eq!(rec(&[1, 2], 2).kind(), RecKind::Unknown { typ: None });
        assert_eq!(
            rec(&[0, 0, 0, 1, 0xF9], 5).kind(),
            RecKind::Unknown { typ: Some(0xF9) }
        );
    }
}
