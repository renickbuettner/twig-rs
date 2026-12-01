//! A hand-written parser for the part of a struct definition the derives need: the attributes
//! on the struct and its fields, the name, the generics, the `where` clause and the names of
//! named fields. Field types are not read; the generated code never names them.

use crate::attrs::{self, Meta};
use crate::error::Error;
use proc_macro::{Delimiter, Spacing, Span, TokenStream, TokenTree};

/// Everything the code generators read from the input.
pub struct Item {
    pub name: String,
    pub name_span: Span,
    /// Raw `[...]` groups of the struct's outer attributes.
    pub attrs: Vec<TokenTree>,
    pub generics: Generics,
    pub fields: Vec<Field>,
}

/// `<'a, T: Bound = Default, const N: usize> where ...`, split for `impl` headers.
#[derive(Default)]
pub struct Generics {
    /// The parameters as declared in an `impl<...>` (defaults removed).
    pub decl: String,
    /// The parameters as used in `Name<...>`.
    pub uses: String,
    /// Names of the type parameters (they get a `ToValue` bound).
    pub type_params: Vec<String>,
    /// The user's `where` predicates (no keyword).
    pub predicates: String,
}

/// A named field with its `#[twig(...)]` options.
pub struct Field {
    /// The identifier as written (`r#type` keeps its prefix, valid in `self.r#type`).
    pub ident: String,
    pub span: Span,
    /// The array key: `rename`, else the identifier without `r#`.
    pub key: String,
    pub skip: bool,
    pub flatten: bool,
}

/// Parses `input` (the item a derive macro received) as a struct with named fields.
/// `derive` is the macro name used in messages.
pub fn item(input: TokenStream, derive: &str) -> Result<Item, Error> {
    let tokens: Vec<TokenTree> = input.into_iter().collect();
    let mut pos = 0;
    let mut attrs = Vec::new();
    while let Some(group) = attribute(&tokens, &mut pos) {
        attrs.push(group);
    }
    visibility(&tokens, &mut pos);
    let keyword = match tokens.get(pos) {
        Some(TokenTree::Ident(i)) => i,
        other => return Err(at(other, &tokens, "expected `struct`")),
    };
    if keyword.to_string() != "struct" {
        return Err(Error::new(
            keyword.span(),
            format!("#[derive({derive})] supports structs with named fields only, not `{keyword}`"),
        ));
    }
    pos += 1;
    let (name, name_span) = match tokens.get(pos) {
        Some(TokenTree::Ident(i)) => (i.to_string(), i.span()),
        other => return Err(at(other, &tokens, "expected the struct name")),
    };
    pos += 1;
    let mut generics = Generics::default();
    if is_punct(tokens.get(pos), '<') {
        pos += 1;
        generics = parse_generics(&tokens, &mut pos)?;
    }
    if matches!(tokens.get(pos), Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Parenthesis)
    {
        return Err(not_named(&tokens[pos], derive, "a tuple struct"));
    }
    if is_ident(tokens.get(pos), "where") {
        pos += 1;
        let start = pos;
        while pos < tokens.len() && !is_body(&tokens[pos]) {
            pos += 1;
        }
        generics.predicates = stream(&tokens[start..pos]);
    }
    let body = match tokens.get(pos) {
        Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Brace => g.clone(),
        Some(other) => return Err(not_named(other, derive, "a unit or tuple struct")),
        None => return Err(Error::new(name_span, "expected a struct body `{ ... }`")),
    };
    let fields = parse_fields(&body.stream().into_iter().collect::<Vec<_>>())?;
    Ok(Item {
        name,
        name_span,
        attrs,
        generics,
        fields,
    })
}

fn not_named(at: &TokenTree, derive: &str, what: &str) -> Error {
    Error::new(
        at.span(),
        format!("#[derive({derive})] needs a struct with named fields, not {what}"),
    )
}

fn at(token: Option<&TokenTree>, all: &[TokenTree], message: &str) -> Error {
    let span = token
        .or(all.last())
        .map_or_else(Span::call_site, TokenTree::span);
    Error::new(span, message)
}

fn is_body(t: &TokenTree) -> bool {
    matches!(t, TokenTree::Group(g) if g.delimiter() != Delimiter::Bracket)
        || is_punct(Some(t), ';')
}

fn is_punct(t: Option<&TokenTree>, c: char) -> bool {
    matches!(t, Some(TokenTree::Punct(p)) if p.as_char() == c)
}

fn is_ident(t: Option<&TokenTree>, name: &str) -> bool {
    matches!(t, Some(TokenTree::Ident(i)) if i.to_string() == name)
}

fn stream(tokens: &[TokenTree]) -> String {
    tokens.iter().cloned().collect::<TokenStream>().to_string()
}

/// `#[...]` at `pos`: advances and returns the bracket group.
fn attribute(tokens: &[TokenTree], pos: &mut usize) -> Option<TokenTree> {
    if is_punct(tokens.get(*pos), '#')
        && let Some(group @ TokenTree::Group(g)) = tokens.get(*pos + 1)
        && g.delimiter() == Delimiter::Bracket
    {
        *pos += 2;
        return Some(group.clone());
    }
    None
}

/// `pub`, `pub(crate)`, `pub(in path)`.
fn visibility(tokens: &[TokenTree], pos: &mut usize) {
    if is_ident(tokens.get(*pos), "pub") {
        *pos += 1;
        if matches!(tokens.get(*pos), Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Parenthesis)
        {
            *pos += 1;
        }
    }
}

