//! Differential test: the Rust parser against the AST dumps and errors recorded
//! from Twig's PHP parser (regenerate with `tools/php-oracle/gen_parse_golden.py`).
//!
//! Only the `default` profile runs here; the `fixtures` profile needs the
//! fixture extensions and runs in `crates/twig-conformance/tests/parse_cases_fixtures.rs`.

use std::panic::{AssertUnwindSafe, catch_unwind};
use twig_rs::ast::dump::dump;
use twig_rs::{Environment, Source};

#[path = "../../twig-conformance/src/golden.rs"]
mod golden;
use golden::{Outcome, load_known, parse_records, problems};

/// Parses with the Rust engine, returning `(outcome, deprecations)`.
fn rust_parse(env: &Environment, code: &str) -> (Outcome, Vec<String>) {
    let source = Source::new(code, "index.twig");
    match env.parse(&source) {
        Ok(module) => (
            Outcome::Dump(dump(module.node())),
            module
                .deprecations()
                .iter()
                .map(|d| d.to_string())
                .collect(),
        ),
        Err(e) => (
            Outcome::Error(format!("{}: {}", e.kind().php_class(), e.message())),
            Vec::new(),
        ),
    }
}

#[test]
fn parser_matches_php_golden() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/parse.golden");
    let text = std::fs::read_to_string(path).expect("read golden file");
    let records = parse_records(&text).expect("valid golden file");
    let known = load_known(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/golden/parse-known-mismatches.txt"
    ));
    let env = Environment::new();
    let (mut total, mut ok) = (0usize, 0usize);
    let mut failures = Vec::new();
    let mut stale = Vec::new();
    for (index, rec) in records.iter().enumerate() {
        if rec.profile != "default" {
            continue;
        }
        total += 1;
        let result = catch_unwind(AssertUnwindSafe(|| rust_parse(&env, &rec.case)));
        let Ok((outcome, deprecations)) = result else {
            failures.push(format!("#{index} {:?}\n    Rust panicked", rec.case));
            continue;
        };
        let problems = problems(rec, &outcome, &deprecations);
        match (problems.is_empty(), known.contains_key(&rec.case)) {
            (true, false) => ok += 1,
            (true, true) => stale.push(format!("#{index} {:?} now matches PHP", rec.case)),
            (false, true) => ok += 1,
            (false, false) => {
                failures.push(format!("#{index} {:?}\n{}", rec.case, problems.join("\n")));
            }
        }
    }
    assert!(
        stale.is_empty(),
        "remove these entries from tests/golden/parse-known-mismatches.txt:\n{}",
        stale.join("\n")
    );
    assert!(
        failures.is_empty(),
        "{} of {total} golden cases differ from PHP ({ok} identical or known):\n\n{}",
        failures.len(),
        failures.join("\n\n")
    );
}
