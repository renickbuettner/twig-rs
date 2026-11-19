//! A parser for the PHP-literal subset used by `--DATA--` and `--CONFIG--` sections.
//!
//! Supported: scalars, arrays, a few well-known constants and `new` for `Twig\Markup`,
//! `ArrayObject`, `ArrayIterator` and `stdClass`. Anything else (closures, helper
//! classes, `$twig`) is reported as [`Unsupported`] so the runner can skip the fixture
//! with a precise reason instead of faking the value.

pub mod export;
mod lexer;
pub mod objects;

pub use objects::PhpObject;

use lexer::{Lexer, Tok};
use std::sync::Arc;
use twig_rs::{Array, Key, Markup, Value};

/// A construct the literal parser cannot evaluate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unsupported(pub String);

type Result<T> = std::result::Result<T, Unsupported>;

fn unsupported<T>(what: impl Into<String>) -> Result<T> {
    Err(Unsupported(what.into()))
}

/// Parses `return <expr>;` (the `return` and the final `;` are optional).
pub fn parse(source: &str) -> Result<Value> {
    let mut p = Parser {
        lex: Lexer::new(source),
    };
    if p.lex.peek()? == Tok::Ident("return".into()) {
        p.lex.next()?;
    }
    let v = p.expr()?;
    if p.lex.peek()? == Tok::Semi {
        p.lex.next()?;
    }
    match p.lex.peek()? {
        Tok::Eof => Ok(v),
        other => unsupported(format!("trailing code {other:?}")),
    }
}

struct Parser<'a> {
    lex: Lexer<'a>,
}

impl Parser<'_> {
    fn expr(&mut self) -> Result<Value> {
        let mut left = self.primary()?;
        while self.lex.peek()? == Tok::Dot {
            self.lex.next()?;
            let right = self.primary()?;
            left = Value::from(format!("{}{}", as_text(&left)?, as_text(&right)?));
        }
        Ok(left)
    }

    fn primary(&mut self) -> Result<Value> {
        match self.lex.next()? {
            Tok::Str(s) => Ok(Value::from(s)),
            Tok::Int(i) => Ok(Value::Int(i)),
            Tok::Float(f) => Ok(Value::Float(f)),
            Tok::Minus => match self.primary()? {
                Value::Int(i) => Ok(i
                    .checked_neg()
                    .map_or(Value::Float(-(i as f64)), Value::Int)),
                Value::Float(f) => Ok(Value::Float(-f)),
                _ => unsupported("negation of a non-number"),
            },
            Tok::LBracket => self.array(Tok::RBracket),
            Tok::Ident(name) if name == "array" && self.lex.peek()? == Tok::LParen => {
                self.lex.next()?;
                self.array(Tok::RParen)
            }
            Tok::Ident(name) if name == "new" => self.new_object(),
            Tok::Ident(name) => constant(&name),
            other => unsupported(format!("token {other:?}")),
        }
    }

    fn array(&mut self, close: Tok) -> Result<Value> {
        let mut out = Array::new();
        loop {
            if self.lex.peek()? == close {
                self.lex.next()?;
                return Ok(Value::array(out));
            }
            let first = self.expr()?;
            if self.lex.peek()? == Tok::Arrow {
                self.lex.next()?;
                let value = self.expr()?;
                let key = Key::from_value(&first).ok_or_else(|| Unsupported("array key".into()))?;
                out.insert(key, value);
            } else {
                out.push(first);
            }
            match self.lex.next()? {
                Tok::Comma => {}
                t if t == close => return Ok(Value::array(out)),
                other => return unsupported(format!("array separator {other:?}")),
            }
        }
    }

    fn new_object(&mut self) -> Result<Value> {
        let Tok::Ident(class) = self.lex.next()? else {
            return unsupported("new with a dynamic class");
        };
        let mut args = Vec::new();
        if self.lex.peek()? == Tok::LParen {
            self.lex.next()?;
            while self.lex.peek()? != Tok::RParen {
                args.push(self.expr()?);
                if self.lex.peek()? == Tok::Comma {
                    self.lex.next()?;
                }
            }
            self.lex.next()?;
        }
        let class = class.trim_start_matches('\\');
        match class {
            "Twig\\Markup" => {
                let content = args.first().map(as_text).transpose()?.unwrap_or_default();
                let markup = match args.get(2) {
                    Some(Value::Array(a)) => {
                        let strategies: Vec<String> =
                            a.values().map(as_text).collect::<Result<_>>()?;
                        let refs: Vec<&str> = strategies.iter().map(String::as_str).collect();
                        Markup::safe_for(content, &refs)
                    }
                    _ => Markup::new(content),
                };
                Ok(Value::Markup(Arc::new(markup)))
            }
            "ArrayObject" | "ArrayIterator" => {
                let items = match args.into_iter().next() {
                    Some(Value::Array(a)) => (*a).clone(),
                    None => Array::new(),
                    Some(_) => return unsupported(format!("{class} of a non-array")),
                };
                Ok(Value::Object(Arc::new(PhpObject::collection(class, items))))
            }
            "stdClass" => Ok(Value::Object(Arc::new(PhpObject::plain("stdClass")))),
            other => unsupported(format!("class {other}")),
        }
    }
}

