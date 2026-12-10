//! String filters and helpers for the chainable `UnicodeString` value.

use crate::env::{Extension, Filter};
use crate::error::Error;
use crate::runtime::{Natives, Params};
use crate::value::{Value, php};

mod grapheme;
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
                let locale = match &args[2] {
                    Value::Null => None,
                    value => Some(
                        php::to_php_string(&call.interp.environment_access(), value)
                            .map_err(Error::from)?,
                    ),
                };
                Ok(Value::from(slugify(&value, &separator, locale.as_deref())))
            },
        );
        natives.filter("u", Params::new().req("value"), |call, args| {
            let value = php::to_php_string(&call.interp.environment_access(), &args[0])
                .map_err(Error::from)?;
            Ok(string_object(value))
        });
    }
}

fn slugify(value: &str, separator: &str, locale: Option<&str>) -> String {
    let german = locale.is_some_and(|locale| {
        locale
            .split(['-', '_'])
            .next()
            .is_some_and(|language| language.eq_ignore_ascii_case("de"))
    });
    let mut result = String::with_capacity(value.len());
    let mut pending_separator = false;
    let mut chars = value.chars().peekable();
    while let Some(ch) = chars.next() {
        if grapheme::is_extend_char(ch) {
            continue;
        }
        if ch.is_ascii_alphanumeric() {
            if pending_separator && !result.is_empty() {
                result.push_str(separator);
            }
            result.push(ch);
            pending_separator = false;
            continue;
        }
        let next = chars.peek().copied();
        let Some(text) = transliterate(ch, german, next) else {
            if !result.is_empty() {
                pending_separator = true;
            }
            continue;
        };
        if text.is_empty() {
            continue;
        }
        if pending_separator && !result.is_empty() {
            result.push_str(separator);
        }
        if ch.is_uppercase() {
            if let Some(first) = text.chars().next() {
                result.extend(first.to_uppercase());
                result.push_str(&text[first.len_utf8()..]);
            }
        } else {
            result.push_str(text);
        }
        pending_separator = false;
    }
    result
}

fn transliterate(ch: char, german: bool, next: Option<char>) -> Option<&'static str> {
    if german {
        match ch {
            'ä' => return Some("ae"),
            'ö' => return Some("oe"),
            'ü' => return Some("ue"),
            'Ä' => {
                return Some(if next.is_some_and(char::is_lowercase) {
                    "ae"
                } else {
                    "AE"
                });
            }
            'Ö' => {
                return Some(if next.is_some_and(char::is_lowercase) {
                    "oe"
                } else {
                    "OE"
                });
            }
            'Ü' => {
                return Some(if next.is_some_and(char::is_lowercase) {
                    "ue"
                } else {
                    "UE"
                });
            }
            'ß' => return Some("ss"),
            'ẞ' => return Some("SS"),
            _ => {}
        }
    }
    match ch {
        'Æ' => return Some("AE"),
        'Œ' => return Some("OE"),
        'Þ' => return Some("TH"),
        'ẞ' => return Some("SS"),
        'Ǆ' => return Some("DZ"),
        'ǅ' => return Some("Dz"),
        'Ǉ' => return Some("LJ"),
        'ǈ' => return Some("Lj"),
        'Ǌ' => return Some("NJ"),
        'ǋ' => return Some("Nj"),
        _ => {}
    }
    let ch = ch.to_lowercase().next().unwrap_or(ch);
    let transliteration = match ch {
        'а' => Some("a"),
        'б' => Some("b"),
        'в' => Some("v"),
        'г' => Some("g"),
        'д' => Some("d"),
        'е' => Some("e"),
        'ё' => Some("yo"),
        'ж' => Some("zh"),
        'з' => Some("z"),
        'и' => Some("i"),
        'й' => Some("i"),
        'к' => Some("k"),
        'л' => Some("l"),
        'м' => Some("m"),
        'н' => Some("n"),
        'о' => Some("o"),
        'п' => Some("p"),
        'р' => Some("r"),
        'с' => Some("s"),
        'т' => Some("t"),
        'у' => Some("u"),
        'ф' => Some("f"),
        'х' => Some("kh"),
        'ц' => Some("ts"),
        'ч' => Some("ch"),
        'ш' => Some("sh"),
        'щ' => Some("shch"),
        'ъ' | 'ь' => Some(""),
        'ы' => Some("y"),
        'э' => Some("e"),
        'ю' => Some("yu"),
        'я' => Some("ya"),
        'ґ' => Some("g"),
        'є' => Some("ye"),
        'і' => Some("i"),
        'ї' => Some("yi"),
        'ў' => Some("u"),
        'α' | 'ά' => Some("a"),
        'β' => Some("b"),
        'γ' => Some("g"),
        'δ' => Some("d"),
        'ε' | 'έ' => Some("e"),
        'ζ' => Some("z"),
        'η' | 'ή' => Some("i"),
        'θ' => Some("th"),
        'ι' | 'ί' | 'ϊ' | 'ΐ' => Some("i"),
        'κ' => Some("k"),
        'λ' => Some("l"),
        'μ' => Some("m"),
        'ν' => Some("n"),
        'ξ' => Some("x"),
        'ο' | 'ό' => Some("o"),
        'π' => Some("p"),
        'ρ' => Some("r"),
        'ς' | 'σ' => Some("s"),
        'τ' => Some("t"),
        'υ' | 'ύ' | 'ϋ' | 'ΰ' => Some("y"),
        'φ' => Some("f"),
        'χ' => Some("ch"),
        'ψ' => Some("ps"),
        'ω' | 'ώ' => Some("o"),
        'ƥ' => Some("p"),
        _ => None,
    };
    transliteration.or_else(|| {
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
    })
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

