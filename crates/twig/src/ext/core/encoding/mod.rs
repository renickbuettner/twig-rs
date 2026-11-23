//! `convert_encoding` (`mb_convert_encoding`) on top of `encoding_rs` (feature `encoding`).
//!
//! Strings are UTF-8 internally, so converting *to* another charset yields bytes that are
//! carried as an [`InvalidUtf8`](crate::value::InvalidUtf8) string when they are not valid
//! UTF-8, and converting *from* a charset decodes the bytes of the input string. Every label
//! `encoding_rs` knows is accepted (UTF-8, ISO-8859-x, Windows-125x, Shift_JIS, EUC-JP,
//! EUC-KR, GBK, GB18030, Big5, UTF-16LE/BE, ...); `ISO-2022-JP` is encoded by a small
//! hand-written encoder because WHATWG defines no encoder for it.

mod iso2022jp;
mod natives;

pub(super) use natives::register;

use crate::charset::Unmappable;
use encoding_rs::Encoding;

/// Looks an encoding up by its `mb_*` / WHATWG label; `None` for unknown names.
pub(crate) fn lookup(label: &str) -> Option<&'static Encoding> {
    Encoding::for_label(label.trim().as_bytes())
}

/// Whether `label` names ISO-2022-JP (decoded by `encoding_rs`, encoded by [`iso2022jp`]).
fn is_iso2022jp(enc: &'static Encoding) -> bool {
    enc == encoding_rs::ISO_2022_JP
}

/// Strict decoding (`iconv`): `None` on malformed input.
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
    let mut buf = [0u8; 4];
    text.chars()
        .all(|ch| ch.is_ascii() || !target.encode(ch.encode_utf8(&mut buf)).2)
}

/// Encodes `text` into `to`; characters it cannot represent become `?`.
pub(crate) fn encode(text: &str, to: &'static Encoding) -> Vec<u8> {
    encode_with(text, to, Unmappable::QuestionMark)
}

/// The text of a character the target cannot represent, per `policy`.
fn unmappable(ch: char, policy: Unmappable) -> Vec<u8> {
    match policy {
        Unmappable::QuestionMark => b"?".to_vec(),
        Unmappable::HtmlReference => format!("&#{};", ch as u32).into_bytes(),
    }
}

/// [`encode`] with an explicit policy for unrepresentable characters.
pub(crate) fn encode_with(text: &str, to: &'static Encoding, policy: Unmappable) -> Vec<u8> {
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
    let mut out = Vec::with_capacity(text.len());
    let mut buf = [0u8; 4];
    for ch in text.chars() {
        let s = ch.encode_utf8(&mut buf);
        let (bytes, _, bad) = to.encode(s);
        if bad {
            out.extend_from_slice(&unmappable(ch, policy));
        } else {
            out.extend_from_slice(&bytes);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_and_round_trips() {
        assert!(lookup("nope").is_none());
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
            let enc = lookup(label).unwrap_or(encoding_rs::UTF_8);
            let bytes = encode(text, enc);
            assert_eq!(decode_strict(&bytes, enc).as_deref(), Some(text), "{label}");
        }
    }

    #[test]
    fn unmappable_characters_become_question_marks() {
        let latin1 = lookup("latin1").unwrap_or(encoding_rs::UTF_8);
        assert_eq!(encode("a愛b", latin1), b"a?b");
    }

    #[test]
    fn strict_helpers_reject_what_iconv_rejects() {
        let latin1 = lookup("latin1").unwrap_or(encoding_rs::UTF_8);
        assert!(can_encode("é", latin1) && !can_encode("愛", latin1));
        assert!(can_encode("愛", encoding_rs::UTF_16LE));
        let jp = lookup("ISO-2022-JP").unwrap_or(encoding_rs::UTF_8);
        assert!(can_encode("愛a", jp) && !can_encode("é", jp));
        assert!(decode_strict(b"\xFF", encoding_rs::UTF_8).is_none());
    }

    #[test]
    fn known_byte_sequences() {
        let gbk = lookup("gbk").unwrap_or(encoding_rs::UTF_8);
        assert_eq!(encode("中", gbk), [0xD6, 0xD0]);
        let big5 = lookup("big5").unwrap_or(encoding_rs::UTF_8);
        assert_eq!(encode("中", big5), [0xA4, 0xA4]);
    }
}
