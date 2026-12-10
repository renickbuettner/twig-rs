//! Optional WHATWG charset support for `twig-rs`.
//!
//! Add [`EncodingExtension`] to an environment to register the `convert_encoding` filter and
//! provide non-UTF-8 support to `BytesLoader`, `render_bytes()`, and charset-aware escaping.
#![warn(missing_docs)]

mod codec;
mod iso2022jp;
mod natives;

/// Encodes UTF-8 text with a WHATWG encoding, substituting unrepresentable characters per policy.
pub use codec::encode_text;
/// Looks up a WHATWG encoding label after trimming surrounding whitespace.
pub use codec::lookup_encoding;

use std::sync::Arc;
use twig_rs::env::{Extension, Filter};
use twig_rs::runtime::Natives;

/// The extension providing WHATWG charset conversion and the `convert_encoding` filter.
#[derive(Debug, Clone, Copy)]
pub struct EncodingExtension;

impl EncodingExtension {
    /// Returns an extension that provides WHATWG charset support to its environment.
    pub fn new() -> Self {
        Self
    }
}

impl Default for EncodingExtension {
    fn default() -> Self {
        Self::new()
    }
}

impl Extension for EncodingExtension {
    fn name(&self) -> &str {
        "Twig\\Extension\\EncodingExtension"
    }

    fn filters(&self) -> Vec<Filter> {
        vec![Filter::new("convert_encoding")]
    }
    fn charset_codec(&self) -> Option<Arc<dyn twig_rs::charset::CharsetCodec>> {
        Some(codec())
    }

    fn register_natives(&self, natives: &mut Natives) {
        natives::register(natives);
    }
}

/// Returns the WHATWG charset codec for an environment or byte loader.
pub fn codec() -> Arc<dyn twig_rs::charset::CharsetCodec> {
    Arc::new(codec::EncodingCodec)
}
#[cfg(test)]
mod tests {
    use super::*;
    use twig_rs::charset::{CharsetCodec, Unmappable};
    use twig_rs::env::EnvironmentOptions;
    use twig_rs::loader::{ArrayLoader, BytesLoader};
    use twig_rs::{Array, Environment, Value};

    fn environment(template: &str) -> Environment {
        let mut environment = Environment::new();
        environment.set_loader(ArrayLoader::with_templates([("index.twig", template)]));
        assert!(environment.add_extension(EncodingExtension::new()).is_ok());
        environment
    }

    fn rendered(environment: &Environment) -> String {
        environment
            .render("index.twig", Array::new())
            .unwrap_or_else(|error| error.to_string())
    }

    #[test]
    fn convert_encoding_round_trips_and_reports_bad_labels() {
        let env = environment(
            "{{ 'ä中'|convert_encoding('GB18030', 'UTF-8')|convert_encoding('UTF-8', 'GB18030') }}|{{ 'abc'|convert_encoding('Big5', 'UTF-8') }}",
        );
        assert_eq!(rendered(&env), "ä中|abc");

        let env = environment(
            "[{{ 'x'|convert_encoding('nope', 'UTF-8') }}][{{ 'x'|convert_encoding('UTF-8', 'nope') }}][{{ '愛'|convert_encoding('ISO-8859-1', 'UTF-8') }}]",
        );
        assert_eq!(rendered(&env), "[][][]");
    }

    #[test]
    fn byte_loader_and_render_bytes_use_environment_codecs() {
        let options = EnvironmentOptions {
            charset: "ISO-8859-1".to_owned(),
            ..EnvironmentOptions::default()
        };
        let mut environment = Environment::with_options(options);
        assert!(environment.add_extension(EncodingExtension::new()).is_ok());
        let loader = BytesLoader::new("ISO-8859-1").with_codec(codec());
        loader.set_template("index.twig", b"\xE9{{ x }}".to_vec(), None);
        loader.set_template("override", b"\xC3\xA9".to_vec(), Some("UTF-8"));
        environment.set_loader(loader);
        let mut context = Array::new();
        context.insert_str("x", Value::str("日"));
        assert_eq!(
            environment.render_bytes("override", &context).ok(),
            Some(vec![0xE9])
        );
        assert_eq!(
            environment.render_bytes("index.twig", &context).ok(),
            Some(b"\xE9&#26085;".to_vec())
        );
        environment.set_unmappable(Unmappable::QuestionMark);
        assert_eq!(
            environment.render_bytes("index.twig", &context).ok(),
            Some(b"\xE9?".to_vec())
        );
    }

    #[test]
    fn codecs_are_isolated_between_environments() {
        let utf8_template = "{{ 'é' }}";
        let mut utf8_environment = Environment::new();
        utf8_environment.set_loader(ArrayLoader::with_templates([("index.twig", utf8_template)]));

        let options = EnvironmentOptions {
            charset: "ISO-8859-1".to_owned(),
            ..EnvironmentOptions::default()
        };
        let mut without_codec = Environment::with_options(options.clone());
        without_codec.set_loader(ArrayLoader::with_templates([("index.twig", "{{ 'é' }}")]));

        let mut with_codec = Environment::with_options(options);
        with_codec.set_loader(ArrayLoader::with_templates([("index.twig", "{{ 'é' }}")]));
        assert!(with_codec.add_extension(EncodingExtension::new()).is_ok());

        assert_eq!(
            utf8_environment
                .render_bytes("index.twig", &Array::new())
                .ok(),
            Some("é".as_bytes().to_vec())
        );
        assert_eq!(
            with_codec.render_bytes("index.twig", &Array::new()).ok(),
            Some(vec![0xE9])
        );
        assert_eq!(
            without_codec
                .render_bytes("index.twig", &Array::new())
                .err()
                .map(|error| error.to_string())
                .as_deref(),
            Some("The charset \"ISO-8859-1\" is not supported.")
        );
    }
    #[test]
    fn utf16_bom_overrides_the_declared_source_encoding() {
        let codec = codec::EncodingCodec;
        assert!(codec.is_utf8("utf8") && !codec.is_utf8("GBK"));
        assert_eq!(
            codec
                .decode_source(b"\xFF\xFEa\x00", "GBK", "t")
                .ok()
                .as_deref(),
            Some("a")
        );
        let message = |result: Result<_, twig_rs::Error>| result.err().map(|e| e.to_string());
        for (actual, expected) in [
            (
                message(codec.encode_output("a", "UTF-16LE", Unmappable::QuestionMark)),
                "The charset \"UTF-16LE\" cannot be used for output.",
            ),
            (
                message(codec.encode_output("a", "nope", Unmappable::QuestionMark)),
                "The charset \"nope\" is not supported.",
            ),
            (
                message(
                    codec
                        .decode_source(b"a\xFF", "GBK", "t.twig")
                        .map(String::into_bytes),
                ),
                "Template \"t.twig\" is not valid GBK: malformed input at byte 1.",
            ),
        ] {
            assert_eq!(actual.as_deref(), Some(expected));
        }
        // Like PHP, a charset-aware escaper reinterprets the string's bytes in that charset.
        assert_eq!(
            rendered(&environment("{{ 'é'|escape('js', 'ISO-8859-1') }}")),
            "\\u00C3\\u00A9"
        );
        // UTF-8 output keeps the rendered allocation, also for a label only the codec knows.
        let text = String::from("rendered");
        let buffer = text.as_ptr();
        let bytes = twig_rs::charset::encode_output_owned(
            Some(&codec),
            text,
            "unicode-1-1-utf-8",
            Unmappable::QuestionMark,
        );
        assert_eq!(bytes.ok().map(|bytes| bytes.as_ptr()), Some(buffer));
    }
}
