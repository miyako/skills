//! SQLite variable-length integers: 1 to 9 bytes, big-endian; the first
//! eight bytes carry 7 bits each (high bit = more bytes follow), a ninth
//! byte carries all 8 bits.

use super::error::{ErrorKind, RawError, Result};

pub fn read_varint(input: &[u8]) -> Result<(u64, usize)> {
    let mut v: u64 = 0;
    for i in 0..9 {
        let Some(&b) = input.get(i) else {
            return Err(RawError::new(ErrorKind::InvalidVarint, "truncated varint"));
        };
        if i == 8 {
            return Ok(((v << 8) | b as u64, 9));
        }
        v = (v << 7) | (b & 0x7f) as u64;
        if b & 0x80 == 0 {
            return Ok((v, i + 1));
        }
    }
    unreachable!()
}

/// Encodes a varint (used by tests and fixtures).
pub fn write_varint(v: u64) -> Vec<u8> {
    if v > 0x00ff_ffff_ffff_ffff {
        // 9 bytes: 8 x 7 bits, then 8 bits.
        let mut out = vec![0u8; 9];
        out[8] = v as u8;
        let mut x = v >> 8;
        for i in (0..8).rev() {
            out[i] = (x & 0x7f) as u8 | 0x80;
            x >>= 7;
        }
        return out;
    }
    let mut groups = Vec::new();
    let mut x = v;
    loop {
        groups.push((x & 0x7f) as u8);
        x >>= 7;
        if x == 0 {
            break;
        }
    }
    groups.reverse();
    let n = groups.len();
    for g in groups.iter_mut().take(n - 1) {
        *g |= 0x80;
    }
    groups
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lengths_and_boundaries() {
        let cases: &[(u64, usize)] = &[
            (0, 1),
            (0x7f, 1),
            (0x80, 2),
            (0x3fff, 2),
            (0x4000, 3),
            (0x1f_ffff, 3),
            (0x20_0000, 4),
            (0x0fff_ffff, 4),
            (0x1000_0000, 5),
            (0x7_ffff_ffff, 5),
            (0x8_0000_0000, 6),
            (0x3ff_ffff_ffff, 6),
            (0x400_0000_0000, 7),
            (0x1_ffff_ffff_ffff, 7),
            (0x2_0000_0000_0000, 8),
            (0xff_ffff_ffff_ffff, 8),
            (0x100_0000_0000_0000, 9),
            (u64::MAX, 9),
        ];
        for &(v, len) in cases {
            let enc = write_varint(v);
            assert_eq!(enc.len(), len, "length of {v:#x}");
            assert_eq!(read_varint(&enc).unwrap(), (v, len), "value {v:#x}");
            // Trailing bytes are not consumed.
            let mut more = enc.clone();
            more.extend_from_slice(&[0xff, 0xff]);
            assert_eq!(read_varint(&more).unwrap(), (v, len));
            // Every strict prefix is truncated.
            for k in 0..len {
                assert!(read_varint(&enc[..k]).is_err());
            }
        }
    }

    #[test]
    fn ninth_byte_is_eight_bits() {
        let b = [0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0xff];
        assert_eq!(read_varint(&b).unwrap(), (0xff, 9));
        let b = [0xff; 9];
        assert_eq!(read_varint(&b).unwrap(), (u64::MAX, 9));
    }

    #[test]
    fn signed_rowids() {
        let enc = write_varint(-1i64 as u64);
        assert_eq!(read_varint(&enc).unwrap().0 as i64, -1);
        let enc = write_varint(i64::MIN as u64);
        assert_eq!(read_varint(&enc).unwrap().0 as i64, i64::MIN);
    }

    #[test]
    fn exhaustive_small_and_pseudo_random() {
        for v in 0..70_000u64 {
            assert_eq!(read_varint(&write_varint(v)).unwrap().0, v);
        }
        let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
        for _ in 0..100_000 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let v = x >> (x % 64);
            assert_eq!(read_varint(&write_varint(v)).unwrap().0, v);
        }
    }
}
