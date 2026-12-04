//! DECFLOAT(16) / DECFLOAT(34): IEEE 754-2008 decimal64 / decimal128 in
//! the densely-packed-decimal (DPD) encoding, which is what Db2 for
//! Linux, UNIX and Windows uses. The bytes are taken in the PC machine
//! (little-endian) order. This decoding has not been checked against a
//! real Db2 export; `info` says so for every DECFLOAT column.

/// Decodes one 10-bit DPD declet into three decimal digits (0..=999).
fn declet(d: u32) -> u32 {
    let b = |i: u32| (d >> i) & 1;
    // Bit names after IEEE 754-2008 table 3.3: b9..b0 = p q r s t u v w x y
    let (b9, b8, b7, b6, b5, b4, b3, b2, b1, b0) =
        (b(9), b(8), b(7), b(6), b(5), b(4), b(3), b(2), b(1), b(0));
    let (d2, d1, d0);
    if b3 == 0 {
        d2 = b9 * 4 + b8 * 2 + b7;
        d1 = b6 * 4 + b5 * 2 + b4;
        d0 = b2 * 4 + b1 * 2 + b0;
    } else {
        match (b2, b1) {
            (0, 0) => {
                d2 = b9 * 4 + b8 * 2 + b7;
                d1 = b6 * 4 + b5 * 2 + b4;
                d0 = 8 + b0;
            }
            (0, 1) => {
                d2 = b9 * 4 + b8 * 2 + b7;
                d1 = 8 + b4;
                d0 = b6 * 4 + b5 * 2 + b0;
            }
            (1, 0) => {
                d2 = 8 + b7;
                d1 = b6 * 4 + b5 * 2 + b4;
                d0 = b9 * 4 + b8 * 2 + b0;
            }
            _ => match (b6, b5) {
                (0, 0) => {
                    d2 = 8 + b7;
                    d1 = 8 + b4;
                    d0 = b9 * 4 + b8 * 2 + b0;
                }
                (0, 1) => {
                    d2 = 8 + b7;
                    d1 = b9 * 4 + b8 * 2 + b4;
                    d0 = 8 + b0;
                }
                (1, 0) => {
                    d2 = b9 * 4 + b8 * 2 + b7;
                    d1 = 8 + b4;
                    d0 = 8 + b0;
                }
                _ => {
                    d2 = 8 + b7;
                    d1 = 8 + b4;
                    d0 = 8 + b0;
                }
            },
        }
    }
    d2 * 100 + d1 * 10 + d0
}

/// Decoded DECFLOAT: a JSON-ready decimal string, or a special value
/// name (`NaN`, `sNaN`, `Infinity`, `-Infinity`).
#[derive(Debug, PartialEq)]
pub enum DecFloat {
    Finite(String),
    Special(&'static str),
}

/// `bytes` is 8 (decimal64) or 16 (decimal128) bytes, little-endian.
pub fn decode(bytes: &[u8]) -> Option<DecFloat> {
    let (ecbits, declets) = match bytes.len() {
        8 => (8u32, 5usize),
        16 => (12u32, 11usize),
        _ => return None,
    };
    let mut v: u128 = 0;
    for (i, &b) in bytes.iter().enumerate() {
        v |= (b as u128) << (8 * i);
    }
    let total = bytes.len() as u32 * 8;
    let sign = (v >> (total - 1)) & 1 == 1;
    let comb = ((v >> (total - 6)) & 0x1F) as u32;
    if comb >> 1 == 0xF {
        return Some(DecFloat::Special(if comb & 1 == 0 {
            if sign { "-Infinity" } else { "Infinity" }
        } else if (v >> (total - 7)) & 1 == 1 {
            "sNaN"
        } else {
            "NaN"
        }));
    }
    let (msd, exp_hi) = if comb >> 3 == 3 {
        (8 + (comb & 1), (comb >> 1) & 3)
    } else {
        (comb & 7, comb >> 3)
    };
    let exp_cont = ((v >> (total - 6 - ecbits)) & ((1u128 << ecbits) - 1)) as u32;
    let bias: i64 = if bytes.len() == 8 { 398 } else { 6176 };
    let exponent = ((exp_hi << ecbits) | exp_cont) as i64 - bias;
    let mut digits = String::new();
    digits.push(char::from(b'0' + msd as u8));
    for k in (0..declets).rev() {
        let d = ((v >> (10 * k)) & 0x3FF) as u32;
        digits.push_str(&format!("{:03}", declet(d)));
    }
    let digits = digits.trim_start_matches('0');
    let digits = if digits.is_empty() { "0" } else { digits };
    let mut s = String::new();
    if sign {
        s.push('-');
    }
    if exponent >= 0 {
        // Integer coefficient times 10^exponent: plain digits for small
        // exponents, E notation otherwise (still exact).
        if exponent <= 20 && digits != "0" {
            s.push_str(digits);
            s.extend(std::iter::repeat_n('0', exponent as usize));
        } else if digits == "0" {
            s.push('0');
        } else {
            s.push_str(&format!("{digits}E{exponent}"));
        }
    } else {
        let scale = (-exponent) as usize;
        if scale > 40 {
            s.push_str(&format!("{digits}E{exponent}"));
        } else if digits.len() > scale {
            let (i, f) = digits.split_at(digits.len() - scale);
            s.push_str(&format!("{i}.{f}"));
        } else {
            s.push_str("0.");
            s.extend(std::iter::repeat_n('0', scale - digits.len()));
            s.push_str(digits);
        }
    }
    Some(DecFloat::Finite(s))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d64(x: u64) -> Option<DecFloat> {
        decode(&x.to_le_bytes())
    }

    #[test]
    fn decimal64() {
        // Reference encodings from the IEEE 754 / decNumber test vectors.
        assert_eq!(d64(0x2238000000000001), Some(DecFloat::Finite("1".into())));
        assert_eq!(d64(0xA238000000000001), Some(DecFloat::Finite("-1".into())));
        assert_eq!(d64(0x2238000000000000), Some(DecFloat::Finite("0".into())));
        // 1.5 = 15E-1
        assert_eq!(
            d64(0x2234000000000015),
            Some(DecFloat::Finite("1.5".into()))
        );
        // 1234567890123456 (16 digits)
        assert_eq!(
            d64(0x263934B9C1E28E56),
            Some(DecFloat::Finite("1234567890123456".into()))
        );
        assert_eq!(d64(0x7800000000000000), Some(DecFloat::Special("Infinity")));
        assert_eq!(
            d64(0xF800000000000000),
            Some(DecFloat::Special("-Infinity"))
        );
        assert_eq!(d64(0x7C00000000000000), Some(DecFloat::Special("NaN")));
    }

    #[test]
    fn declets() {
        assert_eq!(declet(0x000), 0);
        assert_eq!(declet(0x3FF), 999);
        assert_eq!(declet(0x0FF), 999);
        assert_eq!(declet(0x015), 15);
        // 0x07E: v=1, wx=11, st=11 -> 8+r, 8+u, 8+y
        assert_eq!(declet(0x07E), 898);
        assert_eq!(declet(0x07F), 899);
    }
}
