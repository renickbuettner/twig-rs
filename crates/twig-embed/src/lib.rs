//! Proc macros for `twig-rs`: compile-time template embedding (`twig_rs::embed`, feature `embed`)
//! and `#[derive(ToValue)]` / `#[derive(Template)]` (feature `derive`, see `docs/derive.md`). Only `proc_macro` from std is used: no `syn`,
//! `quote` or `proc-macro2`.
//!
//! [`embed_dir!`] takes one string literal, a directory relative to the calling crate's
//! `CARGO_MANIFEST_DIR`, and expands to a sorted `&[(&str, &str)]` of `(name, code)` for every
//! `*.twig` file below it. Names are relative to the directory and always use `/`. Every file is
//! pulled in with `include_str!` and an absolute path, so rustc tracks each existing file.
//! Adding or removing a file needs a rebuild trigger, see `docs/embedding.md`.

mod attrs;
mod codegen;
mod error;
mod literal;
mod parse;
mod scan;
mod template;
mod to_value;

use proc_macro::TokenStream;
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
    let rel = literal::string_literal(input)?;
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

fn compile_error(message: &str) -> TokenStream {
    format!("::core::compile_error!({message:?})")
        .parse()
        .unwrap_or_default()
}

/// `#[derive(ToValue)]` for a struct with named fields: `impl ToValue` and
/// `pub fn to_array(&self) -> Array`. Field options: `#[twig(rename = "x")]`, `#[twig(skip)]`,
/// `#[twig(flatten)]`; struct option `#[twig(crate = "path")]`. Re-exported as `twig_rs::ToValue`.
#[proc_macro_derive(ToValue, attributes(twig))]
pub fn derive_to_value(input: TokenStream) -> TokenStream {
    to_value::expand(input).unwrap_or_else(error::Error::into_stream)
}

/// `#[derive(Template)]` with `#[template(path = "page.twig")]` or `#[template(source = "...")]`
/// (and optionally `name = "..."`): implements `twig_rs::derive::DerivedTemplate` and adds
/// `render(&self, env)` and `render_to(&self, env, out)`. Field options as for `ToValue`.
/// Re-exported as `twig_rs::Template`.
#[proc_macro_derive(Template, attributes(template, twig))]
pub fn derive_template(input: TokenStream) -> TokenStream {
    template::expand(input).unwrap_or_else(error::Error::into_stream)
}
