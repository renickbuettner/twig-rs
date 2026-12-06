//! Dependency-free backtracking PCRE matcher for `matches` when `pcre-fancy` is off (`twig-wasm`,
//! where `fancy-regex` and its Unicode tables cost over 300 KB gzip).
//!
//! Supports the subset templates use (classes, quantifiers, groups, backreferences, lookaround,
//! inline flags); everything else is `NotImplemented`. Backtracking follows PCRE's priority order.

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
