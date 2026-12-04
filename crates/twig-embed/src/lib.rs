//! Compile-time template embedding for `twig-rs` (use it through `twig_rs::embed`, feature
//! `embed`). Only `proc_macro` from std is used: no `syn`, `quote` or `proc-macro2`.
//!
//! [`embed_dir!`] takes one string literal, a directory relative to the calling crate's
//! `CARGO_MANIFEST_DIR`, and expands to a sorted `&[(&str, &str)]` of `(name, code)` for every
//! `*.twig` file below it. Names are relative to the directory and always use `/`. Every file is
//! pulled in with `include_str!` and an absolute path, so rustc tracks each existing file.
//! Adding or removing a file needs a rebuild trigger, see `docs/embedding.md`.

mod scan;

use proc_macro::{Delimiter, Literal, TokenStream, TokenTree};
use std::path::PathBuf;

/// `embed_dir!("templates")`: `&'static [(&'static str, &'static str)]`, sorted by name.
#[proc_macro]
pub fn embed_dir(input: TokenStream) -> TokenStream {
    match expand(input) {
        Ok(ts) => ts,
        Err(message) => compile_error(&message),
    }
}

fn expand(input: TokenStream) -> Result<TokenStream, String> {
    let rel = string_literal(input)?;
    let manifest = std::env::var_os("CARGO_MANIFEST_DIR")
        .map(PathBuf::from)
        .ok_or("CARGO_MANIFEST_DIR is not set (is this running under cargo?)")?;
    let dir = manifest.join(&rel);
    if !dir.is_dir() {
        return Err(format!(
            "template directory `{}` does not exist",
            dir.display()
        ));
    }
    let files =
        scan::twig_files(&dir).map_err(|e| format!("cannot read `{}`: {e}", dir.display()))?;
    let mut out = String::from("&[");
    for (name, path) in &files {
        let abs = path
            .to_str()
            .ok_or_else(|| format!("non-UTF-8 path `{}`", path.display()))?;
        out.push_str(&format!("({name:?}, include_str!({abs:?})),"));
    }
    out.push(']');
    out.parse()
        .map_err(|_| "internal error: generated code does not parse".to_owned())
}

/// The value of a single string literal token (also `r"..."`), possibly wrapped in an invisible
/// group (`macro_rules!` forwards a `$dir:literal` that way).
fn string_literal(input: TokenStream) -> Result<String, String> {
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

fn unquote(lit: &Literal) -> Result<String, String> {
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
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('\\') => out.push('\\'),
            Some('"') => out.push('"'),
            Some('\'') => out.push('\''),
            _ => return Err("only the escapes \\\\ and \\\" are supported in the path".to_owned()),
        }
    }
    Ok(out)
}

fn compile_error(message: &str) -> TokenStream {
    format!("::core::compile_error!({message:?})")
        .parse()
        .unwrap_or_default()
}
