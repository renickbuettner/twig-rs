//! Charset handling at the engine boundaries (plan risk 5).
//!
//! Parser, interpreter and values only ever see UTF-8. Template sources are decoded when they
//! are loaded ([`decode_source`], BOM sniffing, malformed input is a loader error with the byte
//! offset) and rendered output is encoded to the environment charset at the very end
//! ([`encode_output`]). Characters the target charset cannot represent follow the
//! [`Unmappable`] policy. UTF-16 is accepted for sources that carry a BOM, never as an output
//! charset.

use crate::error::Error;
use encoding_rs::{DecoderResult, Encoding};

/// What to emit for a character the target charset cannot represent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Unmappable {
    /// An HTML numeric character reference such as `&#26085;` (the default: output is HTML).
    #[default]
    HtmlReference,
    /// A literal `?`, like `mb_convert_encoding()`.
    QuestionMark,
}

pub(crate) fn lookup(charset: &str) -> Option<&'static Encoding> {
    crate::ext::core::lookup_encoding(charset)
}

fn unknown(charset: &str) -> Error {
    Error::runtime(format!("The charset \"{charset}\" is not supported."))
}

/// Decodes template bytes: a BOM wins over `charset`; malformed input is a `LoaderError`.
pub fn decode_source(bytes: &[u8], charset: &str, name: &str) -> Result<String, Error> {
    let declared = lookup(charset).ok_or_else(|| unknown(charset))?;
    let (encoding, bom) = Encoding::for_bom(bytes).unwrap_or((declared, 0));
    let body = &bytes[bom..];
    let mut decoder = encoding.new_decoder_without_bom_handling();
    let mut out = String::with_capacity(body.len());
    let mut consumed = 0;
    loop {
        let (result, read) =
            decoder.decode_to_string_without_replacement(&body[consumed..], &mut out, true);
        consumed += read;
        match result {
            DecoderResult::InputEmpty => return Ok(out),
            DecoderResult::OutputFull => out.reserve(body.len().max(16)),
            DecoderResult::Malformed(bad, extra) => {
                let offset = bom + consumed - usize::from(bad) - usize::from(extra);
                return Err(Error::loader(format!(
                    "Template \"{name}\" is not valid {}: malformed input at byte {offset}.",
                    encoding.name()
                )));
            }
        }
    }
}

/// Encodes rendered text to `charset` for `render_bytes()`.
pub fn encode_output(text: &str, charset: &str, policy: Unmappable) -> Result<Vec<u8>, Error> {
    let enc = lookup(charset).ok_or_else(|| unknown(charset))?;
    if enc == encoding_rs::UTF_16LE || enc == encoding_rs::UTF_16BE {
        return Err(Error::runtime(format!(
            "The charset \"{charset}\" cannot be used for output."
        )));
    }
    if enc == encoding_rs::UTF_8 {
        return Ok(text.as_bytes().to_vec());
    }
    Ok(crate::ext::core::encode_text(text, enc, policy))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_with_bom_sniffing() {
        assert_eq!(
            decode_source(b"\xEF\xBB\xBFabc", "UTF-8", "t").unwrap_or_default(),
            "abc"
        );
        assert_eq!(
            decode_source(b"\xFF\xFEa\x00", "GBK", "t").unwrap_or_default(),
            "a"
        );
        assert_eq!(
            decode_source(b"\xD6\xD0\xCE\xC4", "GBK", "t").unwrap_or_default(),
            "中文"
        );
        assert_eq!(
            decode_source(b"\x81\x30\x81\x30", "GB18030", "t").unwrap_or_default(),
            "\u{80}"
        );
    }

    #[test]
    fn malformed_input_reports_the_offset() {
        let e = decode_source(b"ab\xFFcd", "UTF-8", "t.twig")
            .err()
            .map(|e| e.to_string());
        assert_eq!(
            e.as_deref(),
            Some("Template \"t.twig\" is not valid UTF-8: malformed input at byte 2.")
        );
        assert!(decode_source(b"x", "nope", "t").is_err());
    }

    #[test]
    fn encodes_with_the_unmappable_policy() {
        let enc = |t: &str, c: &str, p| encode_output(t, c, p).unwrap_or_default();
        assert_eq!(
            enc("a愛", "UTF-8", Unmappable::HtmlReference),
            "a愛".as_bytes()
        );
        assert_eq!(
            enc("é愛", "ISO-8859-1", Unmappable::HtmlReference),
            b"\xE9&#24859;"
        );
        assert_eq!(enc("é愛", "ISO-8859-1", Unmappable::QuestionMark), b"\xE9?");
        assert_eq!(enc("中", "GB18030", Unmappable::QuestionMark), [0xD6, 0xD0]);
        assert_eq!(enc("😀", "GBK", Unmappable::HtmlReference), b"&#128512;");
        assert_eq!(
            enc("😀", "GB18030", Unmappable::HtmlReference),
            [0x94, 0x39, 0xFC, 0x36]
        );
        assert!(encode_output("a", "UTF-16LE", Unmappable::QuestionMark).is_err());
        assert!(encode_output("a", "nope", Unmappable::QuestionMark).is_err());
    }
}
