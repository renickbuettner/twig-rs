use crate::iso2022jp;
use encoding_rs::{DecoderResult, Encoding};
use twig_rs::Error;
use twig_rs::charset::{CharsetCodec, Unmappable};

/// The `encoding_rs` implementation registered by [`EncodingExtension`](crate::EncodingExtension).
pub(crate) struct EncodingCodec;

/// Looks up a WHATWG encoding label after trimming surrounding whitespace.
pub fn lookup_encoding(label: &str) -> Option<&'static Encoding> {
    Encoding::for_label(label.trim().as_bytes())
}

fn is_iso2022jp(encoding: &'static Encoding) -> bool {
    encoding == encoding_rs::ISO_2022_JP
}

/// Strict decoding (`iconv`): `None` when the source bytes are malformed.
pub(crate) fn decode_strict(bytes: &[u8], from: &'static Encoding) -> Option<String> {
    from.decode_without_bom_handling_and_without_replacement(bytes)
        .map(std::borrow::Cow::into_owned)
}

/// Whether every character of `text` exists in `to` (`iconv` fails on the first that does not).
pub(crate) fn can_encode(text: &str, to: &'static Encoding) -> bool {
    if to == encoding_rs::UTF_16LE || to == encoding_rs::UTF_16BE || to == encoding_rs::UTF_8 {
        return true;
    }
    let target = if is_iso2022jp(to) {
        encoding_rs::EUC_JP
    } else {
        to
    };
    let mut buffer = [0u8; 4];
    text.chars()
        .all(|ch| ch.is_ascii() || !target.encode(ch.encode_utf8(&mut buffer)).2)
}

pub(crate) fn unmappable(ch: char, policy: Unmappable) -> Vec<u8> {
    match policy {
        Unmappable::QuestionMark => b"?".to_vec(),
        Unmappable::HtmlReference => format!("&#{};", ch as u32).into_bytes(),
    }
}

/// Encodes `text` into `to`, applying `policy` to unrepresentable characters.
pub fn encode_text(text: &str, to: &'static Encoding, policy: Unmappable) -> Vec<u8> {
    if is_iso2022jp(to) {
        return iso2022jp::encode(text, policy);
    }
    if to == encoding_rs::UTF_16LE || to == encoding_rs::UTF_16BE {
        let units = text.encode_utf16();
        return if to == encoding_rs::UTF_16LE {
            units.flat_map(u16::to_le_bytes).collect()
        } else {
            units.flat_map(u16::to_be_bytes).collect()
        };
    }
    let mut output = Vec::with_capacity(text.len());
    let mut buffer = [0u8; 4];
    for ch in text.chars() {
        let encoded = ch.encode_utf8(&mut buffer);
        let (bytes, _, bad) = to.encode(encoded);
        if bad {
            output.extend_from_slice(&unmappable(ch, policy));
        } else {
            output.extend_from_slice(&bytes);
        }
    }
    output
}

fn unknown(charset: &str) -> Error {
    Error::runtime(format!("The charset \"{charset}\" is not supported."))
}

impl CharsetCodec for EncodingCodec {
    fn is_utf8(&self, charset: &str) -> bool {
        lookup_encoding(charset).is_some_and(|encoding| encoding == encoding_rs::UTF_8)
    }

