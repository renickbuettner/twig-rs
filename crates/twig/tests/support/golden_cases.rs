//! Loader and runner for the render golden files (`conformance/golden/render*.golden`).
#![allow(dead_code)]

use super::{parse_repr, serde_like_unescape};
use std::path::Path;
use twig_rs::env::{Autoescape, EnvironmentOptions};
use twig_rs::loader::ArrayLoader;
use twig_rs::{Array, Environment, ErrorKind, Value};

#[derive(Default)]
pub struct Case {
    pub n: String,
    pub tpl: String,
    pub extra: Vec<(String, String)>,
    pub flags: Vec<(String, Value)>,
    pub setup: Vec<(String, Value)>,
    pub data: Option<Value>,
    pub expected: Option<Result<String, String>>,
}

/// Parses a golden file relative to `conformance/golden/`.
pub fn load(file: &str) -> Vec<Case> {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance/golden")
        .join(file);
    let text = std::fs::read_to_string(p).expect("render golden");
    let mut cases: Vec<Case> = Vec::new();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let (tag, rest) = line.split_once(' ').unwrap_or((line, ""));
        if tag == "C" {
            cases.push(Case {
                n: rest.to_owned(),
                ..Case::default()
            });
            continue;
        }
        let Some(c) = cases.last_mut() else { continue };
        match tag {
            "T" => c.tpl = serde_like_unescape(rest),
            "X" => {
                let (name, src) = rest.split_once(' ').expect("extra");
                c.extra.push((name.to_owned(), serde_like_unescape(src)));
            }
            "F" | "S" => {
                let (name, v) = rest.split_once(' ').expect("flag");
                let list = if tag == "F" {
                    &mut c.flags
                } else {
                    &mut c.setup
                };
                list.push((name.to_owned(), parse_repr(v)));
            }
            "D" => c.data = Some(parse_repr(rest)),
            "O" => c.expected = Some(Ok(serde_like_unescape(rest))),
            "E" => c.expected = Some(Err(serde_like_unescape(rest))),
            _ => panic!("unknown tag {tag}"),
        }
    }
    cases
}

fn rot13(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'a'..='z' => char::from((c as u8 - b'a' + 13) % 26 + b'a'),
            'A'..='Z' => char::from((c as u8 - b'A' + 13) % 26 + b'A'),
            other => other,
        })
        .collect()
}

/// The environment of a case: the oracle's defaults plus `F` flags and `S` setup.
pub fn environment(c: &Case) -> Environment {
    let mut options = EnvironmentOptions {
        strict_variables: true,
        ..EnvironmentOptions::default()
    };
    for (k, v) in &c.flags {
        match (k.as_str(), v) {
            ("strict_variables", Value::Bool(b)) => options.strict_variables = *b,
            ("autoescape", Value::Bool(false)) => options.autoescape = Autoescape::Off,
            ("autoescape", Value::Str(s)) if s.as_ref() == "name" => {
                options.autoescape = Autoescape::Name;
            }
            ("autoescape", Value::Str(s)) => {
                options.autoescape = Autoescape::Strategy(s.to_string())
            }
            other => panic!("unsupported flag {other:?}"),
        }
    }
    let mut env = Environment::with_options(options);
    for (k, v) in &c.setup {
        match (k.as_str(), v) {
            ("escaper_rot13", _) => env.set_escaper("rot13", |s, _| Ok(rot13(s))),
            ("escaper_charset", _) => env.set_escaper("charset", |s, cs| Ok(format!("{cs}:{s}"))),
            ("timezone", Value::Str(z)) => env.set_timezone(z).expect("timezone"),
            ("default_timezone", Value::Str(z)) => env.set_default_timezone(z).expect("zone"),
            ("date_format", Value::Array(a)) => {
                let text = |i: usize| a.values().nth(i).and_then(Value::as_str).map(str::to_owned);
                env.set_date_format(text(0).as_deref(), text(1).as_deref());
            }
            ("number_format", Value::Array(a)) => {
                let v: Vec<&Value> = a.values().collect();
                let text = |i: usize| v[i].as_str().unwrap_or_default().to_owned();
                let dec = if let Value::Int(n) = v[0] { *n } else { 0 };
                env.set_number_format(dec, &text(1), &text(2));
            }
            ("mt_seed", Value::Int(n)) => env.seed_random(*n as u32),
            other => panic!("unsupported setup {other:?}"),
        }
    }
    let loader = ArrayLoader::new();
    loader.set_template("index.twig", c.tpl.clone());
    for (n, s) in &c.extra {
        loader.set_template(n.clone(), s.clone());
    }
    env.set_loader(loader);
    env
}

pub fn actual(c: &Case) -> Result<String, (ErrorKind, String)> {
    let env = environment(c);
    let data = match &c.data {
        Some(Value::Array(a)) => (**a).clone(),
        _ => Array::new(),
    };
    env.render("index.twig", &data)
        .map_err(|e| (e.kind(), format!("{}: {e}", e.kind().php_class())))
}