fn as_text(v: &Value) -> Result<String> {
    match v {
        Value::Str(s) => Ok(s.to_string()),
        Value::Int(i) => Ok(i.to_string()),
        _ => unsupported("non-string operand"),
    }
}

fn constant(name: &str) -> Result<Value> {
    Ok(match name.trim_start_matches('\\') {
        "true" | "TRUE" => Value::Bool(true),
        "false" | "FALSE" => Value::Bool(false),
        "null" | "NULL" => Value::Null,
        "DATE_W3C" => Value::str("Y-m-d\\TH:i:sP"),
        "DATE_ATOM" => Value::str("Y-m-d\\TH:i:sP"),
        "PHP_INT_MAX" => Value::Int(i64::MAX),
        "PHP_INT_MIN" => Value::Int(i64::MIN),
        "PHP_EOL" => Value::str("\n"),
        "INF" => Value::Float(f64::INFINITY),
        "NAN" => Value::Float(f64::NAN),
        other => return unsupported(format!("constant {other}")),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn show(src: &str) -> String {
        match parse(src) {
            Ok(v) => format!("{v:?}"),
            Err(Unsupported(m)) => format!("unsupported: {m}"),
        }
    }

    #[test]
    fn scalars_and_arrays() {
        assert_eq!(show("return 5;"), "Int(5)");
        assert_eq!(show("return -2.5"), "Float(-2.5)");
        assert_eq!(show("return null"), "Null");
        assert!(show("return ['a' => 1, 'b' => [true, false]]").contains("Bool(true)"));
        assert!(show("return array(1, 2,)").contains("Int(2)"));
        assert!(show("return ['a' . 'b' => 1]").contains("\"ab\""));
    }

    #[test]
    fn objects() {
        assert!(show("return new \\Twig\\Markup('<b>', 'UTF-8', ['html'])").contains("Markup"));
        assert!(show("return ['a' => new \\ArrayObject([1, 2])]").contains("ArrayObject"));
        assert!(show("return new stdClass()").contains("stdClass"));
        assert!(show("return new Foo()").starts_with("unsupported: class Foo"));
    }

    #[test]
    fn unsupported_code() {
        assert!(show("$twig->load('a')").starts_with("unsupported"));
        assert!(show("return [1] ; echo 2;").starts_with("unsupported"));
        assert!(show("return SOME_CONST").starts_with("unsupported: constant"));
        assert_eq!(show("return DATE_W3C"), "Str(\"Y-m-d\\\\TH:i:sP\")");
    }
}
