//! Lexes every template of every upstream fixture with the Rust lexer.
//!
//! Every template must lex or fail with a syntax error; fixtures expecting a
//! lexer-level `SyntaxError` must produce the byte-identical message; lexer
//! deprecations must be listed by the fixture's `--DEPRECATION--` section.

use std::path::Path;
use twig_conformance::{Fixture, load_all};
use twig_rs::{Lexer, Source};

fn fixtures() -> Vec<Fixture> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../vendor/twig/tests/Fixtures");
    load_all(&dir).expect("run `git submodule update --init`")
}

/// The message of a `Twig\Error\SyntaxError` expectation, if it is one.
fn syntax_error_message(fixture: &Fixture) -> Option<&str> {
    fixture
        .exception
        .as_deref()?
        .strip_prefix("Twig\\Error\\SyntaxError: ")
}

/// Messages that only `Lexer.php` produces (the parser words its errors differently).
fn is_lexer_message(message: &str) -> bool {
    let bracket_error = |prefix: &str| {
        message.strip_prefix(prefix).is_some_and(|rest| {
            rest.starts_with("\"block\"")
                || rest.starts_with("\"variable\"")
                || rest.starts_with("\"(\"")
                || rest.starts_with("\"[\"")
                || rest.starts_with("\"{\"")
                || rest.starts_with("\"\"\"")
                || rest.starts_with("\"#{\"")
        })
    };
    bracket_error("Unclosed ")
        || message.starts_with("Unexpected character \"")
        || message.starts_with("Unclosed comment")
        || message.starts_with("Unexpected end of file: Unclosed \"verbatim\" block")
        || [")", "]", "}"]
            .iter()
            .any(|b| message.starts_with(&format!("Unexpected \"{b}\" ")))
}

/// Fixtures that build a broken template at runtime with `template_from_string("...", "name")`:
/// lexes the literal under the generated name and returns the error, if any.
fn string_template_error(lexer: &Lexer, fixture: &Fixture, message: &str) -> Option<String> {
    let name = message.split_once(" in \"")?.1.split_once("\" at line ")?.0;
    let main = fixture.templates.get("index.twig")?;
    let literal = main
        .split_once("template_from_string(\"")?
        .1
        .split_once("\"")?
        .0;
    lexer
        .tokenize(&Source::new(literal, name))
        .err()
        .map(|e| e.to_string())
}

#[test]
fn lex_every_fixture_template() {
    let lexer = Lexer::default();
    let (mut total, mut clean) = (0, 0);
    let mut unexpected_failures = Vec::new();
    let mut lexer_error_fixtures = 0;
    let mut lexer_error_matches = 0;
    let mut mismatches = Vec::new();
    let mut deprecation_problems = Vec::new();

    for fixture in fixtures() {
        let expected = syntax_error_message(&fixture);
        let mut produced_errors = Vec::new();
        for (name, code) in &fixture.templates {
            total += 1;
            match lexer.tokenize(&Source::new(code.clone(), name.clone())) {
                Ok(stream) => {
                    clean += 1;
                    // fixtures expecting an exception never assert deprecations
                    for d in stream
                        .deprecations()
                        .iter()
                        .filter(|_| fixture.exception.is_none())
                    {
                        if !fixture.deprecation.contains(&d.to_string()) {
                            deprecation_problems.push(format!("{} [{name}]: {d}", fixture.name));
                        }
                    }
                }
                Err(e) => {
                    assert!(
                        e.is_syntax(),
                        "{}: lexer errors must be syntax errors",
                        fixture.name
                    );
                    produced_errors.push(e.to_string());
                }
            }
        }
        match expected {
            Some(message) if is_lexer_message(message) => {
                lexer_error_fixtures += 1;
                let runtime_error = string_template_error(&lexer, &fixture, message);
                if produced_errors
                    .iter()
                    .chain(runtime_error.iter())
                    .any(|e| e == message)
                {
                    lexer_error_matches += 1;
                } else {
                    mismatches.push(format!(
                        "{}: expected {message:?}, lexer gave {produced_errors:?}",
                        fixture.name
                    ));
                }
            }
            _ => {
                for error in produced_errors {
                    unexpected_failures.push(format!("{}: {error}", fixture.name));
                }
            }
        }
    }

    println!(
        "fixture templates lexed cleanly: {clean}/{total}; lexer-level SyntaxError fixtures: {lexer_error_matches}/{lexer_error_fixtures} byte-identical"
    );
    assert!(
        deprecation_problems.is_empty(),
        "lexer deprecations missing from fixtures:\n{}",
        deprecation_problems.join("\n")
    );
    assert!(
        mismatches.is_empty(),
        "lexer-level exceptions differ:\n{}",
        mismatches.join("\n")
    );
    assert!(
        unexpected_failures.is_empty(),
        "templates that fail to lex without a lexer-level expectation:\n{}",
        unexpected_failures.join("\n")
    );
}
