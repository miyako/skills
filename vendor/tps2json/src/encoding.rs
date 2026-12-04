//! Text encodings. TopSpeed files do not record their code page: text is
//! stored in the ANSI (or, for DOS programs, OEM) code page of the machine
//! that wrote it, so the default is Windows-1252 and `--encoding` overrides.

use yore::CodePage as _;
use yore::code_pages as cp;

#[derive(Clone)]
pub struct TextEncoding {
    /// Canonical name reported in `info` (e.g. `cp1252`, `shift_jis`).
    pub name: String,
    decode: Decoder,
}

#[derive(Clone)]
enum Decoder {
    Single(fn(&[u8]) -> String),
    Multi(&'static encoding_rs::Encoding),
}

impl TextEncoding {
    /// Decodes bytes; undefined bytes become U+FFFD instead of failing.
    pub fn decode(&self, bytes: &[u8]) -> String {
        match &self.decode {
            Decoder::Single(f) => f(bytes),
            Decoder::Multi(e) => e.decode_without_bom_handling(bytes).0.into_owned(),
        }
    }

    /// Encodes a password typed as text into the file's code page.
    pub fn encode(&self, s: &str) -> Vec<u8> {
        match &self.decode {
            Decoder::Multi(e) => e.encode(s).0.into_owned(),
            // Single-byte pages: map through the decoder's inverse.
            Decoder::Single(f) => s
                .chars()
                .map(|c| {
                    if (c as u32) < 0x80 {
                        return c as u8;
                    }
                    (0x80u8..=0xFF)
                        .find(|&b| f(&[b]).starts_with(c))
                        .unwrap_or(b'?')
                })
                .collect(),
        }
    }
}

fn single(name: &str, f: fn(&[u8]) -> String) -> TextEncoding {
    TextEncoding {
        name: name.to_string(),
        decode: Decoder::Single(f),
    }
}

fn multi(name: &str, e: &'static encoding_rs::Encoding) -> TextEncoding {
    TextEncoding {
        name: name.to_string(),
        decode: Decoder::Multi(e),
    }
}

macro_rules! yore_page {
    ($name:expr, $cp:expr) => {
        single($name, |b| $cp.decode_lossy(b).into_owned())
    };
}

/// Encoding for a Windows/DOS code page number.
pub fn for_code_page(page: u32) -> Option<TextEncoding> {
    Some(match page {
        437 => yore_page!("cp437", cp::CP437),
        737 => yore_page!("cp737", cp::CP737),
        850 => yore_page!("cp850", cp::CP850),
        852 => yore_page!("cp852", cp::CP852),
        855 => yore_page!("cp855", cp::CP855),
        857 => yore_page!("cp857", cp::CP857),
        860 => yore_page!("cp860", cp::CP860),
        861 => yore_page!("cp861", cp::CP861),
        862 => yore_page!("cp862", cp::CP862),
        863 => yore_page!("cp863", cp::CP863),
        864 => yore_page!("cp864", cp::CP864),
        865 => yore_page!("cp865", cp::CP865),
        866 => yore_page!("cp866", cp::CP866),
        869 => yore_page!("cp869", cp::CP869),
        874 => yore_page!("cp874", cp::CP874),
        1250 => yore_page!("cp1250", cp::CP1250),
        1251 => yore_page!("cp1251", cp::CP1251),
        1252 => yore_page!("cp1252", cp::CP1252),
        1253 => yore_page!("cp1253", cp::CP1253),
        1254 => yore_page!("cp1254", cp::CP1254),
        1255 => yore_page!("cp1255", cp::CP1255),
        1256 => yore_page!("cp1256", cp::CP1256),
        1257 => multi("cp1257", encoding_rs::WINDOWS_1257),
        1258 => multi("cp1258", encoding_rs::WINDOWS_1258),
        932 => multi("cp932", encoding_rs::SHIFT_JIS),
        936 => multi("cp936", encoding_rs::GBK),
        949 => multi("cp949", encoding_rs::EUC_KR),
        950 => multi("cp950", encoding_rs::BIG5),
        10000 => multi("macintosh", encoding_rs::MACINTOSH),
        65001 => multi("utf-8", encoding_rs::UTF_8),
        _ => return None,
    })
}

/// Encoding from a user-supplied name: `cp437`, `437`, `windows-1252`,
/// `shift_jis`, `sjis`, `utf-8`, or any WHATWG label.
pub fn from_name(name: &str) -> Option<TextEncoding> {
    let lower = name.trim().to_ascii_lowercase();
    let digits = lower
        .trim_start_matches("windows-")
        .trim_start_matches("cp")
        .trim_start_matches("ibm")
        .trim_start_matches('-');
    if let Ok(page) = digits.parse::<u32>() {
        return for_code_page(page);
    }
    match lower.as_str() {
        "sjis" | "shift-jis" | "shift_jis" | "ms932" | "windows-31j" => return for_code_page(932),
        "utf8" | "utf-8" => return for_code_page(65001),
        "latin1" | "ansi" => return for_code_page(1252),
        "oem" | "dos" => return for_code_page(437),
        _ => {}
    }
    encoding_rs::Encoding::for_label(lower.as_bytes())
        .map(|e| multi(&e.name().to_ascii_lowercase(), e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(from_name("CP1252").unwrap().name, "cp1252");
        assert_eq!(from_name("windows-1252").unwrap().name, "cp1252");
        assert_eq!(from_name("850").unwrap().name, "cp850");
        assert_eq!(from_name("sjis").unwrap().name, "cp932");
        assert_eq!(from_name("utf-8").unwrap().name, "utf-8");
        assert!(from_name("nope").is_none());
    }

    #[test]
    fn decode_encode() {
        let e = from_name("cp1252").unwrap();
        assert_eq!(e.decode(&[0x80, b'a', 0xE9]), "€aé");
        assert_eq!(e.encode("€aé"), vec![0x80, b'a', 0xE9]);
        let d = from_name("cp850").unwrap();
        assert_eq!(d.decode(&[0x82]), "é");
        let j = from_name("cp932").unwrap();
        assert_eq!(j.decode(&[0x93, 0xfa, 0x96, 0x7b]), "日本");
        assert_eq!(j.encode("日本"), vec![0x93, 0xfa, 0x96, 0x7b]);
    }
}
