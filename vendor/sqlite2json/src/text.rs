//! TEXT decoding (UTF-8, UTF-16LE, UTF-16BE) with an explicit policy for
//! bytes that are not valid in the database encoding, plus hex/base64.

use crate::model::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DbEncoding {
    Utf8,
    Utf16le,
    Utf16be,
}

impl DbEncoding {
    pub fn from_header(n: u32) -> Option<DbEncoding> {
        match n {
            1 => Some(DbEncoding::Utf8),
            2 => Some(DbEncoding::Utf16le),
            3 => Some(DbEncoding::Utf16be),
            _ => None,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            DbEncoding::Utf8 => "UTF-8",
            DbEncoding::Utf16le => "UTF-16le",
            DbEncoding::Utf16be => "UTF-16be",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum TextPolicy {
    /// Replace invalid sequences with U+FFFD (counted in warnings)
    Lossy,
    /// Stop with an error at the first invalid value
    Strict,
    /// Keep the value as {"invalid": ..., "raw": hex} (exact bytes)
    Preserve,
}

/// What happened while decoding one value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextIssue {
    None,
    /// Invalid sequences were replaced.
    Lossy,
    /// Not valid UTF-8; decoded with the fallback encoding.
    Fallback,
    /// Kept as raw bytes (preserve policy).
    Preserved,
}

#[derive(Clone, Copy)]
pub struct TextDecoder {
    pub encoding: DbEncoding,
    pub policy: TextPolicy,
    pub fallback: Option<&'static encoding_rs::Encoding>,
}

impl TextDecoder {
    /// Decodes stored TEXT bytes. Err only under the strict policy.
    pub fn decode(&self, b: &[u8]) -> Result<(Value, TextIssue), String> {
        let (decoded, valid) = match self.encoding {
            DbEncoding::Utf8 => match std::str::from_utf8(b) {
                Ok(s) => return Ok((Value::Text(s.to_string()), TextIssue::None)),
                Err(_) => {
                    if let Some(enc) = self.fallback {
                        let (s, had_errors) = enc.decode_without_bom_handling(b);
                        if !had_errors || self.policy == TextPolicy::Lossy {
                            return Ok((Value::Text(s.into_owned()), TextIssue::Fallback));
                        }
                    }
                    (String::from_utf8_lossy(b).into_owned(), false)
                }
            },
            DbEncoding::Utf16le | DbEncoding::Utf16be => {
                let le = self.encoding == DbEncoding::Utf16le;
                let units = b.chunks_exact(2).map(|c| {
                    if le {
                        u16::from_le_bytes([c[0], c[1]])
                    } else {
                        u16::from_be_bytes([c[0], c[1]])
                    }
                });
                let mut ok = b.len() % 2 == 0;
                let s: String = char::decode_utf16(units)
                    .map(|r| {
                        r.unwrap_or_else(|_| {
                            ok = false;
                            char::REPLACEMENT_CHARACTER
                        })
                    })
                    .collect();
                if ok {
                    return Ok((Value::Text(s), TextIssue::None));
                }
                (s, false)
            }
        };
        debug_assert!(!valid);
        match self.policy {
            TextPolicy::Lossy => Ok((Value::Text(decoded), TextIssue::Lossy)),
            TextPolicy::Preserve => Ok((
                Value::Invalid {
                    reason: format!("text is not valid {}", self.encoding.name()),
                    raw: b.to_vec(),
                },
                TextIssue::Preserved,
            )),
            TextPolicy::Strict => Err(format!(
                "text is not valid {} (bytes {})",
                self.encoding.name(),
                hex(&b[..b.len().min(32)])
            )),
        }
    }
}

pub fn hex(b: &[u8]) -> String {
    const H: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(b.len() * 2);
    for &x in b {
        s.push(H[(x >> 4) as usize] as char);
        s.push(H[(x & 15) as usize] as char);
    }
    s
}

pub fn unhex(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok())
        .collect()
}

pub fn base64(b: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(b.len().div_ceil(3) * 4);
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16
            | (*c.get(1).unwrap_or(&0) as u32) << 8
            | *c.get(2).unwrap_or(&0) as u32;
        s.push(T[(n >> 18) as usize & 63] as char);
        s.push(T[(n >> 12) as usize & 63] as char);
        s.push(if c.len() > 1 {
            T[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        s.push(if c.len() > 2 {
            T[n as usize & 63] as char
        } else {
            '='
        });
    }
    s
}

/// Resolves an encoding label (WHATWG labels plus cpNNN aliases).
pub fn lookup_encoding(name: &str) -> Result<&'static encoding_rs::Encoding, String> {
    let n = name.trim().to_ascii_lowercase();
    let label = match n.as_str() {
        "cp932" | "sjis" | "ms932" | "windows-31j" => "shift_jis",
        "cp936" => "gbk",
        "cp949" => "euc-kr",
        "cp950" => "big5",
        other => {
            if let Some(num) = other.strip_prefix("cp")
                && num.starts_with("125")
            {
                return encoding_rs::Encoding::for_label(format!("windows-{num}").as_bytes())
                    .ok_or_else(|| format!("unknown encoding {name}"));
            }
            other
        }
    };
    encoding_rs::Encoding::for_label(label.as_bytes())
        .ok_or_else(|| format!("unknown encoding {name}"))
}

/// File extension for binary content, from its magic bytes.
pub fn sniff(b: &[u8]) -> &'static str {
    if b.starts_with(&[0xFF, 0xD8, 0xFF]) {
        "jpg"
    } else if b.starts_with(b"\x89PNG") {
        "png"
    } else if b.starts_with(b"GIF8") {
        "gif"
    } else if b.starts_with(b"BM") && b.len() > 14 {
        "bmp"
    } else if b.starts_with(b"II*\0") || b.starts_with(b"MM\0*") {
        "tif"
    } else if b.len() > 12 && &b[0..4] == b"RIFF" && &b[8..12] == b"WEBP" {
        "webp"
    } else if b.len() > 12 && &b[4..8] == b"ftyp" && (&b[8..12] == b"heic" || &b[8..12] == b"heix")
    {
        "heic"
    } else if b.starts_with(b"%PDF") {
        "pdf"
    } else if b.starts_with(b"{\\rtf") {
        "rtf"
    } else if b.starts_with(b"PK\x03\x04") {
        "zip"
    } else if b.starts_with(&[0x1F, 0x8B]) {
        "gz"
    } else if b.starts_with(b"bplist00") {
        "plist"
    } else if b.starts_with(b"SQLite format 3\0") {
        "sqlite"
    } else if b.starts_with(&[0xD0, 0xCF, 0x11, 0xE0]) {
        "ole"
    } else {
        "bin"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dec(e: DbEncoding, p: TextPolicy) -> TextDecoder {
        TextDecoder {
            encoding: e,
            policy: p,
            fallback: None,
        }
    }

    #[test]
    fn utf16() {
        let d = dec(DbEncoding::Utf16le, TextPolicy::Strict);
        assert_eq!(
            d.decode(&[0x42, 0x30, 0x3D, 0xD8, 0x00, 0xDE]).unwrap().0,
            Value::Text("あ😀".into())
        );
        let d = dec(DbEncoding::Utf16be, TextPolicy::Strict);
        assert_eq!(d.decode(&[0x30, 0x42]).unwrap().0, Value::Text("あ".into()));
        assert!(d.decode(&[0xD8, 0x00]).is_err());
        assert!(d.decode(&[0x00]).is_err());
    }

    #[test]
    fn policies() {
        let bad = [0x61, 0xFF, 0x62];
        let (v, i) = dec(DbEncoding::Utf8, TextPolicy::Lossy)
            .decode(&bad)
            .unwrap();
        assert_eq!(v, Value::Text("a\u{FFFD}b".into()));
        assert_eq!(i, TextIssue::Lossy);
        let (v, _) = dec(DbEncoding::Utf8, TextPolicy::Preserve)
            .decode(&bad)
            .unwrap();
        assert!(matches!(v, Value::Invalid { raw, .. } if raw == bad));
        assert!(
            dec(DbEncoding::Utf8, TextPolicy::Strict)
                .decode(&bad)
                .is_err()
        );
        let sjis = TextDecoder {
            encoding: DbEncoding::Utf8,
            policy: TextPolicy::Lossy,
            fallback: Some(lookup_encoding("cp932").unwrap()),
        };
        let (v, i) = sjis.decode(&[0x8E, 0x52, 0x93, 0x63]).unwrap();
        assert_eq!(v, Value::Text("山田".into()));
        assert_eq!(i, TextIssue::Fallback);
        assert_eq!(lookup_encoding("cp1252").unwrap().name(), "windows-1252");
    }

    #[test]
    fn codecs() {
        assert_eq!(base64(b"Man"), "TWFu");
        assert_eq!(base64(b"Ma"), "TWE=");
        assert_eq!(hex(&[0, 255]), "00ff");
        assert_eq!(unhex("00ff"), Some(vec![0, 255]));
        assert_eq!(unhex("0"), None);
    }
}
