//! Bounds-checked little/big-endian readers over byte slices.

use crate::error::{Kind, Result, TpsError};

/// A cursor over a byte slice. Every read is bounds-checked and fails with
/// `kind` instead of panicking.
pub struct Reader<'a> {
    buf: &'a [u8],
    pub pos: usize,
    kind: Kind,
}

impl<'a> Reader<'a> {
    pub fn new(buf: &'a [u8], kind: Kind) -> Self {
        Reader { buf, pos: 0, kind }
    }

    pub fn remaining(&self) -> usize {
        self.buf.len() - self.pos
    }

    pub fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let end = self.pos.checked_add(n).filter(|&e| e <= self.buf.len());
        match end {
            Some(e) => {
                let s = &self.buf[self.pos..e];
                self.pos = e;
                Ok(s)
            }
            None => Err(TpsError::new(
                self.kind,
                format!(
                    "unexpected end of data: {n} bytes wanted at offset {} of {}",
                    self.pos,
                    self.buf.len()
                ),
            )),
        }
    }

    pub fn u8(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }

    pub fn le16(&mut self) -> Result<u16> {
        let b = self.take(2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }

    /// A NUL-terminated byte string (the NUL is consumed, not returned).
    pub fn zstring(&mut self) -> Result<&'a [u8]> {
        let rest = &self.buf[self.pos..];
        match rest.iter().position(|&b| b == 0) {
            Some(n) => {
                let s = &rest[..n];
                self.pos += n + 1;
                Ok(s)
            }
            None => Err(TpsError::new(
                self.kind,
                format!("unterminated string at offset {}", self.pos),
            )),
        }
    }
}

pub fn le16(b: &[u8], at: usize) -> Option<u16> {
    let s = b.get(at..at.checked_add(2)?)?;
    Some(u16::from_le_bytes([s[0], s[1]]))
}

pub fn le32(b: &[u8], at: usize) -> Option<u32> {
    let s = b.get(at..at.checked_add(4)?)?;
    Some(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

pub fn be16(b: &[u8], at: usize) -> Option<u16> {
    let s = b.get(at..at.checked_add(2)?)?;
    Some(u16::from_be_bytes([s[0], s[1]]))
}

pub fn be32(b: &[u8], at: usize) -> Option<u32> {
    let s = b.get(at..at.checked_add(4)?)?;
    Some(u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reader_bounds() {
        let mut r = Reader::new(&[1, 2, 3, b'a', 0, 9], Kind::InvalidRecord);
        assert_eq!(r.le16().unwrap(), 0x0201);
        assert_eq!(r.u8().unwrap(), 3);
        assert_eq!(r.zstring().unwrap(), b"a");
        assert!(r.le16().is_err());
        assert_eq!(r.u8().unwrap(), 9);
        assert_eq!(r.remaining(), 0);
        assert!(r.take(usize::MAX).is_err());
    }

    #[test]
    fn free_readers() {
        let b = [0x12, 0x34, 0x56, 0x78];
        assert_eq!(le32(&b, 0), Some(0x78563412));
        assert_eq!(be32(&b, 0), Some(0x12345678));
        assert_eq!(be16(&b, 2), Some(0x5678));
        assert_eq!(le16(&b, 3), None);
        assert_eq!(le32(&b, usize::MAX), None);
    }
}
