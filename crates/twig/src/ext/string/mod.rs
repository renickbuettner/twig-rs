//! String filters and helpers for the chainable `UnicodeString` value.

use crate::env::{Extension, Filter};
use crate::error::Error;
use crate::runtime::{Natives, Params};
use crate::value::{Value, php};

mod unicode;
pub use unicode::UnicodeString;
use unicode::string_object;

/// The `string` extension, providing `slug` and `u` filters.
#[derive(Debug, Default, Clone)]
pub struct StringExtension;

impl Extension for StringExtension {
    fn name(&self) -> &str {
        "string"
    }

    fn filters(&self) -> Vec<Filter> {
        vec![Filter::new("slug"), Filter::new("u")]
    }

    fn register_natives(&self, natives: &mut Natives) {
        natives.filter(
            "slug",
            Params::new()
                .req("value")
                .opt("separator", "-")
                .opt("locale", Value::Null),
            |call, args| {
                let value = php::to_php_string(&call.interp.environment_access(), &args[0])
                    .map_err(Error::from)?;
                let separator = php::to_php_string(&call.interp.environment_access(), &args[1])
                    .map_err(Error::from)?;
                Ok(Value::from(slugify(&value, &separator)))
            },
        );
        natives.filter("u", Params::new().req("value"), |call, args| {
            let value = php::to_php_string(&call.interp.environment_access(), &args[0])
                .map_err(Error::from)?;
            Ok(string_object(value))
        });
    }
}

fn slugify(value: &str, separator: &str) -> String {
    let mut result = String::new();
    let mut pending_separator = false;
    for ch in value.chars().flat_map(char::to_lowercase) {
        let text = transliterate(ch).or_else(|| ch.is_ascii_alphanumeric().then_some(""));
        if let Some(text) = text {
            if pending_separator && !result.is_empty() {
                result.push_str(separator);
            }
            if text.is_empty() {
                result.push(ch);
            } else {
                result.push_str(text);
            }
            pending_separator = false;
        } else if !result.is_empty() {
            pending_separator = true;
        }
    }
    result
}

fn transliterate(ch: char) -> Option<&'static str> {
    const GROUPS: &[(&str, &str)] = &[
        ("àáâãäåāăąǎǟǡǻȁȃȧạảấầẩẫậắằẳẵặ", "a"),
        ("æ", "ae"),
        ("çćĉċč", "c"),
        ("ďđð", "d"),
        ("èéêëēĕėęěȅȇẹẻẽếềểễệ", "e"),
        ("ƒ", "f"),
        ("ĝğġģ", "g"),
        ("ĥħ", "h"),
        ("ìíîïĩīĭįıǐȉȋịỉ", "i"),
        ("ĵ", "j"),
        ("ķĸ", "k"),
        ("ĺļľŀł", "l"),
        ("ñńņňŉŋ", "n"),
        ("òóôõöøōŏőơǒǫǭȍȏȫȭȯȱọỏốồổỗộớờởỡợ", "o"),
        ("œ", "oe"),
        ("ŕŗř", "r"),
        ("śŝşšșſ", "s"),
        ("ß", "ss"),
        ("ţťŧț", "t"),
        ("ùúûüũūŭůűųưǔǖǘǚǜȕȗụủứừửữự", "u"),
        ("ŵ", "w"),
        ("ýÿŷȳẏỳỵỷỹ", "y"),
        ("źżž", "z"),
        ("þ", "th"),
        ("ǆ", "dz"),
        ("ǉ", "lj"),
        ("ǌ", "nj"),
    ];
    GROUPS
        .iter()
        .find_map(|(letters, ascii)| letters.contains(ch).then_some(*ascii))
}

fn char_offset(value: &str, index: usize) -> usize {
    value
        .char_indices()
        .nth(index)
        .map_or(value.len(), |(offset, _)| offset)
}

fn split_words(value: &str) -> Vec<String> {
    let chars: Vec<char> = value.chars().collect();
    let mut words = Vec::new();
    let mut word = String::new();
    for (index, ch) in chars.iter().copied().enumerate() {
        let previous = index.checked_sub(1).and_then(|i| chars.get(i)).copied();
        let next = chars.get(index + 1).copied();
        let boundary = !word.is_empty()
            && ch.is_uppercase()
            && (previous.is_some_and(char::is_lowercase)
                || previous.is_some_and(char::is_numeric)
                || next.is_some_and(char::is_lowercase));
        if (!ch.is_alphanumeric() || boundary) && !word.is_empty() {
            words.push(std::mem::take(&mut word));
        }
        if ch.is_alphanumeric() {
            word.push(ch);
        }
    }
    if !word.is_empty() {
        words.push(word);
    }
    words
}

fn title(value: &str, all_words: bool) -> String {
    let mut result = String::with_capacity(value.len());
    let mut start = true;
    for (index, ch) in value.chars().enumerate() {
        let capitalize = if all_words {
            let first = start && ch.is_alphanumeric();
            start = !ch.is_alphanumeric();
            first
        } else {
            index == 0
        };
        if capitalize {
            result.extend(ch.to_uppercase());
        } else {
            result.push(ch);
        }
    }
    result
}

fn wordwrap(value: &str, width: usize, break_text: &str, cut: bool) -> String {
    let mut output = String::with_capacity(value.len());
    for (index, paragraph) in value.split('\n').enumerate() {
        if index > 0 {
            output.push('\n');
        }
        let mut line_width = 0;
        let mut rest = paragraph;
        while !rest.is_empty() {
            let space_end = rest
                .find(|ch: char| !ch.is_whitespace())
                .unwrap_or(rest.len());
            let whitespace = &rest[..space_end];
            rest = &rest[space_end..];
            if rest.is_empty() {
                output.push_str(whitespace);
                break;
            }
            let word_end = rest.find(char::is_whitespace).unwrap_or(rest.len());
            let word = &rest[..word_end];
            rest = &rest[word_end..];
            let spaces = whitespace.chars().count();
            let word_width = word.chars().count();
            if line_width > 0 && line_width + spaces + word_width > width {
                output.push_str(break_text);
                line_width = 0;
            } else {
                output.push_str(whitespace);
                line_width += spaces;
            }
            let mut rest_word = word;
            while cut && rest_word.chars().count() > width {
                let offset = char_offset(rest_word, width);
                output.push_str(&rest_word[..offset]);
                output.push_str(break_text);
                rest_word = &rest_word[offset..];
                line_width = 0;
            }
            output.push_str(rest_word);
            line_width += rest_word.chars().count();
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extension_and_slug() {
        let extension = StringExtension;
        assert_eq!(extension.name(), "string");
        assert_eq!(
            extension
                .filters()
                .iter()
                .map(|f| f.name())
                .collect::<Vec<_>>(),
            ["slug", "u"]
        );
        let mut natives = Natives::default();
        extension.register_natives(&mut natives);
        assert!(natives.get_filter("slug").is_some() && natives.get_filter("u").is_some());
        assert_eq!(
            slugify("Crème brûlée — Æsir & Straße!", "-"),
            "creme-brulee-aesir-strasse"
        );
        assert_eq!(
            slugify("ÄÁÀÂÃÅ ÖÓÒÔÕØ ÜÚÙÛ ÉÈÊË ÍÌÎÏ Ñ Ç ÝŸ Ž Š Č Ł", "_"),
            "aaaaaa_oooooo_uuuu_eeee_iiii_n_c_yy_z_s_c_l"
        );
        assert_eq!(slugify("a---b", ""), "ab");
    }
}
