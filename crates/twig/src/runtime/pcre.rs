//! A translator from PCRE patterns (`/body/flags`) to the `regex` crate.
//!
//! Features the `regex` crate lacks (backreferences, lookaround, possessive quantifiers,
//! atomic groups) are reported as `NotImplemented` rather than approximated.

use crate::error::Error;
use regex::RegexBuilder;

/// `preg_match($pattern, $subject)` as a boolean.
pub(crate) fn matches(pattern: &str, subject: &str) -> Result<bool, Error> {
    let invalid = |m: String| {
        Error::runtime(format!(
            "Regexp \"{pattern}\" passed to \"matches\" is not valid{m}"
        ))
    };
    let mut chars = pattern.chars();
    let Some(open) = chars
        .next()
        .filter(|c| !c.is_alphanumeric() && *c != '\\' && !c.is_whitespace())
    else {
        return Err(invalid(
            ": Delimiter must not be alphanumeric, backslash, or NUL".into(),
        ));
    };
    let close = match open {
        '(' => ')',
        '[' => ']',
        '{' => '}',
        '<' => '>',
        c => c,
    };
    let Some(end) = pattern.rfind(close).filter(|e| *e > 0) else {
        return Err(invalid(format!(": No ending delimiter '{close}' found")));
    };
    let body = &pattern[open.len_utf8()..end];
    let flags = &pattern[end + close.len_utf8()..];
    let mut b = RegexBuilder::new(&translate(body)?);
    for f in flags.chars() {
        match f {
            'i' => b.case_insensitive(true),
            'm' => b.multi_line(true),
            's' => b.dot_matches_new_line(true),
            'x' => b.ignore_whitespace(true),
            'u' | 'D' | 'U' | 'S' | 'A' => &mut b,
            other => return Err(invalid(format!(": Unknown modifier '{other}'"))),
        };
    }
    let re = b.build().map_err(|e| invalid(format!(": {e}")))?;
    Ok(re.is_match(subject))
}

fn translate(body: &str) -> Result<String, Error> {
    if body.starts_with("(*") {
        return Err(Error::not_implemented("PCRE backtracking control verbs"));
    }
    let mut out = String::with_capacity(body.len());
    let chars: Vec<char> = body.chars().collect();
    let mut i = 0;
    let mut in_class = false;
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' {
            let Some(&n) = chars.get(i + 1) else {
                out.push('\\');
                break;
            };
            if !in_class && n.is_ascii_digit() && n != '0' {
                return Err(Error::not_implemented("regex backreferences"));
            }
            if n == 'Z' {
                out.push_str(r"\n?\z");
            } else if n == 'h' {
                out.push_str(r"[ \t]");
            } else {
                out.push(c);
                out.push(n);
            }
            i += 2;
            continue;
        }
        if in_class {
            if c == ']' {
                in_class = false;
            }
            out.push(c);
        } else if c == '[' {
            in_class = true;
            out.push(c);
            if chars.get(i + 1) == Some(&'^') {
                out.push('^');
                i += 1;
            }
            if chars.get(i + 1) == Some(&']') {
                out.push_str("\\]");
                i += 1;
            }
        } else if c == '(' && chars.get(i + 1) == Some(&'?') {
            match chars.get(i + 2) {
                Some('=' | '!' | '>') => {
                    return Err(Error::not_implemented("regex lookahead/atomic groups"));
                }
                Some('<') if matches!(chars.get(i + 3), Some('=' | '!')) => {
                    return Err(Error::not_implemented("regex lookbehind"));
                }
                _ => out.push(c),
            }
        } else if c == '+'
            && matches!(chars.get(i.wrapping_sub(1)), Some('+' | '*' | '?' | '}'))
            && i > 0
        {
            return Err(Error::not_implemented("possessive quantifiers"));
        } else {
            out.push(c);
        }
        i += 1;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_matching() {
        assert!(matches("/^a.c$/", "abc").unwrap_or(false));
        assert!(matches("/ABC/i", "xabcx").unwrap_or(false));
        assert!(!matches("#^x#", "abc").unwrap_or(true));
        assert!(matches("{^a}", "abc").unwrap_or(false));
    }

    #[test]
    fn errors() {
        assert!(matches("abc", "x").is_err());
        assert!(matches("/abc", "x").is_err());
        assert!(matches("/a/Q", "x").is_err());
        assert!(matches("/(a)\\1/", "aa").is_err());
        assert!(matches("/a(?=b)/", "ab").is_err());
        assert!(matches("/a++/", "a").is_err());
        assert!(matches("/(*LIMIT_MATCH=1)a/", "a").is_err());
    }
}
