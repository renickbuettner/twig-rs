//! The built-in slugger behind the `slug` filter: Latin letters lose their diacritics, Cyrillic
//! and Greek are transliterated from a fixed table, everything else separates words.

use super::grapheme;

pub(super) fn slugify(value: &str, separator: &str, locale: Option<&str>) -> String {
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