/// Splits at commas that are not inside `<...>` (groups are single tokens already). A `->`
/// does not close an angle bracket.
fn split_commas(tokens: &[TokenTree]) -> Vec<&[TokenTree]> {
    let mut parts = Vec::new();
    let mut depth = 0usize;
    let mut start = 0;
    let mut prev_joint_minus = false;
    for (i, token) in tokens.iter().enumerate() {
        if let TokenTree::Punct(p) = token {
            match p.as_char() {
                '<' => depth += 1,
                '>' if !prev_joint_minus => depth = depth.saturating_sub(1),
                ',' if depth == 0 => {
                    parts.push(&tokens[start..i]);
                    start = i + 1;
                }
                _ => {}
            }
            prev_joint_minus = p.as_char() == '-' && p.spacing() == Spacing::Joint;
        } else {
            prev_joint_minus = false;
        }
    }
    if start < tokens.len() {
        parts.push(&tokens[start..]);
    }
    parts
}

/// Reads the parameter list after `<` up to the matching `>` and leaves `pos` behind it.
fn parse_generics(tokens: &[TokenTree], pos: &mut usize) -> Result<Generics, Error> {
    let start = *pos;
    let mut depth = 1usize;
    let mut prev_joint_minus = false;
    while let Some(token) = tokens.get(*pos) {
        if let TokenTree::Punct(p) = token {
            match p.as_char() {
                '<' => depth += 1,
                '>' if !prev_joint_minus => depth -= 1,
                _ => {}
            }
            prev_joint_minus = p.as_char() == '-' && p.spacing() == Spacing::Joint;
        } else {
            prev_joint_minus = false;
        }
        if depth == 0 {
            break;
        }
        *pos += 1;
    }
    if depth != 0 {
        let span = tokens
            .get(start - 1)
            .map_or_else(Span::call_site, TokenTree::span);
        return Err(Error::new(span, "unclosed `<` in the generic parameters"));
    }
    let inner = &tokens[start..*pos];
    *pos += 1; // the closing `>`
    let mut g = Generics::default();
    let (mut decls, mut uses) = (Vec::new(), Vec::new());
    for param in split_commas(inner) {
        let param = strip_default(param);
        let used = match param.first() {
            Some(TokenTree::Punct(p)) if p.as_char() == '\'' => {
                format!("'{}", name_of(param.get(1)))
            }
            Some(TokenTree::Ident(i)) if i.to_string() == "const" => name_of(param.get(1)),
            Some(TokenTree::Ident(i)) => {
                g.type_params.push(i.to_string());
                i.to_string()
            }
            Some(other) => {
                return Err(Error::new(other.span(), "unsupported generic parameter"));
            }
            None => continue,
        };
        decls.push(stream(param));
        uses.push(used);
    }
    g.decl = decls.join(", ");
    g.uses = uses.join(", ");
    Ok(g)
}

fn name_of(t: Option<&TokenTree>) -> String {
    t.map(ToString::to_string).unwrap_or_default()
}

/// The parameter without `= default` (not allowed in an `impl` header).
fn strip_default(param: &[TokenTree]) -> &[TokenTree] {
    let mut depth = 0usize;
    let mut prev_joint_minus = false;
    for (i, token) in param.iter().enumerate() {
        if let TokenTree::Punct(p) = token {
            match p.as_char() {
                '<' => depth += 1,
                '>' if !prev_joint_minus => depth = depth.saturating_sub(1),
                '=' if depth == 0 => return &param[..i],
                _ => {}
            }
            prev_joint_minus = p.as_char() == '-' && p.spacing() == Spacing::Joint;
        } else {
            prev_joint_minus = false;
        }
    }
    param
}

fn parse_fields(tokens: &[TokenTree]) -> Result<Vec<Field>, Error> {
    let mut fields: Vec<Field> = Vec::new();
    for chunk in split_commas(tokens) {
        let mut pos = 0;
        let mut attrs = Vec::new();
        while let Some(group) = attribute(chunk, &mut pos) {
            attrs.push(group);
        }
        visibility(chunk, &mut pos);
        let Some(TokenTree::Ident(ident)) = chunk.get(pos) else {
            return Err(at(chunk.get(pos), chunk, "expected a field name"));
        };
        if !is_punct(chunk.get(pos + 1), ':') {
            return Err(at(
                chunk.get(pos + 1),
                chunk,
                "expected `:` and a field type",
            ));
        }
        let ident_text = ident.to_string();
        let mut field = Field {
            key: ident_text.trim_start_matches("r#").to_owned(),
            ident: ident_text,
            span: ident.span(),
            skip: false,
            flatten: false,
        };
        apply_options(&mut field, &attrs::metas(&attrs, "twig")?)?;
        if !field.skip
            && !field.flatten
            && let Some(first) = fields
                .iter()
                .find(|f| !f.skip && !f.flatten && f.key == field.key)
        {
            return Err(Error::new(
                field.span,
                format!(
                    "the key `{}` is already used by field `{}`",
                    field.key, first.ident
                ),
            ));
        }
        fields.push(field);
    }
    Ok(fields)
}

fn apply_options(field: &mut Field, metas: &[Meta]) -> Result<(), Error> {
    let mut renamed = false;
    for m in metas {
        match m.key.as_str() {
            "rename" => {
                field.key = m.string()?.to_owned();
                renamed = true;
            }
            "skip" => {
                m.flag()?;
                field.skip = true;
            }
            "flatten" => {
                m.flag()?;
                field.flatten = true;
            }
            other => {
                return Err(Error::new(
                    m.span,
                    format!(
                        "unknown field option `{other}`; expected `rename`, `skip` or `flatten`"
                    ),
                ));
            }
        }
    }
    if field.flatten && (renamed || field.skip) {
        let m = &metas[metas.len() - 1];
        return Err(Error::new(
            m.span,
            "`flatten` cannot be combined with `rename` or `skip`",
        ));
    }
    Ok(())
}
