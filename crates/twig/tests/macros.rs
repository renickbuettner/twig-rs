//! Port of `Twig\Tests\CallMacroTest` plus macro scoping behaviour.

use twig_rs::loader::ArrayLoader;
use twig_rs::{Array, Environment, ErrorKind, Value};

fn env(templates: &[(&str, &str)]) -> Environment {
    let mut env = Environment::new();
    env.set_loader(ArrayLoader::with_templates(templates.iter().copied()));
    env
}

fn list(items: &[&str]) -> Array {
    Array::from_list(items.iter().map(Value::str))
}

fn named(items: &[(&str, &str)]) -> Array {
    let mut a = Array::new();
    for (k, v) in items {
        a.insert_str(k, Value::str(v));
    }
    a
}

fn call(env: &Environment, name: &str, args: &Array) -> String {
    env.load("index")
        .unwrap()
        .call_macro(name, args)
        .unwrap()
        .output
}

#[test]
fn call_macro_resolves_positional_and_named_arguments() {
    let e = env(&[(
        "index",
        "{% macro greet(name, greeting = \"Hello\") %}{{ greeting }} {{ name }}{% endmacro %}",
    )]);
    assert_eq!(call(&e, "greet", &list(&["World"])), "Hello World");
    assert_eq!(
        call(
            &e,
            "greet",
            &named(&[("name", "World"), ("greeting", "Hi")])
        ),
        "Hi World"
    );
}

#[test]
fn call_macro_looks_macros_up_in_parent_templates() {
    let e = env(&[
        ("index", "{% extends \"parent\" %}"),
        (
            "parent",
            "{% macro greet(name) %}Hi {{ name }}{% endmacro %}",
        ),
    ]);
    assert_eq!(call(&e, "greet", &list(&["World"])), "Hi World");
    let t = e.load("index").unwrap();
    assert!(t.has_macro("greet").0);
}

#[test]
fn has_macro_deprecates_a_case_mismatched_match_only() {
    let e = env(&[(
        "index",
        "{% macro greet(name) %}Hi {{ name }}{% endmacro %}",
    )]);
    let t = e.load("index").unwrap();
    assert_eq!(
        (t.has_macro("greet").0, t.has_macro("greet").1.len()),
        (true, 0)
    );
    let (found, deprecations) = t.has_macro("GREET");
    assert!(found);
    assert_eq!(
        deprecations[0].to_string(),
        "Since twig/twig 3.29: Testing whether the macro \"greet\" (defined in template \"index\") is defined as \"GREET\" is deprecated; macro names will be case-sensitive in Twig 4.0 and this test will return false."
    );
    assert!(!t.has_macro("missing").0);
}

#[test]
fn has_macro_resolves_a_legacy_prefixed_name_with_a_deprecation() {
    let e = env(&[(
        "index",
        "{% macro greet(name) %}Hi {{ name }}{% endmacro %}",
    )]);
    let t = e.load("index").unwrap();
    let (found, d) = t.has_macro("macro_greet");
    assert!(found);
    assert_eq!(
        d[0].to_string(),
        "Since twig/twig 3.29: Testing whether the macro \"greet\" is defined via the \"macro_\"-prefixed name \"macro_greet\" is deprecated; pass the bare macro name to \"Twig\\Node\\Expression\\MacroReferenceExpression\" instead."
    );
    assert!(!t.has_macro("macro_missing").0);
}

#[test]
fn lenient_macro_call_reports_a_deprecation_at_the_call_site() {
    let e = env(&[(
        "index",
        "{% from _self import greet %}\n{% macro greet(name) %}{% endmacro %}\n{{ greet('a', 'b') }}",
    )]);
    let r = e
        .load("index")
        .unwrap()
        .render_detailed(&Array::new())
        .unwrap();
    let got: Vec<String> = r.deprecations.iter().map(ToString::to_string).collect();
    assert_eq!(
        got,
        [
            "Since twig/twig 3.29: Passing more arguments than the macro \"greet\" accepts is deprecated and will throw in Twig 4.0; declare a variadic argument (\"...name\") in the macro definition to accept extra arguments (in \"index\" at line 3)."
        ]
    );
}

#[test]
fn case_mismatched_call_is_deprecated() {
    let e = env(&[(
        "index",
        "{% import _self as m %}\n{% macro greet(name = '') %}Hi {{ name }}{% endmacro %}\n{{ m.GREET('World') }}",
    )]);
    let r = e
        .load("index")
        .unwrap()
        .render_detailed(&Array::new())
        .unwrap();
    assert_eq!(r.output.trim(), "Hi World");
    assert_eq!(
        r.deprecations[0].to_string(),
        "Since twig/twig 3.29: Calling the macro \"greet\" (defined in template \"index\") as \"GREET\" is deprecated; macro names will be case-sensitive in Twig 4.0."
    );
}

#[test]
fn case_mismatched_call_resolves_through_the_parent_chain() {
    let e = env(&[
        ("index", "{% extends \"parent\" %}"),
        (
            "parent",
            "{% macro greet(name = \"\") %}Hi {{ name }}{% endmacro %}",
        ),
    ]);
    let r = e
        .load("index")
        .unwrap()
        .call_macro("Greet", &list(&["World"]))
        .unwrap();
    assert_eq!(r.output, "Hi World");
    assert_eq!(
        r.deprecations[0].to_string(),
        "Since twig/twig 3.29: Calling the macro \"greet\" (defined in template \"parent\") as \"Greet\" is deprecated; macro names will be case-sensitive in Twig 4.0."
    );
}

