//! The record format: a header of serial types, then the values.
//! Decoding does not depend on any schema.

use super::error::{ErrorKind, RawError, Result};
use super::varint::read_varint;

/// One decoded field, borrowing TEXT and BLOB bytes from the payload.
#[derive(Clone, Debug, PartialEq)]
pub enum Field<'a> {
    Null,
    Int(i64),
    Real(f64),
    Text(&'a [u8]),
    Blob(&'a [u8]),
}

/// Size of the value for a serial type, or Err for the reserved 10/11.
pub fn serial_size(t: u64) -> Result<u64> {
    Ok(match t {
        0 | 8 | 9 => 0,
        1 => 1,
        2 => 2,
        3 => 3,
        4 => 4,
        5 => 6,
        6 | 7 => 8,
        10 | 11 => {
            return Err(RawError::new(
                ErrorKind::InvalidSerialType,
                format!("reserved serial type {t}"),
            ));
        }
        n => (n - 12) / 2,
    })
}

fn signed(b: &[u8]) -> i64 {
    // Big-endian two's complement of 1..8 bytes, sign-extended.
    let mut v: i64 = if b[0] & 0x80 != 0 { -1 } else { 0 };
    for &x in b {
        v = (v << 8) | x as i64;
    }
    v
}

pub fn decode(payload: &[u8]) -> Result<Vec<Field<'_>>> {
    let (hlen, n) = read_varint(payload).map_err(|e| e.at(0, 0))?;
    if hlen < n as u64 || hlen > payload.len() as u64 {
        return Err(RawError::new(
            ErrorKind::InvalidRecord,
            format!(
                "record header size {hlen} invalid for a {}-byte payload",
                payload.len()
            ),
        ));
    }
    let hlen = hlen as usize;
    let mut types = Vec::new();
    let mut pos = n;
    while pos < hlen {
        let (t, k) = read_varint(&payload[pos..hlen]).map_err(|_| {
            RawError::new(
                ErrorKind::InvalidRecord,
                "serial type runs past the record header",
            )
        })?;
        types.push(t);
        pos += k;
    }
    let mut out = Vec::with_capacity(types.len());
    let mut body = hlen;
    for (i, &t) in types.iter().enumerate() {
        let size = serial_size(t)?;
        let end = (body as u64)
            .checked_add(size)
            .filter(|&e| e <= payload.len() as u64)
            .ok_or_else(|| {
                RawError::new(
                    ErrorKind::InvalidRecord,
                    format!("field {i} ({size} bytes) runs past the end of the payload"),
                )
            })? as usize;
        let b = &payload[body..end];
        out.push(match t {
            0 => Field::Null,
            1..=6 => Field::Int(signed(b)),
            7 => Field::Real(f64::from_bits(u64::from_be_bytes(b.try_into().unwrap()))),
            8 => Field::Int(0),
            9 => Field::Int(1),
            n if n % 2 == 0 => Field::Blob(b),
            _ => Field::Text(b),
        });
        body = end;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raw::varint::write_varint;

    fn record(fields: &[(u64, &[u8])]) -> Vec<u8> {
        let mut hdr: Vec<u8> = fields.iter().flat_map(|(t, _)| write_varint(*t)).collect();
        let mut h = write_varint(hdr.len() as u64 + 1);
        h.append(&mut hdr);
        for (_, b) in fields {
            h.extend_from_slice(b);
        }
        h
    }

    #[test]
    fn integers() {
        let r = record(&[
            (1, &[0xff]),
            (2, &[0x80, 0x00]),
            (3, &[0x7f, 0xff, 0xff]),
            (3, &[0x80, 0x00, 0x00]),
            (4, &[0xff, 0xff, 0xff, 0xfe]),
            (5, &[0x80, 0, 0, 0, 0, 0]),
            (5, &[0x00, 0, 0, 0, 0, 1]),
            (6, &[0x80, 0, 0, 0, 0, 0, 0, 0]),
            (8, &[]),
            (9, &[]),
        ]);
        let f = decode(&r).unwrap();
        assert_eq!(
            f,
            vec![
                Field::Int(-1),
                Field::Int(-32768),
                Field::Int(8_388_607),
                Field::Int(-8_388_608),
                Field::Int(-2),
                Field::Int(-(1 << 47)),
                Field::Int(1),
                Field::Int(i64::MIN),
                Field::Int(0),
                Field::Int(1),
            ]
        );
    }

    #[test]
    fn other_types() {
        let r = record(&[
            (0, &[]),
            (7, &1.5f64.to_be_bytes()),
            (13 + 2 * 3, b"abc"),
            (12 + 2 * 2, &[0, 1]),
            (12, &[]),
            (13, &[]),
        ]);
        let f = decode(&r).unwrap();
        assert_eq!(
            f,
            vec![
                Field::Null,
                Field::Real(1.5),
                Field::Text(b"abc"),
                Field::Blob(&[0, 1]),
                Field::Blob(&[]),
                Field::Text(&[]),
            ]
        );
    }

    #[test]
    fn invalid() {
        assert!(decode(&record(&[(10, &[])])).is_err());
        assert!(decode(&record(&[(11, &[])])).is_err());
        // Field larger than the payload.
        let mut r = record(&[(13 + 2 * 5, b"abc")]);
        assert!(decode(&r).is_err());
        // Header size larger than the payload.
        r[0] = 0x7f;
        assert!(decode(&r).is_err());
        assert!(decode(&[]).is_err());
        // Header size smaller than its own varint.
        assert!(decode(&[0x00]).is_err());
        // A huge serial type must not overflow.
        let r = record(&[(u64::MAX - 1, &[])]);
        assert!(decode(&r).is_err());
    }
}
