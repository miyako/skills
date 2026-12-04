//! Code page handling: language driver IDs (header byte 29) and text decoding.
//!
//! Decoding is delegated to the encodings the `dbase` crate understands
//! (`yore` single-byte code pages, `encoding_rs` for the CJK multi-byte
//! pages and UTF-8), wrapped so that undefined bytes never abort a dump.

use dbase::Encoding as _;
use dbase::encoding::{DynEncoding, EncodingRs, LossyCodePage};
use yore::CodePage as _;
use yore::code_pages as cp;

/// A resolved text encoding.
#[derive(Clone)]
pub struct TextEncoding {
    /// Canonical name reported in `info` (e.g. `cp1252`, `shift_jis`).
    pub name: String,
    /// Code page number, when there is one.
    pub code_page: Option<u32>,
    /// The `dbase` crate's encoding object, when the crate supports this
    /// code page. When it does not, Character columns are decoded here.
    pub inner: Option<DynEncoding>,
    /// Decoder for pages the crate has no encoding object for.
    fallback: Option<fn(&[u8]) -> String>,
}

impl TextEncoding {
    pub fn decode(&self, bytes: &[u8]) -> String {
        if let Some(f) = self.fallback {
            return f(bytes);
        }
        match self.inner.as_ref().map(|e| e.decode(bytes)) {
            Some(Ok(s)) => s.into_owned(),
            // All encodings built here are lossy; this is only a safety net.
            _ => String::from_utf8_lossy(bytes).into_owned(),
        }
    }
}

/// Code page for a dBase / FoxPro language driver ID.
///
/// Sources: the Visual FoxPro "Code Pages Supported by Visual FoxPro" table
/// and the dBase language driver list. 0x00 means "not recorded".
pub fn code_page_for_ldid(ldid: u8) -> Option<u32> {
    Some(match ldid {
        0x01 | 0x09 | 0x0B | 0x0D | 0x0F | 0x11 | 0x15 | 0x18 | 0x19 | 0x1B => 437,
        0x02 | 0x0A | 0x0E | 0x10 | 0x12 | 0x14 | 0x16 | 0x1A | 0x1D | 0x25 | 0x37 => 850,
        0x03 | 0x57 | 0x58 | 0x59 => 1252,
        0x04 => 10000,
        0x08 | 0x17 | 0x66 => 865,
        0x13 | 0x7B => 932,
        0x1C | 0x6C => 863,
        0x1F | 0x22 | 0x23 | 0x40 | 0x64 | 0x87 => 852,
        0x24 => 860,
        0x26 | 0x65 => 866,
        0x4D | 0x7A => 936,
        0x4E | 0x79 => 949,
        0x4F | 0x78 => 950,
        0x50 | 0x7C => 874,
        0x67 => 861,
        0x68 => 895,
        0x69 => 620,
        0x6A | 0x86 => 737,
        0x6B | 0x88 => 857,
        0x7D => 1255,
        0x7E => 1256,
        0x96 => 10007,
        0x97 => 10029,
        0x98 => 10006,
        0xC8 => 1250,
        0xC9 => 1251,
        0xCA => 1254,
        0xCB => 1253,
        0xCC => 1257,
        _ => return None,
    })
}

fn yore(name: &str, page: u32, inner: DynEncoding) -> TextEncoding {
    TextEncoding {
        name: name.to_string(),
        code_page: Some(page),
        inner: Some(inner),
        fallback: None,
    }
}

/// A `yore` code page the `dbase` crate has no encoding object for.
fn own(name: &str, page: u32, f: fn(&[u8]) -> String) -> TextEncoding {
    TextEncoding {
        name: name.to_string(),
        code_page: Some(page),
        inner: None,
        fallback: Some(f),
    }
}

fn ers(enc: &'static encoding_rs::Encoding, page: Option<u32>) -> TextEncoding {
    TextEncoding {
        name: enc.name().to_ascii_lowercase(),
        code_page: page,
        inner: Some(EncodingRs::from(enc).into()),
        fallback: None,
    }
}

/// Encoding for a Windows/DOS code page number, if one is available.
pub fn for_code_page(page: u32) -> Option<TextEncoding> {
    Some(match page {
        437 => yore("cp437", 437, LossyCodePage(cp::CP437).into()),
        737 => own("cp737", 737, |b| cp::CP737.decode_lossy(b).into_owned()),
        850 => yore("cp850", 850, LossyCodePage(cp::CP850).into()),
        852 => yore("cp852", 852, LossyCodePage(cp::CP852).into()),
        855 => own("cp855", 855, |b| cp::CP855.decode_lossy(b).into_owned()),
        857 => own("cp857", 857, |b| cp::CP857.decode_lossy(b).into_owned()),
        860 => own("cp860", 860, |b| cp::CP860.decode_lossy(b).into_owned()),
        861 => yore("cp861", 861, LossyCodePage(cp::CP861).into()),
        862 => own("cp862", 862, |b| cp::CP862.decode_lossy(b).into_owned()),
        863 => own("cp863", 863, |b| cp::CP863.decode_lossy(b).into_owned()),
        864 => own("cp864", 864, |b| cp::CP864.decode_lossy(b).into_owned()),
        865 => yore("cp865", 865, LossyCodePage(cp::CP865).into()),
        866 => yore("cp866", 866, LossyCodePage(cp::CP866).into()),
        869 => own("cp869", 869, |b| cp::CP869.decode_lossy(b).into_owned()),
        874 => yore("cp874", 874, LossyCodePage(cp::CP874).into()),
        1250 => yore("cp1250", 1250, LossyCodePage(cp::CP1250).into()),
        1251 => yore("cp1251", 1251, LossyCodePage(cp::CP1251).into()),
        1252 => yore("cp1252", 1252, LossyCodePage(cp::CP1252).into()),
        1253 => yore("cp1253", 1253, LossyCodePage(cp::CP1253).into()),
        1254 => yore("cp1254", 1254, LossyCodePage(cp::CP1254).into()),
        1255 => yore("cp1255", 1255, LossyCodePage(cp::CP1255).into()),
        1256 => yore("cp1256", 1256, LossyCodePage(cp::CP1256).into()),
        1257 => ers(encoding_rs::WINDOWS_1257, Some(1257)),
        1258 => ers(encoding_rs::WINDOWS_1258, Some(1258)),
        932 => ers(encoding_rs::SHIFT_JIS, Some(932)),
        936 => ers(encoding_rs::GBK, Some(936)),
        949 => ers(encoding_rs::EUC_KR, Some(949)),
        950 => ers(encoding_rs::BIG5, Some(950)),
        10000 => ers(encoding_rs::MACINTOSH, Some(10000)),
        10007 => ers(encoding_rs::X_MAC_CYRILLIC, Some(10007)),
        65001 => ers(encoding_rs::UTF_8, Some(65001)),
        _ => return None,
    })
}

/// Encoding from a user-supplied name: `cp437`, `437`, `windows-1252`,
/// `shift_jis`, `sjis`, `utf-8`, any WHATWG label, ...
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
    encoding_rs::Encoding::for_label(lower.as_bytes()).map(|e| ers(e, None))
}
