//! The `fancy-regex` engine behind `matches` (feature `pcre-fancy`), via [`super::translate`].

use super::{DEFAULT_BACKTRACK_LIMIT, Request, budget, invalid, limit_error, translate};
use crate::error::Error;
use fancy_regex::{Error as RegexError, RuntimeError};

pub(super) fn run(req: &Request<'_>) -> Result<bool, Error> {
    let pattern = req.pattern;
    let mut source = String::new();
    if !req.flags.is_empty() {
        source.push_str(&format!("(?{})", req.flags));
    }
    source.push_str(&translate::translate(req.body)?);
    if let Some(limit) = req.match_limit {
        match budget::is_match(&source, req.subject, limit) {
            Ok(Ok(found)) => return Ok(found),
            Ok(Err(budget::LimitExhausted)) => return Err(limit_error(pattern)),
            // Constructs only `fancy-regex` can run (backreferences, lookaround) keep its own
            // backtrack counter, set to the same limit.
            Err(e) if e.kind() != crate::error::ErrorKind::NotImplemented => return Err(e),
            Err(_) => {}
        }
    }
    let limit = req.match_limit.unwrap_or(DEFAULT_BACKTRACK_LIMIT);
    let re = fancy_regex::RegexBuilder::new(&source)
        .backtrack_limit(limit)
        .build()
        .map_err(|e| invalid(pattern, format!(": {e}")))?;
    match re.is_match(req.subject) {
        Ok(m) => Ok(m),
        Err(RegexError::RuntimeError(RuntimeError::BacktrackLimitExceeded)) => {
            Err(limit_error(pattern))
        }
        Err(e) => Err(Error::runtime(format!(
            "Regexp \"{pattern}\" passed to \"matches\" failed: {e}."
        ))),
    }
}
