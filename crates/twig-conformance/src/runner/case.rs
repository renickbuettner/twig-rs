//! One `--DATA--`/`--CONFIG--`/`--EXPECT--` case.

use super::{Outcome, matches_format, options_for};
use crate::fixture::{Case, Fixture};
use crate::phpdata;
use twig_rs::ErrorKind;
use twig_rs::loader::ArrayLoader;
use twig_rs::{Array, Error, Value};

/// `Class: message`, as `sprintf('%s: %s', $e::class, $e->getMessage())`.
fn describe(e: &Error) -> String {
    format!("{}: {e}", e.php_class())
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
    if let Some(why) = crate::shims::skip_reason(&fx.name) {
        return Outcome::skip(why);
    }
    let mut exported = None;
    let mut context = match phpdata::parse(&case.data) {
        Ok(Value::Array(a)) => (*a).clone(),
        Ok(_) => return Outcome::fail("DATA is not an array"),
        Err(e) if case.data.trim().is_empty() => {
            let _ = e;
            Array::new()
        }
        Err(_) if crate::shims::template_context(&fx.name, &|_| Some(Value::Null)).is_some() => {
            Array::new()
        }
        Err(_) if crate::shims::context_for(&fx.name, index).is_some() => {
            crate::shims::context_for(&fx.name, index).unwrap_or_default()
        }
        Err(e) => match phpdata::export::load(&fx.name, index, &case.data) {
            Some(Ok(export)) => match &export.value {
                Value::Array(a) => {
                    let context = (**a).clone();
                    exported = Some(export);
                    context
                }
                _ => return Outcome::fail("exported DATA is not an array"),
            },
            Some(Err(why)) => return Outcome::skip(format!("not-yet(data export: {why})")),
            None => return Outcome::skip(format!("not-yet(data: {})", e.0)),
        },
    };
    // `parseTemplates()` keeps the newline after the marker, so line numbers start at 2.
    // Every case recompiles: one more space than the previous case, as in PHP.
    let loader = ArrayLoader::new();
    for (name, source) in &fx.templates {
        let is_last = fx.template_order.last() == Some(name);
        // The last template ends where the next marker starts: `\s*` (exception fixtures) or
        // PCRE's `$`, which stops before a final newline.
        let source = match (is_last, fx.exception.is_some()) {
            (true, true) => source.trim_end(),
            (true, false) => source.strip_suffix('\n').unwrap_or(source),
            _ => source.as_str(),
        };
        loader.set_template(
            name.clone(),
            format!("\n{source}{}", " ".repeat(index * (index + 1) / 2)),
        );
    }
    let mut env = crate::fixture_environment_with(options);
    env.add_global("global", Value::str("global"));
    env.add_constant("Twig\\Tests\\TwigTestFoo::BAR_NAME", Value::str("bar"));
    // `tests/DummyUnitEnum.php` and `tests/DummyBackedEnum.php`
    env.register_enum(
        "Twig\\Tests\\DummyUnitEnum",
        vec![("BAR".into(), None), ("BAZ".into(), None)],
    );
    env.register_enum(
        "Twig\\Tests\\DummyBackedEnum",
        vec![
            ("FOO".into(), Some(Value::str("foo"))),
            ("BAR".into(), Some(Value::str("bar"))),
        ],
    );
    crate::test_natives::register(env.natives_mut());
    if let Some(export) = &exported
        && let Err(why) = phpdata::export::apply_setup(&mut env, export)
    {
        return Outcome::skip(format!("not-yet(data export: {why})"));
    }
    env.set_loader(loader);

    let mut deprecations: Vec<String> = Vec::new();
    let mut loaded = Vec::new();
    for name in &fx.template_order {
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
    if let Some(ctx) = crate::shims::template_context(&fx.name, &|name| {
        loaded
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, t)| t.to_value())
    }) {
        context = ctx;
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
        let mut reason = mismatch_reason(output);
        if reason == "output mismatch" && std::env::var_os("CONFORMANCE_DIFF").is_some() {
            reason = format!("output mismatch: expected {expected:?} got {output:?}");
        }
        return Outcome::fail(reason);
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
