//! The PC/IXF record envelope.
//!
//! A PC/IXF file is an uninterrupted sequence of variable-length records.
//! Every record starts with a 6-byte record-length indicator: the length
//! of the *rest* of the record (type byte included) as right-aligned
//! decimal characters. Record boundaries come exclusively from that
//! length; nothing here ever scans for type letters.
//!
//! The indicator has six decimal digits, so no record can be longer than
//! 999,999 bytes: buffers are bounded by construction. The reader never
//! seeks, so it works on standard input as well as on files.

use std::io::{ErrorKind, Read};

/// Largest data area of a D record documented by IBM (IXFDCOLS plus the
/// 8 bytes of IXFDRECT, IXFDRID and IXFDFIL1 is the declared length).
pub const MAX_D_DATA: usize = 32_771;

/// One physical record.
pub struct Record {
    /// Byte offset of the record-length indicator in the input.
    pub offset: u64,
    /// The declared length (bytes after the indicator).
    pub length: usize,
    /// IXF??RECT: `H`, `T`, `C`, `D`, `A`, or anything else.
    pub rtype: u8,
    /// The bytes after the type byte (`length - 1` bytes).
    pub body: Vec<u8>,
}

/// How reading the next record ended, when it did not produce one.
#[derive(Debug, PartialEq, Eq)]
pub enum End {
    /// Clean end of input at a record boundary.
    Eof,
    /// The input stops inside a record, or the indicator is not a number.
    /// Reading cannot continue: the next boundary is unknown.
    Broken(String),
}

pub struct Reader<R: Read> {
    inner: R,
    offset: u64,
}

/// Parses a right-aligned decimal field (blank padding allowed on the
/// left and right; an all-blank field is `None`). Never panics.
pub fn parse_decimal(b: &[u8]) -> Option<u64> {
    let s = std::str::from_utf8(b)
        .ok()?
        .trim_matches(|c| c == ' ' || c == '\0');
    if s.is_empty() || !s.bytes().all(|c| c.is_ascii_digit()) || s.len() > 18 {
        return None;
    }
    s.parse().ok()
}

impl<R: Read> Reader<R> {
    pub fn new(inner: R) -> Self {
        Reader { inner, offset: 0 }
    }

    /// Bytes consumed so far.
    pub fn offset(&self) -> u64 {
        self.offset
    }

    /// Reads up to `buf.len()` bytes, retrying short reads; returns the
    /// number read (less than requested only at end of input).
    fn fill(&mut self, buf: &mut [u8]) -> Result<usize, String> {
        let mut n = 0;
        while n < buf.len() {
            match self.inner.read(&mut buf[n..]) {
                Ok(0) => break,
                Ok(k) => n += k,
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(e) => {
                    return Err(format!(
                        "read error at offset {}: {e}",
                        self.offset + n as u64
                    ));
                }
            }
        }
        self.offset += n as u64;
        Ok(n)
    }

    /// The next record. I/O errors are returned as `Err`.
    pub fn next(&mut self) -> Result<Result<Record, End>, String> {
        let start = self.offset;
        let mut len = [0u8; 6];
        let n = self.fill(&mut len)?;
        if n == 0 {
            return Ok(Err(End::Eof));
        }
        // A DOS end-of-file mark (0x1A) or zero padding after the last
        // record is reported, not decoded.
        if n < 6 {
            return Ok(Err(End::Broken(format!(
                "{n} trailing byte(s) at offset {start} are not a record (hex {})",
                crate::value::hex(&len[..n])
            ))));
        }
        let Some(length) = parse_decimal(&len) else {
            return Ok(Err(End::Broken(format!(
                "invalid record-length indicator at offset {start} (hex {})",
                crate::value::hex(&len)
            ))));
        };
        let length = length as usize; // at most 999,999
        if length == 0 {
            return Ok(Err(End::Broken(format!(
                "record at offset {start} declares length 0 (no record type)"
            ))));
        }
        let mut body = vec![0u8; length];
        let got = self.fill(&mut body)?;
        if got < length {
            return Ok(Err(End::Broken(format!(
                "record at offset {start} is truncated: {length} bytes declared, {got} present"
            ))));
        }
        let rtype = body[0];
        body.remove(0);
        Ok(Ok(Record {
            offset: start,
            length,
            rtype,
            body,
        }))
    }
}

/// Bounds-checked accessor over a record body, with the field offsets of
/// IBM's tables (which count from the record-length indicator; the body
/// starts after the type byte, i.e. at table offset 7).
pub struct Fields<'a> {
    pub body: &'a [u8],
    pub pos: usize,
}

impl<'a> Fields<'a> {
    pub fn new(body: &'a [u8]) -> Self {
        Fields { body, pos: 0 }
    }

    /// The next `n` bytes, or `None` (and the cursor at the end) when the
    /// record is shorter.
    pub fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let end = self.pos.checked_add(n)?;
        if end > self.body.len() {
            self.pos = self.body.len();
            return None;
        }
        let s = &self.body[self.pos..end];
        self.pos = end;
        Some(s)
    }

    pub fn rest(&mut self) -> &'a [u8] {
        let s = &self.body[self.pos..];
        self.pos = self.body.len();
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimals() {
        assert_eq!(parse_decimal(b"000123"), Some(123));
        assert_eq!(parse_decimal(b"   123"), Some(123));
        assert_eq!(parse_decimal(b"      "), None);
        assert_eq!(parse_decimal(b"12a456"), None);
        assert_eq!(parse_decimal(b"-12345"), None);
    }

    #[test]
    fn envelope() {
        let data = b"000004Dabc000002Hx00";
        let mut r = Reader::new(&data[..]);
        let a = r.next().unwrap().unwrap();
        assert_eq!(
            (a.offset, a.length, a.rtype, a.body.as_slice()),
            (0, 4, b'D', &b"abc"[..])
        );
        let b = r.next().unwrap().unwrap();
        assert_eq!(
            (b.offset, b.rtype, b.body.as_slice()),
            (10, b'H', &b"x"[..])
        );
        assert!(matches!(r.next().unwrap(), Err(End::Broken(_))));
        let mut r = Reader::new(&b"000010Dabc"[..]);
        assert!(matches!(r.next().unwrap(), Err(End::Broken(m)) if m.contains("truncated")));
        let mut r = Reader::new(&b""[..]);
        assert_eq!(r.next().unwrap().err(), Some(End::Eof));
    }
}
