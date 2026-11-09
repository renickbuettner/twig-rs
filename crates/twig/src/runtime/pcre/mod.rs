//! `preg_match()` for the `matches` operator.
//!
//! This module parses the PHP side of a pattern (delimiters, modifiers, leading `(*VERB)`
//! settings) and hands the body to one of two engines:
//!
//! - [`fancy`] (Cargo feature `pcre-fancy`, on by default): a translator to the `fancy-regex`
//!   crate. Full Unicode tables, linear-time matching for patterns without backreferences or
//!   lookaround. Large when compiled to WebAssembly.
//! - [`compact`]: an in-house backtracking matcher with no dependencies, used when
//!   `pcre-fancy` is off (the `twig-wasm` build). It supports the PCRE subset templates use;
//!   see its module docs for the exact dialect and the Unicode limits.
//!
//! What neither engine can express (recursion, conditionals, most backtracking control verbs,
//! newline conventions) is reported as `NotImplemented` rather than approximated; see
//! [`verbs`] for the leading settings.

#[cfg(any(not(feature = "pcre-fancy"), test))]
mod compact;
#[cfg(feature = "pcre-fancy")]
mod fancy;
mod verbs;

#[cfg(feature = "pcre-fancy")]
mod budget;
#[cfg(feature = "pcre-fancy")]
mod translate;

use crate::error::Error;

/// PHP's default `pcre.backtrack_limit`.
pub(super) const DEFAULT_BACKTRACK_LIMIT: usize = 1_000_000;

/// A parsed `matches` request: pattern pieces after delimiter, modifier and leading-verb handling.
pub(super) struct Request<'a> {
    /// The full pattern with delimiters, for messages.
    pub pattern: &'a str,
    /// The pattern body without delimiters and leading verbs.
    pub body: &'a str,
    /// Active flag letters out of `i m s x`.
    pub flags: &'a str,
    /// `(*LIMIT_MATCH=n)`.
    pub match_limit: Option<usize>,
    pub subject: &'a str,
}

/// Whether the pattern carries the `u` modifier.
pub(crate) fn has_utf8_flag(pattern: &str) -> bool {
    let Some(open) = pattern.chars().next() else {
        return false;
    };
    let close = closing_delimiter(open);
    pattern
        .rfind(close)
        .filter(|e| *e > 0)
        .is_some_and(|e| pattern[e + close.len_utf8()..].contains('u'))
}

fn closing_delimiter(open: char) -> char {
    match open {
        '(' => ')',
        '[' => ']',
        '{' => '}',
        '<' => '>',
        c => c,
    }
}

/// `preg_match($pattern, $subject)` as a boolean.
///
/// A leading `(*LIMIT_MATCH=n)` lowers the backtrack budget. Engines count steps differently
/// from PCRE's `match()` calls, so only the *existence* of a limit error is faithful for small
/// `n`; the threshold differs.
pub(crate) fn matches(pattern: &str, subject: &str) -> Result<bool, Error> {
    let mut chars = pattern.chars();
    let Some(open) = chars
        .next()
        .filter(|c| !c.is_alphanumeric() && *c != '\\' && !c.is_whitespace())
    else {
        return Err(invalid(
            pattern,
            ": Delimiter must not be alphanumeric, backslash, or NUL",
        ));
    };
    let close = closing_delimiter(open);
    let Some(end) = pattern.rfind(close).filter(|e| *e > 0) else {
        return Err(invalid(
            pattern,
            format!(": No ending delimiter '{close}' found"),
        ));
    };
    let body = &pattern[open.len_utf8()..end];
    let flags = &pattern[end + close.len_utf8()..];
    let mut prefix = String::new();
    for f in flags.chars() {
        match f {
            'i' | 'm' | 's' | 'x' => prefix.push(f),
            'u' | 'D' | 'U' | 'S' | 'A' => {}
            other => return Err(invalid(pattern, format!(": Unknown modifier '{other}'"))),
        }
    }
    let (options, body) = verbs::leading_verbs(body)?;
    let request = Request {
        pattern,
        body,
        flags: &prefix,
        match_limit: options.match_limit,
        subject,
    };
    #[cfg(feature = "pcre-fancy")]
    return fancy::run(&request);
    #[cfg(not(feature = "pcre-fancy"))]
    compact::run(&request)
}

fn invalid(pattern: &str, detail: impl std::fmt::Display) -> Error {
    Error::runtime(format!(
        "Regexp \"{pattern}\" passed to \"matches\" is not valid{detail}"
    ))
}

fn limit_error(pattern: &str) -> Error {
    Error::runtime(format!(
        "Regexp \"{pattern}\" passed to \"matches\" failed: Backtrack limit exhausted."
    ))
}

#[cfg(all(test, feature = "pcre-fancy"))]
mod differential;
#[cfg(test)]
mod tests;
