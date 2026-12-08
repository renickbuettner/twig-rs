//! `#[derive(Template)]`: a struct with a template of its own.
//!
//! `#[template(path = "page.twig")]` is resolved next to the Rust file that contains the struct
//! (`Span::local_file`, stable since Rust 1.88), then below `<CARGO_MANIFEST_DIR>/templates`.
//! `#[template(source = "...")]` embeds the text. `name = "..."` sets the template name.

use crate::attrs::{self, Meta};
use crate::codegen::{array_body, impl_header, krate};
use crate::error::Error;
use crate::parse::{self, Item};
use proc_macro::{Span, TokenStream};
use std::path::{Path, PathBuf};

enum Origin {
    Path(String, Span),
    Inline(String),
}

struct Spec {
    origin: Origin,
    name: Option<String>,
}

pub fn expand(input: TokenStream) -> Result<TokenStream, Error> {
    let item = parse::item(input, "Template")?;
    let k = krate(&item)?;
    let spec = spec(&item)?;
    let desc = match &spec.origin {
        Origin::Path(path, span) => {
            let abs = resolve(path, item.name_span, *span)?;
            let abs = abs
                .to_str()
                .ok_or_else(|| Error::new(*span, "the template path is not valid UTF-8"))?
                .to_owned();
            let name = spec.name.clone().unwrap_or_else(|| path.clone());
            let desc = format!(
                "#[cfg(debug_assertions)] static DESC: {k}::derive::TemplateDesc = \
                 {k}::derive::TemplateDesc::reloading({name:?}, {abs:?}, include_str!({abs:?}), {abs:?}); \
                 #[cfg(not(debug_assertions))] static DESC: {k}::derive::TemplateDesc = \
                 {k}::derive::TemplateDesc::embedded({name:?}, {abs:?}, include_str!({abs:?}));"
            );
            desc
        }
        Origin::Inline(code) => {
            let name = spec.name.clone().unwrap_or_else(|| item.name.clone());
            let key = format!("::{}", item.name);
            let desc = format!(
                "static DESC: {k}::derive::TemplateDesc = {k}::derive::TemplateDesc::embedded(\
                 {name:?}, ::core::concat!(::core::module_path!(), {key:?}), {code:?});"
            );
            desc
        }
    };
    let trait_impl = impl_header(&item, &k, &format!("{k}::derive::DerivedTemplate"));
    let inherent = impl_header(&item, &k, "");
    let body = array_body(&item, &k);
    let code = format!(
        "{trait_impl} {{ \
           fn template() -> &'static {k}::derive::TemplateDesc {{ {desc} &DESC }} \
           fn context(&self) -> {k}::Array {{ {body} }} \
         }} \
         {inherent} {{ \
           /// Renders the template with this struct as the context.\n \
           pub fn render(&self, env: &{k}::Environment) -> ::core::result::Result<::std::string::String, {k}::Error> {{ \
             {k}::derive::render(env, self) }} \
           /// Like `render`, writing to `out`.\n \
           pub fn render_to<__W: ::core::fmt::Write>(&self, env: &{k}::Environment, out: &mut __W) \
             -> ::core::result::Result<(), {k}::Error> {{ {k}::derive::render_to(env, self, out) }} \
         }}"
    );
    code.parse().map_err(|_| {
        Error::new(
            item.name_span,
            "internal error in #[derive(Template)]: generated code does not parse",
        )
    })
}

fn spec(item: &Item) -> Result<Spec, Error> {
    let metas = attrs::metas(&item.attrs, "template")?;
    let mut origin: Option<Origin> = None;
    let mut name = None;
    for m in &metas {
        match m.key.as_str() {
            "path" | "source" if origin.is_some() => {
                return Err(Error::new(m.span, "use exactly one of `path` and `source`"));
            }
            "path" => origin = Some(Origin::Path(m.string()?.to_owned(), m.value_span)),
            "source" => origin = Some(Origin::Inline(m.string()?.to_owned())),
            "name" => name = Some(m.string()?.to_owned()),
            other => return Err(unknown(m, other)),
        }
    }
    let origin = origin.ok_or_else(|| {
        Error::new(
            item.name_span,
            "#[derive(Template)] needs `#[template(path = \"file.twig\")]` or `#[template(source = \"...\")]`",
        )
    })?;
    Ok(Spec { origin, name })
}

fn unknown(m: &Meta, key: &str) -> Error {
    Error::new(
        m.span,
        format!("unknown template option `{key}`; expected `path`, `source` or `name`"),
    )
}

/// The file `path` refers to: next to the Rust file of the struct first, then below
/// `<CARGO_MANIFEST_DIR>/templates`.
fn resolve(path: &str, struct_span: Span, path_span: Span) -> Result<PathBuf, Error> {
    let mut tried: Vec<PathBuf> = Vec::new();
    if let Some(dir) = source_dir(struct_span) {
        tried.push(dir.join(path));
    }
    if let Some(manifest) = std::env::var_os("CARGO_MANIFEST_DIR") {
        tried.push(Path::new(&manifest).join("templates").join(path));
    }
    if let Some(found) = tried.iter().find(|p| p.is_file()) {
        return Ok(found.clone());
    }
    let list: Vec<String> = tried.iter().map(|p| format!("`{}`", p.display())).collect();
    Err(Error::new(
        path_span,
        format!(
            "template file `{path}` not found; looked at {}",
            if list.is_empty() {
                "nothing (the source location is unknown and CARGO_MANIFEST_DIR is not set)"
                    .to_owned()
            } else {
                list.join(", ")
            }
        ),
    ))
}

/// The directory of the `.rs` file containing `span`, absolute. rustc reports the path as it was
/// given on its command line: relative to its working directory (cargo: the workspace root).
fn source_dir(span: Span) -> Option<PathBuf> {
    let file = span.local_file()?;
    let abs = if file.is_absolute() {
        file
    } else {
        std::env::current_dir().ok()?.join(file)
    };
    abs.parent().map(Path::to_path_buf)
}
