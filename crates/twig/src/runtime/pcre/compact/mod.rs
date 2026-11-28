//! A compact backtracking PCRE matcher for `matches` (used when Cargo feature `pcre-fancy` is
//! off, i.e. in the `twig-wasm` artifacts, where `fancy-regex` and `regex-syntax` with their
//! Unicode tables cost over 300 KB gzip).
//!
//! Supported: literals, `. ^ $`, classes (ranges, `\d \w \s \h \v`, POSIX `[:alpha:]`, `\p{..}`
//! for a few properties), greedy, lazy and possessive quantifiers (`* + ? {n,m}`), capture,
//! named, non-capturing and atomic groups, alternation, `\b \B \A \z \Z`, backreferences
//! (`\1`, `\g{n}`, `\k<name>`), lookahead and fixed-length lookbehind, inline flags
//! `(?imsx-imsx)`, flags `i m s x`, `\Q..\E`, `\xhh`, `\x{..}`, `\n \t ...`, `(*FAIL)`.
//!
//! Not implemented (reported as `NotImplemented`): recursion, conditionals, branch reset,
//! `\R \X \C \G \K`, backtracking verbs other than `(*FAIL)`, Unicode properties and scripts
//! beyond `L Lu Ll N Nd Han`. Case-insensitive matching and `\w` use `core`'s char tables
//! (see [`uni`]). Matching is by backtracking with PCRE's priority order, so atomic groups,
//! possessive quantifiers and lookarounds behave like PCRE; the budget counts backtracks and
//! defaults to PHP's `pcre.backtrack_limit`.

mod ast;
mod class;
mod compile;
mod escape;
mod parser;
mod uni;
mod vm;

use super::{DEFAULT_BACKTRACK_LIMIT, Request, invalid, limit_error};
use crate::error::Error;
use parser::Fail;

pub(super) fn run(req: &Request<'_>) -> Result<bool, Error> {
    let parsed = parser::parse(req.body, req.flags).map_err(|f| to_error(req.pattern, f))?;
    let prog =
        compile::compile(&parsed.node, parsed.groups).map_err(|f| to_error(req.pattern, f))?;
    let limit = req.match_limit.unwrap_or(DEFAULT_BACKTRACK_LIMIT);
    vm::is_match(&prog, req.subject, limit).map_err(|vm::Limit| limit_error(req.pattern))
}

fn to_error(pattern: &str, fail: Fail) -> Error {
    match fail {
        Fail::Syntax(msg, at) => invalid(pattern, format!(": {msg} at offset {at}")),
        Fail::Invalid(msg) => invalid(pattern, format!(": {msg}")),
        Fail::Unsupported(what) => Error::not_implemented(what),
    }
}

#[cfg(test)]
mod tests;
