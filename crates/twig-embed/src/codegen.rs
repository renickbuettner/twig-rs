//! Code shared by the derives: struct-level options and the pieces of generated source.

use crate::attrs;
use crate::error::Error;
use crate::parse::Item;

/// `#[twig(crate = "path")]` on the struct, default `::twig_rs`.
pub fn krate(item: &Item) -> Result<String, Error> {
    let mut path = "::twig_rs".to_owned();
    for m in attrs::metas(&item.attrs, "twig")? {
        if m.key == "crate" {
            path = m.string()?.to_owned();
        } else {
            return Err(Error::new(
                m.span,
                format!("unknown struct option `{}`; expected `crate`", m.key),
            ));
        }
    }
    Ok(path)
}

/// `impl<decl> {trait_path} for Name<uses> where ..., T: ToValue` (the trait path may be empty
/// for an inherent impl, then `for` is left out).
pub fn impl_header(item: &Item, krate: &str, trait_path: &str) -> String {
    let g = &item.generics;
    let decl = if g.decl.is_empty() {
        String::new()
    } else {
        format!("<{}>", g.decl)
    };
    let uses = if g.uses.is_empty() {
        String::new()
    } else {
        format!("<{}>", g.uses)
    };
    let mut preds = g.predicates.trim().trim_end_matches(',').to_owned();
    for t in &g.type_params {
        if !preds.is_empty() {
            preds.push_str(", ");
        }
        preds.push_str(&format!("{t}: {krate}::ToValue"));
    }
    let wh = if preds.is_empty() {
        String::new()
    } else {
        format!(" where {preds}")
    };
    let target = if trait_path.is_empty() {
        format!("{}{uses}", item.name)
    } else {
        format!("{trait_path} for {}{uses}", item.name)
    };
    format!("#[automatically_derived] impl{decl} {target}{wh}")
}

/// The statements that fill `__array` from the fields of `self`.
pub fn fill_array(item: &Item, krate: &str) -> String {
    let mut out = String::new();
    for f in item.fields.iter().filter(|f| !f.skip) {
        if f.flatten {
            out.push_str(&format!(
                "{krate}::value::__private::flatten(&mut __array, &self.{});",
                f.ident
            ));
        } else {
            out.push_str(&format!(
                "__array.insert_str({:?}, {krate}::ToValue::to_value(&self.{}));",
                f.key, f.ident
            ));
        }
    }
    out
}

/// `{ let mut __array = Array::with_capacity(n); ...; __array }` as the body of a method.
pub fn array_body(item: &Item, krate: &str) -> String {
    let n = item.fields.iter().filter(|f| !f.skip).count();
    format!(
        "let mut __array = {krate}::Array::with_capacity({n}); {} __array",
        fill_array(item, krate)
    )
}
