//! `Twig\Extension\HtmlExtension`: HTML class merging and data URI helpers.

use crate::env::{Extension, Filter, Function};
use crate::error::Error;
use crate::runtime::{Natives, Params};
use crate::value::{Array, Key, Value, php};
use std::borrow::Cow;
use std::collections::HashSet;

#[derive(Debug, Default, Clone)]
/// `Twig\Extension\HtmlExtension`: adds `html_classes()` and the `data_uri` filter.
pub struct HtmlExtension;

impl Extension for HtmlExtension {
    fn name(&self) -> &str {
        "html"
    }

    fn functions(&self) -> Vec<Function> {
        vec![Function::new("html_classes").variadic()]
    }

    fn filters(&self) -> Vec<Filter> {
        vec![Filter::new("data_uri")]
    }

    fn register_natives(&self, natives: &mut Natives) {
        natives.function("html_classes", Params::new().variadic(), |call, args| {
            let classes = html_classes(&args[0]).map_err(|message| call.error(message))?;
            Ok(Value::from(classes))
        });
        natives.filter(
            "data_uri",
            Params::new()
                .req("value")
                .opt("mime", Value::Null)
                .opt("parameters", Value::array(Array::new())),
            |c, args| {
                let access = c.interp.environment_access();
                let uri = data_uri(&access, &args[0], &args[1], &args[2])?;
                Ok(Value::from(uri))
            },
        );
    }
}

fn html_classes(args: &Value) -> Result<String, String> {
    let Value::Array(args) = args else {
        return Ok(String::new());
    };
    let mut output = String::new();
    let mut seen = HashSet::new();
    for (argument_index, arg) in args.iter() {
        // Only the error paths need the argument position as text.
        let index = || match argument_index {
            Key::Int(index) => index.to_string(),
            Key::Str(index) => index.to_string(),
        };
        match arg {
            Value::Str(class) => push_class(&mut output, &mut seen, class),
            Value::Markup(markup) => push_class(&mut output, &mut seen, markup.content()),
            Value::Array(map) => {
                for (key, condition) in map.iter() {
                    let Key::Str(class) = key else {
                        let Key::Int(key) = key else { continue };
                        return Err(format!(
                            "The \"html_classes\" function argument {} (key {key}) should be a string, got \"int\".",
                            index()
                        ));
                    };
                    if php::truthy(condition) {
                        push_class(&mut output, &mut seen, class);
                    }
                }
            }
            arg => {
                return Err(format!(
                    "The \"html_classes\" function argument {} should be either a string or an array, got \"{}\".",
                    index(),
                    arg.type_name()
                ));
            }
        }
    }
    Ok(output)
}

fn push_class<'a>(output: &mut String, seen: &mut HashSet<&'a str>, candidate: &'a str) {
    if candidate.is_empty() || !seen.insert(candidate) {
        return;
    }
    if !output.is_empty() {
        output.push(' ');
    }
    output.push_str(candidate);
}

fn data_uri(
    access: &crate::value::Access<'_>,
    value: &Value,
    mime: &Value,
    parameters: &Value,
) -> Result<String, Error> {
    let bytes: Cow<'_, [u8]> = match value {
        Value::Str(s) => Cow::Borrowed(s.as_bytes()),
        Value::Markup(markup) => Cow::Borrowed(markup.content().as_bytes()),
        other => Cow::Owned(
            php::to_php_string(access, other)
                .map_err(Error::from)?
                .into_bytes(),
        ),
    };
    data_uri_from_bytes(access, &bytes, mime, parameters)
}

fn data_uri_from_bytes(
    access: &crate::value::Access<'_>,
    bytes: &[u8],
    mime: &Value,
    parameters: &Value,
) -> Result<String, Error> {
    let mime = match mime {
        Value::Str(mime) => mime.to_string(),
        _ => sniff_mime(bytes).to_owned(),
    };
    let mut uri = String::from("data:");
    uri.push_str(&mime);
    if let Value::Array(parameters) = parameters {
        for (key, value) in parameters.iter() {
            uri.push(';');
            match key {
                Key::Int(index) => uri.push_str(&index.to_string()),
                Key::Str(name) => uri.push_str(name),
            }
            uri.push('=');
            let value = php::to_php_string(access, value).map_err(Error::from)?;
            raw_url_encode(value.as_bytes(), &mut uri);
        }
    }
    if mime.starts_with("text/") {
        uri.push(',');
        raw_url_encode(bytes, &mut uri);
    } else {
        uri.push_str(";base64,");
        encode_base64(bytes, &mut uri);
    }
    Ok(uri)
}

fn raw_url_encode(bytes: &[u8], output: &mut String) {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    for &byte in bytes {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            output.push(char::from(byte));
        } else {
            output.push('%');
            output.push(char::from(HEX[usize::from(byte >> 4)]));
            output.push(char::from(HEX[usize::from(byte & 0x0f)]));
        }
    }
}

fn sniff_mime(bytes: &[u8]) -> &'static str {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        "image/png"
    } else if bytes.starts_with(b"\xff\xd8\xff") {
        "image/jpeg"
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        "image/gif"
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(&b"WEBP"[..]) {
        "image/webp"
    } else if bytes.starts_with(b"%PDF-") {
        "application/pdf"
    } else if is_svg(bytes) {
        "image/svg+xml"
    } else if is_plain_text(bytes) {
        "text/plain"
    } else {
        "application/octet-stream"
    }
}

fn is_svg(bytes: &[u8]) -> bool {
    let trimmed = bytes.trim_ascii_start();
    let Some(rest) = trimmed.strip_prefix(b"<svg") else {
        return false;
    };
    rest.first()
        .is_some_and(|byte| byte.is_ascii_whitespace() || matches!(byte, b'>' | b'/'))
}

