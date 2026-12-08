//! String literal tokens, read by hand.

use proc_macro::{Delimiter, Literal, TokenStream, TokenTree};

/// The value of a single string literal token (also `r"..."`), possibly wrapped in an invisible
/// group (`macro_rules!` forwards a `$dir:literal` that way).
pub fn string_literal(input: TokenStream) -> Result<String, String> {
    let mut tokens = input.into_iter();
    let first = tokens
        .next()
        .ok_or("expected a string literal, e.g. \"templates\"")?;
    if tokens.next().is_some() {
        return Err("expected exactly one string literal".to_owned());
    }
    match first {
        TokenTree::Group(g) if g.delimiter() == Delimiter::None => string_literal(g.stream()),
        TokenTree::Literal(lit) => unquote(&lit),
        _ => Err("expected a string literal, e.g. \"templates\"".to_owned()),
    }
}

pub fn unquote(lit: &Literal) -> Result<String, String> {
    let text = lit.to_string();
    if let Some(raw) = text.strip_prefix('r') {
        let hashes = raw.chars().take_while(|c| *c == '#').count();
        let inner = raw.get(hashes + 1..raw.len().saturating_sub(hashes + 1));
        return inner
            .map(str::to_owned)
            .ok_or_else(|| "malformed raw string".to_owned());
    }
    let inner = text
        .strip_prefix('"')
        .and_then(|t| t.strip_suffix('"'))
        .ok_or("expected a string literal, e.g. \"templates\"")?;
    let mut out = String::new();
    let mut chars = inner.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('\\') => out.push('\\'),
            Some('"') => out.push('"'),
            Some('\'') => out.push('\''),
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('t') => out.push('\t'),
            Some('0') => out.push('\0'),
            Some('x') => {
                let hex: String = chars.by_ref().take(2).collect();
                out.push(char::from(
                    u8::from_str_radix(&hex, 16).map_err(|_| "bad \\x escape")?,
                ));
            }
            Some('u') => out.push(unicode_escape(&mut chars)?),
            // a backslash at the end of a line skips the newline and the leading whitespace
            Some('\n') => while chars.next_if(|c| c.is_whitespace()).is_some() {},
            _ => return Err("unsupported escape sequence in the string literal".to_owned()),
        }
    }
    Ok(out)
}

fn unicode_escape(chars: &mut impl Iterator<Item = char>) -> Result<char, String> {
    let bad = || "bad \\u{...} escape".to_owned();
    if chars.next() != Some('{') {
        return Err(bad());
    }
    let hex: String = chars.by_ref().take_while(|c| *c != '}').collect();
    let code = u32::from_str_radix(&hex.replace('_', ""), 16).map_err(|_| bad())?;
    char::from_u32(code).ok_or_else(bad)
}
