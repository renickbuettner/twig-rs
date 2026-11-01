//! `preg_match()` for the `matches` operator: a translator from PCRE patterns
//! (`/body/flags`) to the `fancy-regex` crate.
//!
//! `fancy-regex` covers backreferences, lookaround, atomic groups and possessive
//! quantifiers. What it cannot express (recursion, conditionals, most backtracking control
//! verbs, newline conventions) is reported as `NotImplemented` rather than approximated; see
//! [`translate`] and [`verbs`] for the exact dialect limits.

mod budget;
mod translate;
mod verbs;

use crate::error::Error;
use fancy_regex::{Error as RegexError, RuntimeError};

/// PHP's default `pcre.backtrack_limit`.
const DEFAULT_BACKTRACK_LIMIT: usize = 1_000_000;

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
/// A leading `(*LIMIT_MATCH=n)` lowers the backtrack budget: such patterns run on the
/// budgeted matcher in [`budget`], or on `fancy-regex` with the same limit when they use
/// backreferences or lookaround. Both count steps differently from PCRE's `match()` calls, so
/// only the *existence* of a limit error is faithful for small `n`; the threshold differs.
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
    let close = closing_delimiter(open);
    let Some(end) = pattern.rfind(close).filter(|e| *e > 0) else {
        return Err(invalid(format!(": No ending delimiter '{close}' found")));
    };
    let body = &pattern[open.len_utf8()..end];
    let flags = &pattern[end + close.len_utf8()..];
    let mut prefix = String::new();
    for f in flags.chars() {
        match f {
            'i' | 'm' | 's' | 'x' => prefix.push(f),
            'u' | 'D' | 'U' | 'S' | 'A' => {}
            other => return Err(invalid(format!(": Unknown modifier '{other}'"))),
        }
    }
    let (options, body) = verbs::leading_verbs(body)?;
    let mut source = String::new();
    if !prefix.is_empty() {
        source.push_str(&format!("(?{prefix})"));
    }
    source.push_str(&translate::translate(body)?);
    if let Some(limit) = options.match_limit {
        match budget::is_match(&source, subject, limit) {
            Ok(Ok(found)) => return Ok(found),
            Ok(Err(budget::LimitExhausted)) => return Err(limit_error(pattern)),
            // Constructs only `fancy-regex` can run (backreferences, lookaround) keep its own
            // backtrack counter, set to the same limit.
            Err(e) if e.kind() != crate::error::ErrorKind::NotImplemented => return Err(e),
            Err(_) => {}
        }
    }
    let limit = options.match_limit.unwrap_or(DEFAULT_BACKTRACK_LIMIT);
    let re = fancy_regex::RegexBuilder::new(&source)
        .backtrack_limit(limit)
        .build()
        .map_err(|e| invalid(format!(": {e}")))?;
    match re.is_match(subject) {
        Ok(m) => Ok(m),
        Err(RegexError::RuntimeError(RuntimeError::BacktrackLimitExceeded)) => {
            Err(limit_error(pattern))
        }
        Err(e) => Err(Error::runtime(format!(
            "Regexp \"{pattern}\" passed to \"matches\" failed: {e}."
        ))),
    }
}

fn limit_error(pattern: &str) -> Error {
    Error::runtime(format!(
        "Regexp \"{pattern}\" passed to \"matches\" failed: Backtrack limit exhausted."
    ))
}

#[cfg(test)]
mod tests;
