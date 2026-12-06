//! Replays checked-in PHP-Twig golden fixtures against `twig_rs::value::php`.

mod support;

use std::path::Path;
use support::{parse_repr, repr};
use twig_rs::Value;
use twig_rs::value::Access;
use twig_rs::value::php::{self, BinOp};

fn golden() -> String {
    let p =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/golden/php-semantics.golden");
    std::fs::read_to_string(p).expect("golden file")
}

fn outcome(r: Result<Value, php::PhpError>) -> String {
    match r {
        Ok(v) => repr(&v),
        Err(e) => format!("!{}", e.describe()),
    }
}

fn unary(op: &str, a: &Value) -> Result<Value, php::PhpError> {
    Ok(match op {
        "neg" => php::neg(a)?,
        "pos" => php::pos(a)?,
        "not" => Value::Bool(!php::truthy(a)),
        "bool" => Value::Bool(php::truthy(a)),
        "elvis" => {
            if php::truthy(a) {
                a.clone()
            } else {
                Value::str("E")
            }
        }
        other => panic!("unknown unary {other}"),
    })
}

#[test]
fn operators_match_php() {
    let text = golden();
    let mut pool: Vec<Value> = Vec::new();
    let (mut total, mut bad) = (0, Vec::new());
    let acc = Access::open();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let mut parts = line.splitn(2, ' ');
        let kind = parts.next().unwrap_or("");
        let rest = parts.next().unwrap_or("");
        match kind {
            "P" => {
                let (_, r) = rest.split_once(' ').expect("pool line");
                pool.push(parse_repr(r));
            }
            "C" => {
                let f: Vec<&str> = rest.splitn(4, ' ').collect();
                let op = BinOp::from_symbol(&f[0].replace('_', " ")).expect("op");
                let (a, b) = (
                    &pool[f[1].parse::<usize>().unwrap()],
                    &pool[f[2].parse::<usize>().unwrap()],
                );
                total += 1;
                let got = outcome(php::binary(&acc, op, a, b));
                if got != f[3] {
                    bad.push(format!(
                        "{} {} {}: php={} rust={got}",
                        repr(a),
                        f[0],
                        repr(b),
                        f[3]
                    ));
                }
            }
            "U" => {
                let f: Vec<&str> = rest.splitn(3, ' ').collect();
                let a = &pool[f[1].parse::<usize>().unwrap()];
                total += 1;
                let got = outcome(unary(f[0], a));
                if got != f[2] {
                    bad.push(format!("{} {}: php={} rust={got}", f[0], repr(a), f[2]));
                }
            }
            _ => {}
        }
    }
    assert!(
        total > 20_000,
        "golden corpus is unexpectedly small: {total}"
    );
    assert!(
        bad.is_empty(),
        "{} of {total} differ from PHP, first: {:#?}",
        bad.len(),
        &bad[..bad.len().min(40)]
    );
}