fn is_whitespace_cluster(cluster: &str) -> bool {
    cluster.chars().all(char::is_whitespace)
}

fn wordwrap(value: &str, width: usize, break_text: &str, cut: bool) -> String {
    let mut output = String::with_capacity(value.len());
    for (index, paragraph) in value.split('\n').enumerate() {
        if index > 0 {
            output.push('\n');
        }
        let mut line_width = 0;
        let mut cursor = 0;
        while cursor < paragraph.len() {
            let rest = &paragraph[cursor..];
            let mut clusters = grapheme::Graphemes::new(rest).peekable();
            let mut spaces_width = 0;
            let mut word_start = 0;
            while let Some(range) = clusters.peek() {
                if !is_whitespace_cluster(&rest[range.clone()]) {
                    break;
                }
                word_start = range.end;
                spaces_width += 1;
                clusters.next();
            }
            if word_start == rest.len() {
                output.push_str(rest);
                break;
            }
            let word_tail = &rest[word_start..];
            let mut word_clusters = grapheme::Graphemes::new(word_tail).peekable();
            let mut word_end = 0;
            let mut word_width = 0;
            while let Some(range) = word_clusters.peek() {
                if is_whitespace_cluster(&word_tail[range.clone()]) {
                    break;
                }
                word_end = range.end;
                word_width += 1;
                word_clusters.next();
            }
            if line_width > 0 && line_width + spaces_width + word_width > width {
                output.push_str(break_text);
                line_width = 0;
            } else {
                output.push_str(&rest[..word_start]);
                line_width += spaces_width;
            }
            let word = &word_tail[..word_end];
            if cut {
                let mut chunks = grapheme::Graphemes::new(word).peekable();
                let mut chunk_start = 0;
                let mut chunk_width = 0;
                while let Some(range) = chunks.next() {
                    chunk_width += 1;
                    if chunk_width == width && chunks.peek().is_some() {
                        output.push_str(&word[chunk_start..range.end]);
                        output.push_str(break_text);
                        chunk_start = range.end;
                        chunk_width = 0;
                        line_width = 0;
                    }
                }
                output.push_str(&word[chunk_start..]);
                line_width += chunk_width;
            } else {
                output.push_str(word);
                line_width += word_width;
            }
            cursor += word_start + word_end;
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
                .map(|filter| filter.name())
                .collect::<Vec<_>>(),
            ["slug", "u"]
        );
        let mut natives = Natives::default();
        extension.register_natives(&mut natives);
        assert!(natives.get_filter("slug").is_some() && natives.get_filter("u").is_some());
        assert_eq!(
            slugify("Crème brûlée — Æsir & Straße!", "-", None),
            "Creme-brulee-AEsir-Strasse"
        );
        assert_eq!(
            slugify("ÄÁÀÂÃÅ ÖÓÒÔÕØ ÜÚÙÛ ÉÈÊË ÍÌÎÏ Ñ Ç ÝŸ Ž Š Č Ł", "_", None),
            "AAAAAA_OOOOOO_UUUU_EEEE_IIII_N_C_YY_Z_S_C_L"
        );
        assert_eq!(slugify("a---b", "", None), "ab");
    }

    #[test]
    fn slug_fixture_renders_through_environment() {
        let mut environment = crate::Environment::new();
        environment
            .add_extension(StringExtension)
            .expect("register string extension");
        let template =
            "{{ 'Wôrķšƥáçè ~~sèťtïñğš~~'|slug }}\n\n{{ 'Wôrķšƥáçè ~~sèťtïñğš~~'|slug('/') }}\n";
        let rendered = environment
            .create_template(template)
            .expect("parse fixture template")
            .render(crate::value::Array::new())
            .expect("render fixture template");
        assert_eq!(rendered, "Workspace-settings\n\nWorkspace/settings\n");
    }

    #[test]
    fn locale_slug_transliterates_german_cyrillic_and_greek() {
        let mut environment = crate::Environment::new();
        environment
            .add_extension(StringExtension)
            .expect("register string extension");
        let rendered = environment
            .create_template(
                "{{ 'Ärger ÖL Übung Straße'|slug('-', 'de_DE') }}\n{{ 'Привет Ελλάδα'|slug }}",
            )
            .expect("parse locale template")
            .render(crate::value::Array::new())
            .expect("render locale template");
        assert_eq!(rendered, "Aerger-OEL-Uebung-Strasse\nPrivet-Ellada");
    }

    #[test]
    fn string_fixture_methods_render_through_environment() {
        let mut environment = crate::Environment::new();
        environment
            .add_extension(StringExtension)
            .expect("register string extension");
        let template = "{{ 'Symfony String + Twig = <3'|u|raw }}\n\n{{ 'Symfony String + Twig = <3'|u.wordwrap(5).upper|raw }}\n\n{{ 'SymfonyStringWithTwig'|u.snake }}\n{{ 'symfony_string with twig'|u.camel.title }}\n\n{{ 'Lorem ipsum'|u.truncate(8, '...') }}\n";
        let rendered = environment
            .create_template(template)
            .expect("parse string fixture template")
            .render(crate::value::Array::new())
            .expect("render string fixture template");
        assert_eq!(
            rendered,
            "Symfony String + Twig = <3\n\nSYMFONY\nSTRING\n+\nTWIG\n= <3\n\nsymfony_string_with_twig\nSymfonyStringWithTwig\n\nLorem...\n"
        );
    }
}