    fn decode_source(&self, bytes: &[u8], charset: &str, name: &str) -> Result<String, Error> {
        let declared = lookup_encoding(charset).ok_or_else(|| unknown(charset))?;
        let (encoding, bom) = Encoding::for_bom(bytes).unwrap_or((declared, 0));
        let body = &bytes[bom..];
        let mut decoder = encoding.new_decoder_without_bom_handling();
        let mut output = String::with_capacity(body.len());
        let mut consumed = 0;
        loop {
            let (result, read) =
                decoder.decode_to_string_without_replacement(&body[consumed..], &mut output, true);
            consumed += read;
            match result {
                DecoderResult::InputEmpty => return Ok(output),
                DecoderResult::OutputFull => output.reserve(body.len().max(16)),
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

    fn encode_output(
        &self,
        text: &str,
        charset: &str,
        policy: Unmappable,
    ) -> Result<Vec<u8>, Error> {
        let encoding = lookup_encoding(charset).ok_or_else(|| unknown(charset))?;
        if encoding == encoding_rs::UTF_16LE || encoding == encoding_rs::UTF_16BE {
            return Err(Error::runtime(format!(
                "The charset \"{charset}\" cannot be used for output."
            )));
        }
        if encoding == encoding_rs::UTF_8 {
            return Ok(text.as_bytes().to_vec());
        }
        Ok(encode_text(text, encoding, policy))
    }

    fn decode_for_escape(&self, bytes: &[u8], charset: &str) -> Option<String> {
        let encoding = lookup_encoding(charset)?;
        if encoding == encoding_rs::UTF_8 {
            return None;
        }
        Some(encoding.decode_without_bom_handling(bytes).0.into_owned())
    }

    fn encode_for_escape(&self, text: &str, charset: &str) -> Option<String> {
        let encoding = lookup_encoding(charset)?;
        if encoding == encoding_rs::UTF_8 {
            return None;
        }
        String::from_utf8(encode_text(text, encoding, Unmappable::QuestionMark)).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encoding_labels_round_trip_representative_text() {
        assert!(lookup_encoding("nope").is_none());
        for (label, text) in [
            ("ISO-8859-1", "café"),
            ("Windows-1252", "€uro"),
            ("Shift_JIS", "愛している"),
            ("EUC-JP", "日本語"),
            ("GBK", "中文"),
            ("GB18030", "中文😀"),
            ("Big5", "繁體"),
            ("EUC-KR", "한국어"),
            ("UTF-16LE", "a😀"),
            ("UTF-16BE", "a😀"),
            ("ISO-2022-JP", "愛していますか？abc"),
        ] {
            let encoding = lookup_encoding(label).unwrap_or(encoding_rs::UTF_8);
            let bytes = encode_text(text, encoding, Unmappable::QuestionMark);
            assert_eq!(
                decode_strict(&bytes, encoding).as_deref(),
                Some(text),
                "{label}"
            );
        }
    }

    #[test]
    fn unmappable_and_strict_conversion_match_iconv_behavior() {
        let latin1 = lookup_encoding("latin1").unwrap_or(encoding_rs::UTF_8);
        assert_eq!(
            encode_text("a愛b", latin1, Unmappable::QuestionMark),
            b"a?b"
        );
        assert_eq!(
            encode_text("é愛", latin1, Unmappable::HtmlReference),
            b"\xE9&#24859;"
        );
        assert!(can_encode("é", latin1) && !can_encode("愛", latin1));
        assert!(can_encode("愛", encoding_rs::UTF_16LE));
        let jp = lookup_encoding("ISO-2022-JP").unwrap_or(encoding_rs::UTF_8);
        assert!(can_encode("愛a", jp) && !can_encode("é", jp));
        assert!(decode_strict(b"\xFF", encoding_rs::UTF_8).is_none());
    }

    #[test]
    fn known_gbk_big5_and_gb18030_byte_sequences() {
        let gbk = lookup_encoding("gbk").unwrap_or(encoding_rs::UTF_8);
        assert_eq!(
            encode_text("中", gbk, Unmappable::QuestionMark),
            [0xD6, 0xD0]
        );
        let big5 = lookup_encoding("big5").unwrap_or(encoding_rs::UTF_8);
        assert_eq!(
            encode_text("中", big5, Unmappable::QuestionMark),
            [0xA4, 0xA4]
        );
        let gb18030 = lookup_encoding("GB18030").unwrap_or(encoding_rs::UTF_8);
        assert_eq!(
            encode_text("😀", gb18030, Unmappable::QuestionMark),
            [0x94, 0x39, 0xFC, 0x36]
        );
    }
}
