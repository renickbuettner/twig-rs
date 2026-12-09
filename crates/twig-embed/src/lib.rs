//! Proc macros for `twig-rs`: template embedding (`embed_dir!`, feature `embed`) and the
//! `ToValue` / `Template` derives (feature `derive`, see `docs/derive.md`). Only std's `proc_macro` is used.
//! `embed_dir!` expands to a sorted `&[(name, code)]` of every `*.twig` file below a crate-relative
//! directory, each pulled in with `include_str!`. Adding or removing files needs a rebuild trigger, see `docs/embedding.md`.
#![warn(missing_docs)]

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

/// `#[derive(ToValue)]` for structs with named fields (re-exported as `twig_rs::ToValue`).
/// Field options: `rename = "x"`, `skip`, `flatten`; struct option `crate = "path"`.
#[proc_macro_derive(ToValue, attributes(twig))]
pub fn derive_to_value(input: TokenStream) -> TokenStream {
    to_value::expand(input).unwrap_or_else(error::Error::into_stream)
}

/// `#[derive(Template)]` with `#[template(path = "page.twig")]` or `#[template(source = "...")]`
/// (optionally `name = "..."`). Adds `render` and `render_to`; re-exported as `twig_rs::Template`.
#[proc_macro_derive(Template, attributes(template, twig))]
pub fn derive_template(input: TokenStream) -> TokenStream {
    template::expand(input).unwrap_or_else(error::Error::into_stream)
}
