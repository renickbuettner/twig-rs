//! Parses every template of every upstream fixture with the Rust parser and compares
//! the result with the PHP parser (`conformance/golden/parse-fixtures.golden`, written by
//! `tools/php-oracle/gen_parse_fixtures_golden.py` using the `fixtures` oracle profile).
//!
//! Per template the AST dump (or the `Class: message` error) and the deprecations must be
//! byte-identical. Mismatches not listed in `conformance/parse-known-mismatches.txt` fail
//! the test; the full list goes to `target/parse-fixtures-report.txt`.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use twig_conformance::golden::{Outcome, Record, load_known, parse_records, problems};
use twig_conformance::{fixture_environment, load_all};
use twig_rs::Source;
use twig_rs::ast::dump::dump;

const SHOWN: usize = 25;

fn root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn rust_parse(code: &str, name: &str) -> Option<(Outcome, Vec<String>)> {
    catch_unwind(AssertUnwindSafe(|| {
        let env = fixture_environment();
        match env.parse(&Source::new(code, name)) {
            Ok(m) => (
                Outcome::Dump(dump(m.node())),
                m.deprecations().iter().map(|d| d.to_string()).collect(),
            ),
            Err(e) => (
                Outcome::Error(format!("{}: {}", e.kind().php_class(), e.message())),
                Vec::new(),
            ),
        }
    }))
    .ok()
}

#[test]
fn every_fixture_template_parses_like_php() {
    let root = root();
    let golden_text =
        std::fs::read_to_string(root.join("conformance/golden/parse-fixtures.golden"))
            .expect("read conformance/golden/parse-fixtures.golden");
    let golden: BTreeMap<String, Record> = parse_records(&golden_text)
        .expect("valid golden file")
        .into_iter()
        .map(|r| (r.case.clone(), r))
        .collect();
    let known = load_known(
        &root
            .join("conformance/parse-known-mismatches.txt")
            .to_string_lossy(),
    );
    let fixtures = load_all(&root.join("vendor/twig/tests/Fixtures")).expect("load fixtures");

    let (mut total, mut same_dump, mut same_error) = (0usize, 0usize, 0usize);
    let (mut compile_errors, mut compile_errors_ok) = (0usize, 0usize);
    let mut failures: Vec<String> = Vec::new();
    let mut stale: Vec<String> = Vec::new();
    let mut seen = 0usize;
    let (mut source_leading_newline, mut source_trailing, mut source_other) =
        (0usize, 0usize, 0usize);

    for fixture in &fixtures {
        let expected_exception = fixture
            .exception
            .as_deref()
            .map(str::trim)
            .filter(|e| e.starts_with("Twig\\Error\\SyntaxError: "));
        let mut fixture_has_compile_error = false;
        let mut fixture_compile_error_ok = true;
        for (name, code) in &fixture.templates {
            total += 1;
            let key = format!("{}#{name}", fixture.name);
            let Some(rec) = golden.get(&key) else {
                failures.push(format!(
                    "{key}\n    no PHP golden record (regenerate the golden file)"
                ));
                continue;
            };
            seen += 1;
            let is_compile_error =
                matches!(&rec.outcome, Outcome::Error(e) if Some(e.as_str()) == expected_exception);
            // The template text PHP's IntegrationTestCase extracts (it keeps the newline after
            // the `--TEMPLATE--` marker, so line numbers are one higher than `fixture.rs` yields).
            let php_code = rec.source.as_deref().unwrap_or(code);
            match php_code.strip_prefix('\n') {
                Some(rest) if rest == code => source_leading_newline += 1,
                Some(rest) if rest.trim_end() == code.trim_end() => source_trailing += 1,
                _ if php_code == code => {}
                _ => source_other += 1,
            }
            let result = rust_parse(php_code, name);
            let found = match &result {
                None => vec!["    Rust panicked".to_owned()],
                Some((outcome, deprecations)) => problems(rec, outcome, deprecations),
            };
            if is_compile_error {
                fixture_has_compile_error = true;
                fixture_compile_error_ok &= found.is_empty();
            }
            let is_known = known.contains_key(&key);
            match (found.is_empty(), is_known) {
                (true, false) => match rec.outcome {
                    Outcome::Dump(_) => same_dump += 1,
                    Outcome::Error(_) => same_error += 1,
                },
                (true, true) => stale.push(format!("{key} now matches PHP")),
                (false, true) => {}
                (false, false) => failures.push(format!("{key}\n{}", found.join("\n"))),
            }
        }
        if fixture_has_compile_error {
            compile_errors += 1;
            compile_errors_ok += usize::from(fixture_compile_error_ok);
        }
    }

    let mut report = format!(
        "templates: {total}\nidentical dumps: {same_dump}\nidentical errors: {same_error}\n\
         known mismatches: {}\nmismatches: {}\n\
         fixtures with a compile-time SyntaxError exception: {compile_errors} ({compile_errors_ok} identical)\n\
         fixture.rs template text vs PHP extraction: {source_leading_newline} lack PHP's leading newline, {source_trailing} also differ in trailing whitespace, {source_other} differ otherwise\n",
        known.len(),
        failures.len()
    );
    for f in &failures {
        let _ = write!(report, "\n{f}\n");
    }
    let _ = std::fs::write(root.join("target/parse-fixtures-report.txt"), &report);
    println!("{}", report.lines().take(7).collect::<Vec<_>>().join("\n"));

    assert_eq!(
        seen,
        golden.len(),
        "golden file has records for unknown templates"
    );
    assert!(
        stale.is_empty(),
        "remove these entries from conformance/parse-known-mismatches.txt:\n{}",
        stale.join("\n")
    );
    assert!(
        failures.is_empty(),
        "{} of {total} fixture templates differ from PHP (full list: target/parse-fixtures-report.txt):\n\n{}",
        failures.len(),
        failures
            .iter()
            .take(SHOWN)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n\n")
    );
}
