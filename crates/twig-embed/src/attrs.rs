//! `#[twig(...)]` and `#[template(...)]` attributes: `key`, `key = "literal"`, comma separated.

use crate::error::Error;
use crate::literal;
use proc_macro::{Delimiter, Span, TokenTree};

/// One `key` or `key = "value"` entry.
pub struct Meta {
    pub key: String,
    pub span: Span,
    pub value: Option<String>,
    pub value_span: Span,
}

/// The entries of every `#[name(...)]` attribute in `attrs` (each a `[...]` group).
pub fn metas(attrs: &[TokenTree], name: &str) -> Result<Vec<Meta>, Error> {
    let mut out = Vec::new();
    for attr in attrs {
        let TokenTree::Group(group) = attr else {
            continue;
        };
        let mut inner = group.stream().into_iter();
        match inner.next() {
            Some(TokenTree::Ident(i)) if i.to_string() == name => {}
            _ => continue,
        }
        match inner.next() {
            Some(TokenTree::Group(args)) if args.delimiter() == Delimiter::Parenthesis => {
                parse_args(&args.stream().into_iter().collect::<Vec<_>>(), &mut out)?;
            }
            Some(other) => {
                return Err(Error::new(
                    other.span(),
                    format!("expected `#[{name}(...)]`"),
                ));
            }
            None => {
                return Err(Error::new(
                    group.span(),
                    format!("expected `#[{name}(...)]`"),
                ));
            }
        }
    }
    Ok(out)
}

fn parse_args(tokens: &[TokenTree], out: &mut Vec<Meta>) -> Result<(), Error> {
    let mut i = 0;
    while i < tokens.len() {
        let TokenTree::Ident(key) = &tokens[i] else {
            return Err(Error::new(tokens[i].span(), "expected an attribute name"));
        };
        let mut meta = Meta {
            key: key.to_string(),
            span: key.span(),
            value: None,
            value_span: key.span(),
        };
        i += 1;
        if matches!(tokens.get(i), Some(TokenTree::Punct(p)) if p.as_char() == '=') {
            let Some(TokenTree::Literal(lit)) = tokens.get(i + 1) else {
                let at = tokens.get(i).map_or(meta.span, TokenTree::span);
                return Err(Error::new(at, "expected a string literal after `=`"));
            };
            meta.value = Some(literal::unquote(lit).map_err(|m| Error::new(lit.span(), m))?);
            meta.value_span = lit.span();
            i += 2;
        }
        out.push(meta);
        match tokens.get(i) {
            None => {}
            Some(TokenTree::Punct(p)) if p.as_char() == ',' => i += 1,
            Some(other) => return Err(Error::new(other.span(), "expected `,`")),
        }
    }
    Ok(())
}

impl Meta {
    /// The string value; an error when the entry has none.
    pub fn string(&self) -> Result<&str, Error> {
        self.value.as_deref().ok_or_else(|| {
            Error::new(
                self.span,
                format!("`{}` needs a value: `{} = \"...\"`", self.key, self.key),
            )
        })
    }

    /// An error when the entry has a value (for flags such as `skip`).
    pub fn flag(&self) -> Result<(), Error> {
        match self.value {
            None => Ok(()),
            Some(_) => Err(Error::new(
                self.value_span,
                format!("`{}` takes no value", self.key),
            )),
        }
    }
}
