//! One `--DATA--`/`--CONFIG--`/`--EXPECT--` case.

use super::{Outcome, matches_format, options_for};
use crate::fixture::{Case, Fixture};
use crate::phpdata;
use twig_rs::ErrorKind;
use twig_rs::loader::ArrayLoader;
use twig_rs::{Array, Error, Value};

/// `Class: message`, as `sprintf('%s: %s', $e::class, $e->getMessage())`.
fn describe(e: &Error) -> String {
    format!("{}: {e}", e.kind().php_class())
}

fn not_yet(e: &Error) -> Option<Outcome> {
    (e.kind() == ErrorKind::NotImplemented)
        .then(|| Outcome::skip(format!("not-yet({})", e.raw_message())))
}

pub(super) fn run_case(fx: &Fixture, case: &Case, index: usize) -> Outcome {
    let options = match options_for(&case.config) {
        Ok(o) => o,
        Err(e) => return Outcome::skip(format!("not-yet({})", e.0)),
    };
    let context = match phpdata::parse(&case.data) {
        Ok(Value::Array(a)) => (*a).clone(),
        Ok(_) => return Outcome::fail("DATA is not an array"),
        Err(e) if case.data.trim().is_empty() => {
            let _ = e;
            Array::new()
        }
        Err(e) => return Outcome::skip(format!("not-yet(data: {})", e.0)),
    };
    // `parseTemplates()` keeps the newline after the marker, so line numbers start at 2.
    // Every case recompiles: one more space than the previous case, as in PHP.
    let loader = ArrayLoader::new();
    for (name, source) in &fx.templates {
        loader.set_template(
            name.clone(),
            format!("\n{source}{}", " ".repeat(index * (index + 1) / 2)),
        );
    }
    let mut env = crate::fixture_environment_with(options);
    env.add_global("global", Value::str("global"));
    crate::test_natives::register(env.natives_mut());
    env.set_loader(loader);

    let mut deprecations: Vec<String> = Vec::new();
    let mut loaded = Vec::new();
    for name in fx.templates.keys() {
        match env.load(name) {
            Ok(t) => {
                deprecations.extend(t.load_deprecations().iter().map(ToString::to_string));
                loaded.push((name.clone(), t));
            }
            Err(e) => {
                if let Some(o) = not_yet(&e) {
                    return o;
                }
                return match &fx.exception {
                    Some(expected) if expected.trim() == describe(&e).trim() => {
                        check_deprecations(fx, &deprecations)
                    }
                    Some(expected) => Outcome::fail(format!(
                        "load exception mismatch: expected `{}`, got `{}`",
                        expected.trim(),
                        describe(&e)
                    )),
                    None => Outcome::fail(format!("unexpected load error {}", describe(&e))),
                };
            }
        }
    }
    let Some((_, index_tpl)) = loaded.iter().find(|(n, _)| n == "index.twig") else {
        return Outcome::fail("no index.twig");
    };
    let rendered = index_tpl.render_detailed(&context);
    let output = match rendered {
        Ok(r) => {
            if !fx.deprecation.is_empty() {
                deprecations.extend(r.deprecations.iter().map(ToString::to_string));
            }
            r.output
        }
        Err(e) => {
            if let Some(o) = not_yet(&e) {
                return o;
            }
            match &fx.exception {
                Some(expected) if matches_format(expected.trim(), describe(&e).trim()) => {
                    return check_deprecations(fx, &deprecations);
                }
                Some(expected) => {
                    return Outcome::fail(format!(
                        "exception mismatch: expected `{}`, got `{}`",
                        expected.trim(),
                        describe(&e)
                    ));
                }
                None => describe(&e).trim().to_owned(),
            }
        }
    };
    if fx.exception.is_some() {
        return Outcome::fail("expected an exception, got output");
    }
    let output = output.trim_matches(['\n', ' ']);
    let expected = case.expect.trim_matches(['\n', ' ']);
    if output != expected {
        return Outcome::fail(mismatch_reason(output));
    }
    check_deprecations(fx, &deprecations)
}

fn mismatch_reason(output: &str) -> String {
    if output.starts_with("Twig\\Error\\") || output.starts_with("twig-rs\\") {
        format!(
            "unexpected error: {}",
            output.lines().next().unwrap_or_default()
        )
    } else {
        "output mismatch".to_owned()
    }
}

fn check_deprecations(fx: &Fixture, got: &[String]) -> Outcome {
    let joined = got.join("\n");
    if joined == fx.deprecation {
        Outcome::pass()
    } else {
        Outcome::fail(format!(
            "deprecations mismatch: expected `{}`, got `{joined}`",
            fx.deprecation
        ))
    }
}
