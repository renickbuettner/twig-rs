//! Replays `conformance/golden/render.golden` (PHP oracle, see `tools/php-oracle/gen_render_golden.py`):
//! output and runtime error text must match PHP Twig. `NotImplemented` cases are counted, not compared.

mod support;

use std::path::Path;
use support::{parse_repr, serde_like_unescape};
use twig_rs::env::{Autoescape, EnvironmentOptions};
use twig_rs::loader::ArrayLoader;
use twig_rs::{Array, Environment, ErrorKind, Value};

#[derive(Default)]
struct Case {
    n: String,
    tpl: String,
    extra: Vec<(String, String)>,
    flags: Vec<(String, Value)>,
    data: Option<Value>,
    expected: Option<Result<String, String>>,
}

fn load() -> Vec<Case> {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/golden/render.golden");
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
            "F" => {
                let (name, v) = rest.split_once(' ').expect("flag");
                c.flags.push((name.to_owned(), parse_repr(v)));
            }
            "D" => c.data = Some(parse_repr(rest)),
            "O" => c.expected = Some(Ok(serde_like_unescape(rest))),
            "E" => c.expected = Some(Err(serde_like_unescape(rest))),
            _ => panic!("unknown tag {tag}"),
        }
    }
    cases
}

fn environment(c: &Case) -> Environment {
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
    let loader = ArrayLoader::new();
    loader.set_template("index.twig", c.tpl.clone());
    for (n, s) in &c.extra {
        loader.set_template(n.clone(), s.clone());
    }
    env.set_loader(loader);
    env
}

fn actual(c: &Case) -> Result<String, (ErrorKind, String)> {
    let env = environment(c);
    let data = match &c.data {
        Some(Value::Array(a)) => (**a).clone(),
        _ => Array::new(),
    };
    env.render("index.twig", &data)
        .map_err(|e| (e.kind(), format!("{}: {e}", e.kind().php_class())))
}

#[test]
fn rendering_matches_php_twig() {
    let cases = load();
    assert!(cases.len() > 150, "golden looks truncated");
    let (mut compared, mut unimplemented, mut bad) = (0, Vec::new(), Vec::new());
    for c in &cases {
        let expected = c.expected.clone().expect("expected outcome");
        match actual(c) {
            Err((ErrorKind::NotImplemented, why)) => unimplemented.push(format!("{}: {why}", c.n)),
            got => {
                compared += 1;
                let got = got.map_err(|(_, m)| m);
                if got != expected {
                    bad.push(format!(
                        "case {} {:?}\n  expected {expected:?}\n  got      {got:?}",
                        c.n, c.tpl
                    ));
                }
            }
        }
    }
    println!(
        "{compared} compared, {} not implemented",
        unimplemented.len()
    );
    for u in &unimplemented {
        println!("  skipped {u}");
    }
    assert!(
        bad.is_empty(),
        "{} mismatches:\n{}",
        bad.len(),
        bad.join("\n")
    );
}
