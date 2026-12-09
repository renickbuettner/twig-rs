//! A minimal ISO-2022-JP encoder (ASCII and JIS X 0208), derived from the EUC-JP tables.

use crate::codec::unmappable;
use encoding_rs::EUC_JP;
use twig_rs::charset::Unmappable;

const TO_ASCII: &[u8] = b"\x1b(B";
const TO_JIS: &[u8] = b"\x1b$B";

/// Encodes `text`; characters outside JIS X 0208 use the selected fallback.
pub(crate) fn encode(text: &str, policy: Unmappable) -> Vec<u8> {
    let mut output = Vec::with_capacity(text.len() * 2);
    let mut jis = false;
    let mut buffer = [0u8; 4];
    for ch in text.chars() {
        if ch.is_ascii() {
            if jis {
                output.extend_from_slice(TO_ASCII);
                jis = false;
            }
            output.push(ch as u8);
            continue;
        }
        let (bytes, _, bad) = EUC_JP.encode(ch.encode_utf8(&mut buffer));
        match (bad, bytes.as_ref()) {
            (false, [a, b]) if *a >= 0xA1 && *b >= 0xA1 => {
                if !jis {
                    output.extend_from_slice(TO_JIS);
                    jis = true;
                }
                output.extend_from_slice(&[a & 0x7F, b & 0x7F]);
            }
            _ => {
                if jis {
                    output.extend_from_slice(TO_ASCII);
                    jis = false;
                }
                output.extend_from_slice(&unmappable(ch, policy));
            }
        }
    }
    if jis {
        output.extend_from_slice(TO_ASCII);
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switches_between_ascii_and_jis() {
        assert_eq!(encode("a", Unmappable::QuestionMark), b"a");
        assert_eq!(
            encode("愛", Unmappable::QuestionMark),
            b"\x1b$B\x30\x26\x1b(B"
        );
        assert_eq!(
            encode("a愛b", Unmappable::QuestionMark),
            b"a\x1b$B\x30\x26\x1b(Bb"
        );
        assert_eq!(encode("é", Unmappable::QuestionMark), b"?");
        assert_eq!(
            encode("愛é", Unmappable::QuestionMark),
            b"\x1b$B\x30\x26\x1b(B?"
        );
    }

    #[test]
    fn html_reference_policy() {
        assert_eq!(encode("é", Unmappable::HtmlReference), b"&#233;");
    }
}