fn is_plain_text(bytes: &[u8]) -> bool {
    !bytes.is_empty()
        && std::str::from_utf8(bytes).is_ok()
        && bytes
            .iter()
            .all(|byte| !byte.is_ascii_control() || matches!(byte, b'\t' | b'\n' | b'\r' | 0x0c))
}

fn encode_base64(bytes: &[u8], output: &mut String) {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    for chunk in bytes.chunks(3) {
        let first = chunk.first().map_or(0, |byte| *byte);
        let second = chunk.get(1).map_or(0, |byte| *byte);
        let third = chunk.get(2).map_or(0, |byte| *byte);
        let indexes = [
            usize::from(first >> 2),
            usize::from(((first & 0x03) << 4) | (second >> 4)),
            usize::from(((second & 0x0f) << 2) | (third >> 6)),
            usize::from(third & 0x3f),
        ];
        let encoded_count = chunk.len() + 1;
        for index in indexes.iter().take(encoded_count) {
            if let Some(byte) = ALPHABET.get(*index) {
                output.push(char::from(*byte));
            }
        }
        if chunk.len() == 1 {
            output.push_str("==");
        } else if chunk.len() == 2 {
            output.push('=');
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Environment;

    fn render(source: &str, context: Array) -> Result<String, Error> {
        let mut environment = Environment::new();
        environment
            .add_extension(HtmlExtension)
            .map_err(Error::runtime)?;
        environment
            .create_template_named(source, Some("index.twig"))?
            .render(context)
    }

    #[test]
    fn registers_html_helpers() {
        let functions = HtmlExtension.functions();
        let filters = HtmlExtension.filters();
        assert_eq!(HtmlExtension.name(), "html");
        assert_eq!(functions.len(), 1);
        assert_eq!(functions[0].name(), "html_classes");
        assert!(functions[0].options().is_variadic);
        assert_eq!(filters.len(), 1);
        assert_eq!(filters[0].name(), "data_uri");
    }

    #[test]
    fn upstream_fixtures_render_through_environment() {
        let html_classes = "{{ html_classes('a', {'b': true, 'c': false}, 'd', false ? 'e', true ? 'f', '0') }}\n{% set class_a = 'a' %}\n{%- set class_b -%}\nb\n{%- endset -%}\n{{ html_classes(class_a) }}\n{{ html_classes(class_b) }}\n{{ html_classes({ (class_a): true }) }}\n{{ html_classes({ (class_b): true }) }}";
        let data_uri = [
            "{{ 'foobar#'|data_uri(parameters={charset: \"utf-8\", foo: \"$bar\"}) }}",
            "{{ '<b>foobar</b>'|data_uri(mime=\"text/html\", parameters={charset: \"ascii\"}) }}",
        ];
        let cases: [(&str, Result<&str, &str>); 5] = [
            (html_classes, Ok("a b d f 0\na\nb\na\nb")),
            (
                data_uri[0],
                Ok("data:text/plain;charset=utf-8;foo=%24bar,foobar%23"),
            ),
            (
                data_uri[1],
                Ok("data:text/html;charset=ascii,%3Cb%3Efoobar%3C%2Fb%3E"),
            ),
            (
                "{{ html_classes(['foo']) }}",
                Err(
                    "The \"html_classes\" function argument 0 (key 0) should be a string, got \"int\"",
                ),
            ),
            (
                "{{ html_classes(true) }}",
                Err(
                    "The \"html_classes\" function argument 0 should be either a string or an array, got \"bool\"",
                ),
            ),
        ];
        for (template, expected) in cases {
            match (render(template, Array::new()), expected) {
                (Ok(actual), Ok(expected)) => assert_eq!(actual, expected),
                (Err(actual), Err(expected)) => assert!(
                    actual.to_string().contains(expected),
                    "expected error {expected:?}; got {actual}"
                ),
                (actual, expected) => {
                    panic!("unexpected render result: {actual:?}; expected {expected:?}")
                }
            }
        }
    }

    #[test]
    fn html_classes_preserves_strings_and_deduplicates_in_order() {
        let output = render(
            "{{ html_classes(' foo ', {'bar': true}, ' foo ', {'bar': true}) }}",
            Array::new(),
        )
        .unwrap();
        assert_eq!(output, " foo  bar");
    }

    #[test]
    fn data_uri_encodes_parameters_and_text_payloads() {
        let output = render(
            "{{ 'x'|data_uri(mime='application/octet-stream', parameters={'charset': 'utf-8;base64,INJECT'}) }}",
            Array::new(),
        )
        .unwrap();
        assert_eq!(
            output,
            "data:application/octet-stream;charset=utf-8%3Bbase64%2CINJECT;base64,eA=="
        );
        assert_eq!(sniff_mime(b"plain text"), "text/plain");
        assert_eq!(sniff_mime(b"<svg width='1'>"), "image/svg+xml");
        assert_eq!(sniff_mime(b"<svg-not-svg>"), "text/plain");
        assert_eq!(sniff_mime(b"<svg"), "text/plain");
    }

    #[test]
    fn mime_sniffer_recognizes_supported_signatures() {
        let cases: &[(&[u8], &str)] = &[
            (b"\x89PNG\r\n\x1a\n", "image/png"),
            (b"\xff\xd8\xff", "image/jpeg"),
            (b"GIF89a", "image/gif"),
            (b"RIFF1234WEBP", "image/webp"),
            (b"%PDF-1.7", "application/pdf"),
            (b"text", "text/plain"),
            (b"\0\xff", "application/octet-stream"),
        ];
        for (input, expected) in cases {
            assert_eq!(sniff_mime(input), *expected);
        }
    }
}
