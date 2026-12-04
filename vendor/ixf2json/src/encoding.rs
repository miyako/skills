//! Character decoding: IBM code-page identifiers (CPGIDs, as recorded in
//! IXFHSBCP/IXFHDBCP and IXFCSBCP/IXFCDBCP) to UTF-8.
//!
//! PC/IXF records a single-byte and a double-byte code page per column.
//! Character columns (CHAR, VARCHAR, LONG VARCHAR, CLOB) hold SBCS or
//! mixed SBCS/DBCS data; graphic columns (GRAPHIC, VARGRAPHIC, LONG
//! VARGRAPHIC, DBCLOB) hold pure DBCS data in the double-byte code page.
//! A character column with both code pages 0 is FOR BIT DATA: binary.
//!
//! Unknown code pages are never guessed (in particular, never taken for
//! UTF-8): the value is kept as raw bytes and reported, and `--encoding`
//! / `--graphic-encoding` can name the right one. Decoding itself never
//! fails: invalid bytes become U+FFFD and are flagged so the caller can
//! keep the raw bytes and warn.

use yore::code_pages as cp;

#[derive(Clone, Copy)]
enum Decoder {
    Yore(fn(&[u8]) -> (String, bool)),
    Ers(&'static encoding_rs::Encoding),
    /// ISO 8859-1 (CPGID 819): every byte is the code point of the same value.
    Latin1,
    /// US-ASCII (CPGID 367): bytes above 0x7F are invalid.
    Ascii,
}

/// A resolved text encoding.
#[derive(Clone)]
pub struct TextEncoding {
    /// Name reported in `info` / `schema` (e.g. `utf-8`, `cp1252`, `shift_jis`).
    pub name: String,
    decoder: Decoder,
}

impl TextEncoding {
    /// Decodes `bytes`; the flag is true when some bytes were not valid in
    /// this encoding (they are replaced with U+FFFD).
    pub fn decode(&self, bytes: &[u8]) -> (String, bool) {
        let ascii_compatible = !matches!(self.decoder, Decoder::Ers(e) if e == encoding_rs::UTF_16BE || e == encoding_rs::UTF_16LE);
        if ascii_compatible && bytes.is_ascii() {
            return (String::from_utf8_lossy(bytes).into_owned(), false);
        }
        match self.decoder {
            Decoder::Yore(f) => f(bytes),
            Decoder::Ers(enc) => {
                let (s, bad) = enc.decode_without_bom_handling(bytes);
                (s.into_owned(), bad)
            }
            Decoder::Latin1 => (bytes.iter().map(|&b| b as char).collect(), false),
            Decoder::Ascii => {
                let bad = !bytes.is_ascii();
                (
                    bytes
                        .iter()
                        .map(|&b| if b < 0x80 { b as char } else { '\u{FFFD}' })
                        .collect(),
                    bad,
                )
            }
        }
    }
}

macro_rules! yore_page {
    ($name:expr, $page:expr) => {
        TextEncoding {
            name: $name.to_string(),
            decoder: Decoder::Yore(|b| match yore::CodePage::decode(&$page, b) {
                Ok(s) => (s.into_owned(), false),
                Err(_) => (yore::CodePage::decode_lossy(&$page, b).into_owned(), true),
            }),
        }
    };
}

fn ers(enc: &'static encoding_rs::Encoding) -> TextEncoding {
    TextEncoding {
        name: enc.name().to_ascii_lowercase(),
        decoder: Decoder::Ers(enc),
    }
}

/// A single-byte (or ASCII-based multi-byte) code page by CPGID.
fn single_or_mixed(page: u32) -> Option<TextEncoding> {
    use encoding_rs::{
        BIG5, EUC_JP, EUC_KR, GB18030, GBK, IBM866, ISO_8859_2, ISO_8859_3, ISO_8859_4, ISO_8859_5,
        ISO_8859_6, ISO_8859_7, ISO_8859_8, ISO_8859_15, KOI8_R, KOI8_U, MACINTOSH, SHIFT_JIS,
        UTF_8, WINDOWS_874, WINDOWS_1254, WINDOWS_1257, WINDOWS_1258,
    };
    Some(match page {
        // Unicode
        1208 | 1209 | 65001 => ers(UTF_8),
        // Latin / ISO 8859
        367 => TextEncoding {
            name: "us-ascii".into(),
            decoder: Decoder::Ascii,
        },
        819 => TextEncoding {
            name: "iso-8859-1".into(),
            decoder: Decoder::Latin1,
        },
        912 => ers(ISO_8859_2),
        913 => ers(ISO_8859_3),
        914 => ers(ISO_8859_4),
        915 => ers(ISO_8859_5),
        1089 => ers(ISO_8859_6),
        813 | 4909 => ers(ISO_8859_7),
        916 => ers(ISO_8859_8),
        920 => ers(WINDOWS_1254), // ISO 8859-9 (WHATWG maps it to windows-1254)
        923 => ers(ISO_8859_15),
        878 => ers(KOI8_R),
        1168 => ers(KOI8_U),
        1275 => ers(MACINTOSH),
        // DOS
        437 => yore_page!("cp437", cp::CP437),
        737 => yore_page!("cp737", cp::CP737),
        850 | 858 => yore_page!("cp850", cp::CP850),
        852 => yore_page!("cp852", cp::CP852),
        855 => yore_page!("cp855", cp::CP855),
        857 => yore_page!("cp857", cp::CP857),
        860 => yore_page!("cp860", cp::CP860),
        861 => yore_page!("cp861", cp::CP861),
        862 => yore_page!("cp862", cp::CP862),
        863 => yore_page!("cp863", cp::CP863),
        864 => yore_page!("cp864", cp::CP864),
        865 => yore_page!("cp865", cp::CP865),
        866 => ers(IBM866),
        869 => yore_page!("cp869", cp::CP869),
        874 | 9066 => ers(WINDOWS_874),
        // Windows (53xx are the euro-updated CPGIDs of the same pages)
        1250 | 5346 => yore_page!("cp1250", cp::CP1250),
        1251 | 5347 => yore_page!("cp1251", cp::CP1251),
        1252 | 5348 => yore_page!("cp1252", cp::CP1252),
        1253 | 5349 => yore_page!("cp1253", cp::CP1253),
        1254 | 5350 => yore_page!("cp1254", cp::CP1254),
        1255 | 5351 => yore_page!("cp1255", cp::CP1255),
        1256 | 5352 => yore_page!("cp1256", cp::CP1256),
        1257 | 5353 => ers(WINDOWS_1257),
        1258 | 5354 => ers(WINDOWS_1258),
        // Japanese: IBM-943 / IBM-932 / Windows-31J (encoding_rs's Shift_JIS
        // is the WHATWG one, i.e. Windows-31J with the NEC and IBM
        // extensions), and EUC-JP (IBM-954 / IBM-5050)
        932 | 942 | 943 | 1041 | 897 => ers(SHIFT_JIS),
        954 | 5050 | 33722 => ers(EUC_JP),
        // Korean: IBM-949 / 1363 (UHC is a superset), IBM-970 (EUC-KR)
        949 | 1363 | 970 | 1088 => ers(EUC_KR),
        // Simplified Chinese: IBM-1386 (GBK), IBM-1381, IBM-1383 (GB2312), GB18030
        1386 | 1381 | 1383 | 936 | 1115 => ers(GBK),
        1392 | 5488 => ers(GB18030),
        // Traditional Chinese: IBM-950 / 1370 (Big5)
        950 | 1370 | 1114 => ers(BIG5),
        _ => return None,
    })
}

/// Encoding of character data (CHAR, VARCHAR, LONG VARCHAR, CLOB) from the
/// column's code pages. `Ok(None)` means FOR BIT DATA (both 0).
pub fn for_character(sbcp: u32, dbcp: u32) -> Result<Option<TextEncoding>, String> {
    if sbcp == 0 && dbcp == 0 {
        return Ok(None);
    }
    // Mixed data is described by its single-byte component plus a DBCS
    // component; the pair names the mixed code page.
    let mixed = match (sbcp, dbcp) {
        (_, 0) => None,
        (1208 | 1209, _) => Some(1208),
        (897 | 1041 | 932 | 942 | 943, 301 | 941) => Some(943),
        (895 | 954 | 5050, 952 | 953) => Some(954),
        (1088 | 1126 | 949, 951 | 1362) => Some(949),
        (367 | 970, 971) => Some(970),
        (1114, 947) => Some(950),
        (1114 | 1115 | 1386, 1380 | 1385) => Some(1386),
        (367 | 1383, 1382) => Some(1383),
        _ => None,
    };
    let page = mixed.unwrap_or(if sbcp != 0 { sbcp } else { dbcp });
    single_or_mixed(page)
        .map(Some)
        .ok_or_else(|| format!("unsupported code page {sbcp}/{dbcp}"))
}

/// Encoding of graphic data (GRAPHIC, VARGRAPHIC, LONG VARGRAPHIC, DBCLOB)
/// from the column's double-byte code page.
pub fn for_graphic(dbcp: u32) -> Result<TextEncoding, String> {
    use encoding_rs::{BIG5, EUC_JP, EUC_KR, GBK, SHIFT_JIS, UTF_16BE, UTF_16LE};
    Ok(match dbcp {
        // UCS-2 / UTF-16, big-endian in IBM's definition of CPGID 1200/13488
        1200 | 1201 | 13488 | 17584 => ers(UTF_16BE),
        1202 | 1203 => ers(UTF_16LE),
        // Pure DBCS pages: their byte pairs are the double-byte part of
        // the corresponding mixed page, so the mixed decoder reads them.
        301 | 941 => ers(SHIFT_JIS),
        952 | 953 => ers(EUC_JP),
        951 | 1362 | 971 => ers(EUC_KR),
        947 => ers(BIG5),
        1380 | 1382 | 1385 => ers(GBK),
        other => return Err(format!("unsupported double-byte code page {other}")),
    })
}

/// Encoding from a user-supplied name: `cp943`, `943`, `ibm-1208`,
/// `utf-8`, `shift_jis`, `utf-16be`, any WHATWG label.
pub fn from_name(name: &str) -> Option<TextEncoding> {
    let lower = name.trim().to_ascii_lowercase();
    let digits = lower
        .trim_start_matches("windows-")
        .trim_start_matches("cp")
        .trim_start_matches("ibm")
        .trim_start_matches(['-', '_']);
    if let Ok(page) = digits.parse::<u32>() {
        return single_or_mixed(page).or_else(|| for_graphic(page).ok());
    }
    match lower.as_str() {
        "sjis" | "shift-jis" | "shift_jis" | "ms932" | "windows-31j" => {
            return single_or_mixed(943);
        }
        "utf8" | "utf-8" => return single_or_mixed(1208),
        "utf-16" | "utf16" | "ucs-2" | "ucs2" | "utf-16be" => return for_graphic(1200).ok(),
        "utf-16le" => return for_graphic(1202).ok(),
        "latin1" | "iso-8859-1" => return single_or_mixed(819),
        _ => {}
    }
    let enc = encoding_rs::Encoding::for_label(lower.as_bytes())?;
    if enc == encoding_rs::REPLACEMENT {
        return None;
    }
    Some(ers(enc))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_pages() {
        assert!(for_character(0, 0).unwrap().is_none());
        assert_eq!(for_character(1208, 1200).unwrap().unwrap().name, "utf-8");
        assert_eq!(for_character(1252, 0).unwrap().unwrap().name, "cp1252");
        assert_eq!(for_character(943, 941).unwrap().unwrap().name, "shift_jis");
        assert_eq!(for_character(897, 301).unwrap().unwrap().name, "shift_jis");
        assert_eq!(for_character(954, 0).unwrap().unwrap().name, "euc-jp");
        assert!(for_character(37, 0).is_err()); // EBCDIC: not guessed
        assert_eq!(for_graphic(1200).unwrap().name, "utf-16be");
        assert!(for_graphic(300).is_err());
    }

    #[test]
    fn decoding() {
        let sjis = for_character(943, 941).unwrap().unwrap();
        assert_eq!(
            sjis.decode(b"\x93\xfa\x96\x7b"),
            ("日本".to_string(), false)
        );
        assert_eq!(sjis.decode(b"\x87\x40"), ("①".to_string(), false));
        assert!(sjis.decode(b"\x93").1);
        let g = for_graphic(1200).unwrap();
        assert_eq!(g.decode(&[0x65, 0xe5, 0x67, 0x2c]).0, "日本");
        assert_eq!(g.decode(&[0x00, 0x41]).0, "A");
        let l1 = for_character(819, 0).unwrap().unwrap();
        assert_eq!(l1.decode(b"W\xe4hrung").0, "Währung");
        assert_eq!(l1.decode(b"\x80").0, "\u{80}");
        let ascii = for_character(367, 0).unwrap().unwrap();
        assert!(ascii.decode(b"a\xe4").1);
    }

    #[test]
    fn names() {
        assert_eq!(from_name("IBM-943").unwrap().name, "shift_jis");
        assert_eq!(from_name("1208").unwrap().name, "utf-8");
        assert_eq!(from_name("cp1252").unwrap().name, "cp1252");
        assert_eq!(from_name("euc-jp").unwrap().name, "euc-jp");
        assert_eq!(from_name("utf-16be").unwrap().name, "utf-16be");
        assert!(from_name("nonsense").is_none());
    }
}
