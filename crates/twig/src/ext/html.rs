//! `Twig\Extension\HtmlExtension`: HTML class merging and data URI helpers.

use crate::env::{Extension, Filter, Function};
use crate::error::Error;
use crate::runtime::{Natives, Params};
use crate::value::{Array, Key, Value, php};
use std::borrow::Cow;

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
        natives.function("html_classes", Params::new().variadic(), |c, args| {
            let access = c.interp.environment_access();
            let classes = html_classes(&access, &args)?;
            Ok(Value::from(classes.join(" ")))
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

fn html_classes(access: &crate::value::Access<'_>, args: &[Value]) -> Result<Vec<String>, Error> {
    let mut classes = Vec::new();
    for arg in args {
        match arg {
            Value::Array(map) => {
                for (key, value) in map.iter() {
                    let candidate = match key {
                        Key::Int(_) => {
                            Some(php::to_php_string(access, value).map_err(Error::from)?)
                        }
                        Key::Str(name) if php::truthy(value) => Some(name.to_string()),
                        Key::Str(_) => None,
                    };
                    if let Some(candidate) = candidate {
                        push_class(&mut classes, &candidate);
                    }
                }
            }
            value => {
                let candidate = php::to_php_string(access, value).map_err(Error::from)?;
                push_class(&mut classes, &candidate);
            }
        }
    }
    Ok(classes)
}

fn push_class(classes: &mut Vec<String>, candidate: &str) {
    let class = candidate.trim();
    if !class.is_empty() && !classes.iter().any(|existing| existing == class) {
        classes.push(class.to_owned());
    }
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
            uri.push_str(&php::to_php_string(access, value).map_err(Error::from)?);
        }
    }
    uri.push_str(";base64,");
    encode_base64(bytes, &mut uri);
    Ok(uri)
}

fn sniff_mime(bytes: &[u8]) -> &'static str {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        "image/png"
    } else if bytes.starts_with(b"\xff\xd8\xff") {
        "image/jpeg"
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        "image/gif"
    } else if bytes.get(8..12) == Some(&b"WEBP"[..]) && bytes.starts_with(b"RIFF") {
        "image/webp"
    } else if bytes.starts_with(b"%PDF-") {
        "application/pdf"
    } else if bytes.trim_ascii_start().starts_with(b"<svg") {
        "image/svg+xml"
    } else {
        "application/octet-stream"
    }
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

    fn access() -> crate::value::Access<'static> {
        crate::value::Access::open()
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
    fn html_classes_merges_strings_and_conditional_maps() {
        let mut map = Array::new();
        map.insert_str("enabled", Value::Bool(true));
        map.insert_str("disabled", Value::Bool(false));
        map.insert(Key::Int(0), Value::str(" numbered "));
        let result = html_classes(
            &access(),
            &[Value::str(" alpha "), Value::array(map), Value::str("beta")],
        );
        assert_eq!(
            result.map(|classes| classes.join(" ")).unwrap_or_default(),
            "alpha enabled numbered beta"
        );
    }

    #[test]
    fn html_classes_deduplicates_and_ignores_empty_and_falsy_values() {
        let mut map = Array::new();
        map.insert_str(" repeated ", Value::Bool(true));
        map.insert_str("nope", Value::Int(0));
        map.insert_str("zero-string", Value::str("0"));
        map.insert(Key::Int(4), Value::str(" repeated "));
        map.insert(Key::Int(5), Value::str("  "));
        let result = html_classes(
            &access(),
            &[
                Value::str(" repeated "),
                Value::Null,
                Value::Bool(false),
                Value::str(""),
                Value::array(map),
            ],
        );
        assert_eq!(
            result.map(|classes| classes.join(" ")).unwrap_or_default(),
            "repeated"
        );
    }

    #[test]
    fn data_uri_encodes_plain_text_and_empty_input() {
        let access = access();
        let uri = data_uri(&access, &Value::str("text"), &Value::Null, &Value::Null);
        assert_eq!(
            uri.unwrap_or_default(),
            "data:application/octet-stream;base64,dGV4dA=="
        );
        let empty = data_uri(&access, &Value::str(""), &Value::Null, &Value::Null);
        assert_eq!(
            empty.unwrap_or_default(),
            "data:application/octet-stream;base64,"
        );
    }

    #[test]
    fn data_uri_uses_explicit_mime_and_parameters() {
        let access = access();
        let mut parameters = Array::new();
        parameters.insert_str("charset", Value::str("utf-8"));
        parameters.insert_str("version", Value::Int(1));
        let uri = data_uri(
            &access,
            &Value::str("text"),
            &Value::str("text/plain"),
            &Value::array(parameters),
        );
        assert_eq!(
            uri.unwrap_or_default(),
            "data:text/plain;charset=utf-8;version=1;base64,dGV4dA=="
        );
    }

    #[test]
    fn data_uri_sniffs_png_magic_bytes() {
        let access = access();
        let uri = data_uri_from_bytes(&access, b"\x89PNG\r\n\x1a\n", &Value::Null, &Value::Null);
        assert_eq!(
            uri.unwrap_or_default(),
            "data:image/png;base64,iVBORw0KGgo="
        );
    }
}
