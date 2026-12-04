//! Text decoding: the code page recorded in a Paradox 4+ header (or one
//! given with `--encoding`) to UTF-8.
//!
//! Single-byte DOS and Windows pages are decoded with `yore`, the CJK
//! multi-byte pages and UTF-8 with `encoding_rs`. Decoding never fails:
//! undefined bytes become U+FFFD and are counted, so that the caller can
//! warn about them.

use yore::code_pages as cp;

#[derive(Clone, Copy)]
enum Decoder {
    Yore(fn(&[u8]) -> (String, bool)),
    Ers(&'static encoding_rs::Encoding),
}

/// A resolved text encoding.
#[derive(Clone)]
pub struct TextEncoding {
    /// Canonical name reported in `info` (e.g. `cp1252`, `shift_jis`).
    pub name: String,
    /// Code page number, when there is one.
    pub code_page: Option<u32>,
    decoder: Decoder,
}

impl TextEncoding {
    /// Decodes `bytes`; the flag is true when some bytes were not valid in
    /// this encoding (they are replaced with U+FFFD).
    pub fn decode(&self, bytes: &[u8]) -> (String, bool) {
        if bytes.is_ascii() {
            // Every supported page is ASCII-compatible.
            return (String::from_utf8_lossy(bytes).into_owned(), false);
        }
        match self.decoder {
            Decoder::Yore(f) => f(bytes),
            Decoder::Ers(enc) => {
                let (s, bad) = enc.decode_without_bom_handling(bytes);
                (s.into_owned(), bad)
            }
        }
    }
}

macro_rules! yore_page {
    ($name:expr, $num:expr, $page:expr) => {
        TextEncoding {
            name: $name.to_string(),
            code_page: Some($num),
            decoder: Decoder::Yore(|b| match yore::CodePage::decode(&$page, b) {
                Ok(s) => (s.into_owned(), false),
                Err(_) => (yore::CodePage::decode_lossy(&$page, b).into_owned(), true),
            }),
        }
    };
}

macro_rules! ers_page {
    ($enc:expr, $num:expr) => {
        TextEncoding {
            name: $enc.name().to_ascii_lowercase(),
            code_page: $num,
            decoder: Decoder::Ers($enc),
        }
    };
}

/// Encoding for a Windows/DOS code page number, if one is available.
pub fn for_code_page(page: u32) -> Option<TextEncoding> {
    Some(match page {
        437 => yore_page!("cp437", 437, cp::CP437),
        737 => yore_page!("cp737", 737, cp::CP737),
        850 => yore_page!("cp850", 850, cp::CP850),
        852 => yore_page!("cp852", 852, cp::CP852),
        855 => yore_page!("cp855", 855, cp::CP855),
        857 => yore_page!("cp857", 857, cp::CP857),
        860 => yore_page!("cp860", 860, cp::CP860),
        861 => yore_page!("cp861", 861, cp::CP861),
        862 => yore_page!("cp862", 862, cp::CP862),
        863 => yore_page!("cp863", 863, cp::CP863),
        864 => yore_page!("cp864", 864, cp::CP864),
        865 => yore_page!("cp865", 865, cp::CP865),
        866 => yore_page!("cp866", 866, cp::CP866),
        869 => yore_page!("cp869", 869, cp::CP869),
        874 => yore_page!("cp874", 874, cp::CP874),
        1250 => yore_page!("cp1250", 1250, cp::CP1250),
        1251 => yore_page!("cp1251", 1251, cp::CP1251),
        1252 => yore_page!("cp1252", 1252, cp::CP1252),
        1253 => yore_page!("cp1253", 1253, cp::CP1253),
        1254 => yore_page!("cp1254", 1254, cp::CP1254),
        1255 => yore_page!("cp1255", 1255, cp::CP1255),
        1256 => yore_page!("cp1256", 1256, cp::CP1256),
        1257 => ers_page!(encoding_rs::WINDOWS_1257, Some(1257)),
        1258 => ers_page!(encoding_rs::WINDOWS_1258, Some(1258)),
        // encoding_rs's Shift_JIS is the WHATWG one, i.e. Windows-31J / CP932
        // (NEC and IBM extensions included), which is what Japanese BDE and
        // Paradox for Windows tables contain.
        932 => ers_page!(encoding_rs::SHIFT_JIS, Some(932)),
        936 => ers_page!(encoding_rs::GBK, Some(936)),
        949 => ers_page!(encoding_rs::EUC_KR, Some(949)),
        950 => ers_page!(encoding_rs::BIG5, Some(950)),
        10000 => ers_page!(encoding_rs::MACINTOSH, Some(10000)),
        65001 => ers_page!(encoding_rs::UTF_8, Some(65001)),
        _ => return None,
    })
}

/// Encoding from a user-supplied name: `cp437`, `437`, `windows-1252`,
/// `shift_jis`, `sjis`, `cp932`, `utf-8`, any WHATWG label, ...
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
    let enc = encoding_rs::Encoding::for_label(lower.as_bytes())?;
    if enc == encoding_rs::REPLACEMENT
        || enc == encoding_rs::UTF_16LE
        || enc == encoding_rs::UTF_16BE
    {
        return None;
    }
    // Prefer the code-page entry (and its name) when the label has one.
    let page = match enc.name() {
        "Shift_JIS" => Some(932),
        "GBK" => Some(936),
        "Big5" => Some(950),
        "EUC-KR" => Some(949),
        "IBM866" => Some(866),
        "UTF-8" => Some(65001),
        "macintosh" => Some(10000),
        n => n.strip_prefix("windows-").and_then(|d| d.parse().ok()),
    };
    if let Some(e) = page.and_then(for_code_page) {
        return Some(e);
    }
    Some(TextEncoding {
        name: enc.name().to_ascii_lowercase(),
        code_page: None,
        decoder: Decoder::Ers(enc),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(from_name("CP932").unwrap().code_page, Some(932));
        assert_eq!(from_name("windows-31j").unwrap().code_page, Some(932));
        assert_eq!(from_name("ibm866").unwrap().code_page, Some(866));
        assert_eq!(from_name("1252").unwrap().name, "cp1252");
        assert_eq!(from_name("euc-jp").unwrap().name, "euc-jp");
        assert!(from_name("nonsense").is_none());
    }

    #[test]
    fn decoding() {
        let sjis = for_code_page(932).unwrap();
        assert_eq!(
            sjis.decode(b"\x93\xfa\x96\x7b"),
            ("日本".to_string(), false)
        );
        // NEC row 13 (circled digit one) exists in CP932 but not in JIS X 0208.
        assert_eq!(sjis.decode(b"\x87\x40"), ("①".to_string(), false));
        assert!(sjis.decode(b"\x93").1);
        let dos = for_code_page(866).unwrap();
        assert_eq!(dos.decode(b"\x8f\xe0\xa8").0, "При");
        let ansi = for_code_page(1252).unwrap();
        assert_eq!(ansi.decode(b"W\xe4hrung").0, "Währung");
    }
}
