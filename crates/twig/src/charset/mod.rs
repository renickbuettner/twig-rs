//! Charset handling at engine boundaries.
//!
//! Template sources are decoded when loaded and rendered text is encoded at the output boundary.
//! `twig-rs` includes UTF-8 support; an optional codec crate can provide additional charsets.

use crate::error::Error;
use crate::sync::MaybeSendSync;
use std::sync::Arc;
#[cfg(not(all(target_arch = "wasm32", not(target_feature = "atomics"))))]
use std::sync::RwLock;

/// What to emit for a character the target charset cannot represent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Unmappable {
    /// An HTML numeric character reference such as `&#26085;` (the default: output is HTML).
    #[default]
    HtmlReference,
    /// A literal `?`, like `mb_convert_encoding()`.
    QuestionMark,
}

/// Converts template and output text at the charset boundaries.
pub trait CharsetCodec: MaybeSendSync {
    /// Whether `charset` identifies UTF-8.
    fn is_utf8(&self, charset: &str) -> bool;

    /// Decodes template bytes; a BOM may override `charset`.
    fn decode_source(&self, bytes: &[u8], charset: &str, name: &str) -> Result<String, Error>;

    /// Encodes rendered text to `charset`.
    fn encode_output(
        &self,
        text: &str,
        charset: &str,
        policy: Unmappable,
    ) -> Result<Vec<u8>, Error>;

    /// Decodes bytes for a charset-aware escaper; UTF-8 and unknown labels return `None`.
    fn decode_for_escape(&self, bytes: &[u8], charset: &str) -> Option<String>;

    /// Re-encodes an escaped result; UTF-8 returns `None`.
    fn encode_for_escape(&self, text: &str, charset: &str) -> Option<String>;
}

#[cfg(not(all(target_arch = "wasm32", not(target_feature = "atomics"))))]
static CODEC: RwLock<Option<Arc<dyn CharsetCodec>>> = RwLock::new(None);

// Single-threaded wasm has no `Send + Sync` bound on `CharsetCodec`, so keep its codec local.
#[cfg(all(target_arch = "wasm32", not(target_feature = "atomics")))]
std::thread_local! {
    static CODEC: std::cell::RefCell<Option<Arc<dyn CharsetCodec>>> =
        std::cell::RefCell::new(None);
}

/// Registers or replaces the active charset codec.
///
/// The codec is process-wide (per thread on single-threaded wasm): every `Environment` uses the
/// codec registered last, including environments created earlier.
pub fn set_codec(codec: Arc<dyn CharsetCodec>) {
    #[cfg(not(all(target_arch = "wasm32", not(target_feature = "atomics"))))]
    match CODEC.write() {
        Ok(mut slot) => *slot = Some(codec),
        Err(poisoned) => *poisoned.into_inner() = Some(codec),
    }

    #[cfg(all(target_arch = "wasm32", not(target_feature = "atomics")))]
    CODEC.with(|slot| *slot.borrow_mut() = Some(codec));
}

fn registered_codec() -> Option<Arc<dyn CharsetCodec>> {
    #[cfg(not(all(target_arch = "wasm32", not(target_feature = "atomics"))))]
    return match CODEC.read() {
        Ok(slot) => slot.clone(),
        Err(poisoned) => poisoned.into_inner().clone(),
    };

    #[cfg(all(target_arch = "wasm32", not(target_feature = "atomics")))]
    CODEC.with(|slot| slot.borrow().clone())
}

fn is_utf8(charset: &str) -> bool {
    charset.eq_ignore_ascii_case("utf-8") || charset.eq_ignore_ascii_case("utf8")
}

fn unknown(charset: &str) -> Error {
    Error::runtime(format!("The charset \"{charset}\" is not supported."))
}

/// Decodes template bytes: a BOM wins over `charset`; malformed UTF-8 is a `LoaderError`.
pub fn decode_source(bytes: &[u8], charset: &str, name: &str) -> Result<String, Error> {
    if let Some(codec) = registered_codec() {
        return codec.decode_source(bytes, charset, name);
    }
    if !is_utf8(charset) {
        return Err(unknown(charset));
    }
    let body = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    std::str::from_utf8(body)
        .map(str::to_owned)
        .map_err(|error| {
            Error::loader(format!(
                "Template \"{name}\" is not valid UTF-8: malformed input at byte {}.",
                error.valid_up_to()
            ))
        })
}

/// Encodes rendered text to `charset` for `render_bytes()`.
pub fn encode_output(text: &str, charset: &str, policy: Unmappable) -> Result<Vec<u8>, Error> {
    if let Some(codec) = registered_codec() {
        return codec.encode_output(text, charset, policy);
    }
    if !is_utf8(charset) {
        return Err(unknown(charset));
    }
    Ok(text.as_bytes().to_vec())
}

/// Encodes rendered text to `charset`, reusing its allocation when UTF-8 is used.
pub fn encode_output_owned(
    text: String,
    charset: &str,
    policy: Unmappable,
) -> Result<Vec<u8>, Error> {
    if let Some(codec) = registered_codec() {
        if codec.is_utf8(charset) {
            return Ok(text.into_bytes());
        }
        return codec.encode_output(&text, charset, policy);
    }
    if !is_utf8(charset) {
        return Err(unknown(charset));
    }
    Ok(text.into_bytes())
}

pub(crate) fn decode_for_escape(bytes: &[u8], charset: &str) -> Option<String> {
    // UTF-8 needs no conversion: skip the registry lock on the common path.
    if is_utf8(charset) {
        return None;
    }
    if let Some(codec) = registered_codec() {
        return codec.decode_for_escape(bytes, charset);
    }
    None
}

pub(crate) fn encode_for_escape(text: &str, charset: &str) -> Option<String> {
    if let Some(codec) = registered_codec() {
        return codec.encode_for_escape(text, charset);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf8_fallback_decodes_bom_and_rejects_malformed_input() {
        assert_eq!(
            decode_source(b"\xEF\xBB\xBFabc", "utf8", "t")
                .ok()
                .as_deref(),
            Some("abc")
        );
        let error = decode_source(b"ab\xFFcd", "UTF-8", "t.twig")
            .err()
            .map(|error| error.to_string());
        assert_eq!(
            error.as_deref(),
            Some("Template \"t.twig\" is not valid UTF-8: malformed input at byte 2.")
        );
    }

    #[test]
    fn utf8_fallback_encodes_and_rejects_other_charsets() {
        assert_eq!(
            encode_output("é", "UTF-8", Unmappable::HtmlReference).ok(),
            Some("é".as_bytes().to_vec())
        );
        assert!(encode_output("é", "GBK", Unmappable::QuestionMark).is_err());
        assert!(decode_source(b"x", "GBK", "t").is_err());
    }
}