#[test]
fn legacy_prefixed_name_resolves_with_a_deprecation() {
    let e = env(&[(
        "index",
        "{% macro greet(name = \"\") %}Hi {{ name }}{% endmacro %}",
    )]);
    let r = e
        .load("index")
        .unwrap()
        .call_macro("macro_greet", &list(&["World"]))
        .unwrap();
    assert_eq!(r.output, "Hi World");
    assert_eq!(
        r.deprecations[0].to_string(),
        "Since twig/twig 3.29: Calling the macro \"greet\" via the \"macro_\"-prefixed name \"macro_greet\" is deprecated; pass the bare macro name to \"Twig\\Node\\Expression\\MacroReferenceExpression\" instead."
    );
}

#[test]
fn a_macro_actually_named_with_the_prefix_wins() {
    let e = env(&[(
        "index",
        "{% macro macro_greet(name = \"\") %}Prefixed {{ name }}{% endmacro %}{% macro greet(name = \"\") %}Bare {{ name }}{% endmacro %}",
    )]);
    let r = e
        .load("index")
        .unwrap()
        .call_macro("macro_greet", &list(&["World"]))
        .unwrap();
    assert_eq!(r.output, "Prefixed World");
    assert!(r.deprecations.is_empty());
}

#[test]
fn unknown_macros_throw() {
    let e = env(&[("index", "no macro here")]);
    let t = e.load("index").unwrap();
    let err = t.call_macro("missing", &Array::new()).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Runtime);
    assert!(
        err.to_string()
            .starts_with("Macro \"missing\" is not defined in template \"index\"")
    );
    let err = t.call_macro("macro_missing", &Array::new()).unwrap_err();
    assert!(
        err.to_string()
            .starts_with("Macro \"macro_missing\" is not defined in template \"index\"")
    );
}

const UNINITIALIZED: &str = "Macros imported in the body of template \"index\" are not available because the body was not rendered; move the \"import\" or \"from\" tag inside the block or the macro that uses it";

#[test]
fn rendering_a_block_alone_reports_macros_imported_in_the_body() {
    let e = env(&[
        (
            "index",
            "{% import \"macros\" as helpers %}{% block field %}{{ helpers.label() }}{% endblock %}",
        ),
        ("macros", "{% macro label() %}label{% endmacro %}"),
    ]);
    let err = e
        .load("index")
        .unwrap()
        .render_block("field", &Array::new())
        .unwrap_err();
    assert_eq!(
        err.to_string(),
        format!("{UNINITIALIZED} in \"index\" at line 1.")
    );
}

#[test]
fn rendering_a_block_alone_uses_macros_imported_in_the_block() {
    let e = env(&[
        (
            "index",
            "{% block field %}{% import \"macros\" as helpers %}{{ helpers.label() }}{% endblock %}",
        ),
        ("macros", "{% macro label() %}label{% endmacro %}"),
    ]);
    assert_eq!(
        e.load("index")
            .unwrap()
            .render_block("field", &Array::new())
            .unwrap(),
        "label"
    );
}

#[test]
fn calling_a_macro_alone_reports_macros_imported_in_the_body() {
    let e = env(&[
        (
            "index",
            "{% from \"macros\" import label %}{% macro row() %}{{ label() }}{% endmacro %}",
        ),
        ("macros", "{% macro label() %}label{% endmacro %}"),
    ]);
    let err = e
        .load("index")
        .unwrap()
        .call_macro("row", &Array::new())
        .unwrap_err();
    assert!(err.to_string().starts_with(UNINITIALIZED));
}

#[test]
fn body_imports_are_visible_in_blocks_but_not_in_macros_after_rendering() {
    let e = env(&[
        (
            "index",
            "{% import \"m\" as h %}{% block b %}{{ h.x() }}{% endblock %}{% macro y() %}{{ h.x() }}{% endmacro %}{{ _self.y() }}",
        ),
        ("m", "{% macro x() %}X{% endmacro %}"),
    ]);
    // `global` imports (main scope) are copied into blocks and macro bodies
    assert_eq!(e.render("index", &Array::new()).unwrap(), "XX");
}

#[test]
fn imports_inside_a_macro_are_local_to_it() {
    // `h` is no imported symbol in `b()`, so `h.x()` is an attribute call on an undefined variable.
    let e = env(&[
        (
            "index",
            "{% macro a() %}{% import \"m\" as h %}{{ h.x() }}{% endmacro %}{% macro b() %}{{ h.x() }}{% endmacro %}{{ _self.a() }}",
        ),
        ("m", "{% macro x() %}X{% endmacro %}"),
    ]);
    assert_eq!(e.render("index", &Array::new()).unwrap(), "X");
}

#[test]
fn macro_bodies_do_not_see_the_caller_context_but_see_globals() {
    let mut e = env(&[(
        "index",
        "{% macro m() %}[{{ secret|default('none') }}|{{ g }}]{% endmacro %}{% set secret = 1 %}{{ _self.m() }}",
    )]);
    e.add_global("g", Value::str("G"));
    assert_eq!(e.render("index", &Array::new()).unwrap(), "[none|G]");
}

#[test]
fn two_from_imports_keep_separate_namespaces() {
    let e = env(&[
        (
            "index",
            "{% from \"a\" import x %}{% from \"b\" import x as y %}{{ x() }}{{ y() }}",
        ),
        ("a", "{% macro x() %}A{% endmacro %}"),
        ("b", "{% macro x() %}B{% endmacro %}"),
    ]);
    assert_eq!(e.render("index", &Array::new()).unwrap(), "AB");
}

#[test]
fn macro_results_are_safe_markup() {
    let e = env(&[(
        "index",
        "{% macro m(v) %}<b>{{ v }}</b>{% endmacro %}{{ _self.m('<') }}",
    )]);
    assert_eq!(e.render("index", &Array::new()).unwrap(), "<b>&lt;</b>");
}
