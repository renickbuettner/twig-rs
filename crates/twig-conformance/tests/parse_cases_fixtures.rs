//! The `fixtures`-profile cases of `crates/twig/tests/golden/parse.golden`: the parser corpus
//! that needs the fixture extensions (see `crates/twig/tests/parse_golden.rs` for the rest).

use std::panic::{AssertUnwindSafe, catch_unwind};
use twig_conformance::fixture_environment;
use twig_conformance::golden::{Outcome, load_known, parse_records, problems};
use twig_rs::Source;
use twig_rs::ast::dump::dump;

#[test]
fn fixture_profile_cases_match_php() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../twig/tests/golden/parse.golden"
    );
    let text = std::fs::read_to_string(path).expect("read golden file");
    let records = parse_records(&text).expect("valid golden file");
    let known = load_known(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../twig/tests/golden/parse-known-mismatches.txt"
    ));
    let (mut total, mut ok) = (0usize, 0usize);
    let mut failures = Vec::new();
    for (index, rec) in records.iter().enumerate() {
        if rec.profile != "fixtures" {
            continue;
        }
        total += 1;
        let env = fixture_environment();
        let result = catch_unwind(AssertUnwindSafe(|| {
            match env.parse(&Source::new(rec.case.clone(), "index.twig")) {
                Ok(m) => (
                    Outcome::Dump(dump(m.node())),
                    m.deprecations().iter().map(|d| d.to_string()).collect(),
                ),
                Err(e) => (
                    Outcome::Error(format!("{}: {}", e.kind().php_class(), e.message())),
                    Vec::new(),
                ),
            }
        }));
        let Ok((outcome, deprecations)) = result else {
            failures.push(format!("#{index} {:?}\n    Rust panicked", rec.case));
            continue;
        };
        let problems = problems(rec, &outcome, &deprecations);
        let is_known = known.contains_key(&rec.case);
        if problems.is_empty() || is_known {
            ok += 1;
        } else {
            failures.push(format!("#{index} {:?}\n{}", rec.case, problems.join("\n")));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {total} fixture-profile cases differ from PHP ({ok} identical):\n\n{}",
        failures.len(),
        failures.join("\n\n")
    );
}
