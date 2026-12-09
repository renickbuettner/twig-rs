//! Helpers shared by the golden tests: the value `repr` format of the PHP oracle.
#![allow(dead_code)]

pub mod golden_cases;

use std::sync::Arc;
use twig_rs::value::php::float_repr;
use twig_rs::{Array, Key, Value};

/// Mirrors `php_repr()` of `tools/php-oracle/semantics.php`.
pub fn repr(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Int(i) => format!("i:{i}"),
        Value::Float(f) => format!("f:{}", float_repr(*f, true)),
        Value::Str(s) => format!("s:{}", json_string(s)),
        Value::Array(a) => {
            let parts: Vec<String> = a
                .iter()
                .map(|(k, v)| {
                    let key = match k {
                        Key::Int(i) => format!("i:{i}"),
                        Key::Str(s) => format!("s:{}", json_string(s)),
                    };
                    format!("{key}=>{}", repr(v))
                })
                .collect();
            format!("[{}]", parts.join(","))
        }
        Value::Markup(_) => "o:Twig\\Markup".into(),
        Value::Object(o) => format!("o:{}", o.type_name()),
    }
}

fn json_string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Parses a repr back into a value (pool entries only: no objects).
pub fn parse_repr(s: &str) -> Value {
    let mut p = Parser {
        b: s.as_bytes(),
        i: 0,
    };
    p.value()
}

struct Parser<'a> {
    b: &'a [u8],
    i: usize,
}

impl Parser<'_> {
    fn rest(&self) -> &str {
        std::str::from_utf8(&self.b[self.i..]).unwrap_or("")
    }

    fn eat(&mut self, t: &str) -> bool {
        if self.rest().starts_with(t) {
            self.i += t.len();
            true
        } else {
            false
        }
    }

    fn token(&mut self) -> String {
        let start = self.i;
        while self.i < self.b.len() && !matches!(self.b[self.i], b',' | b']' | b'=') {
            self.i += 1;
        }
        String::from_utf8_lossy(&self.b[start..self.i]).into_owned()
    }

    fn string(&mut self) -> String {
        let start = self.i;
        self.i += 1;
        while self.b[self.i] != b'"' {
            if self.b[self.i] == b'\\' {
                self.i += 1;
            }
            self.i += 1;
        }
        self.i += 1;
        serde_like_unescape(std::str::from_utf8(&self.b[start..self.i]).unwrap_or("\"\""))
    }

    fn value(&mut self) -> Value {
        if self.eat("null") {
            return Value::Null;
        }
        if self.eat("true") {
            return Value::Bool(true);
        }
        if self.eat("false") {
            return Value::Bool(false);
        }
        if self.eat("i:") {
            return Value::Int(self.token().parse().expect("int"));
        }
        if self.eat("f:") {
            let t = self.token();
            return Value::Float(match t.as_str() {
                "INF" => f64::INFINITY,
                "-INF" => f64::NEG_INFINITY,
                "NAN" => f64::NAN,
                t => t
                    .replace("E+", "e")
                    .replace("E-", "e-")
                    .parse()
                    .expect("float"),
            });
        }
        if self.eat("s:") {
            return Value::from(self.string());
        }
        assert!(self.eat("["), "bad repr: {}", self.rest());
        let mut a = Array::new();
        while !self.eat("]") {
            self.eat(",");
            let k = if self.eat("i:") {
                Key::Int(self.token().parse().expect("key"))
            } else {
                assert!(self.eat("s:"));
                Key::Str(Arc::from(self.string()))
            };
            assert!(self.eat("=>"));
            a.insert(k, self.value());
        }
        Value::array(a)
    }
}

pub fn serde_like_unescape(lit: &str) -> String {
    let inner = &lit[1..lit.len() - 1];
    let mut out = String::new();
    let mut it = inner.chars();
    while let Some(c) = it.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match it.next() {
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('t') => out.push('\t'),
            Some('b') => out.push('\u{08}'),
            Some('f') => out.push('\u{0c}'),
            Some('u') => {
                let hex: String = it.by_ref().take(4).collect();
                out.push(
                    char::from_u32(u32::from_str_radix(&hex, 16).unwrap_or(63)).unwrap_or('?'),
                );
            }
            Some(o) => out.push(o),
            None => {}
        }
    }
    out
}
