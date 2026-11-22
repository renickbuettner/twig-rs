//! Runtime behaviour of template values, `embed`, `include`, `use`, `dump` and the macro host API.

use std::any::Any;
use std::sync::Arc;
use twig_rs::env::{Autoescape, EnvironmentOptions};
use twig_rs::ext::{DebugExtension, SandboxExtension, SecurityPolicy, StringLoaderExtension};
use twig_rs::loader::ArrayLoader;
use twig_rs::{Array, Environment, Key, Object, Value};

fn env_with(templates: &[(&str, &str)], debug: bool) -> Environment {
    let mut env = Environment::with_options(EnvironmentOptions {
        autoescape: Autoescape::Off,
        debug,
        ..EnvironmentOptions::default()
    });
    let loader = ArrayLoader::new();
    for (n, s) in templates {
        loader.set_template(*n, *s);
    }
    env.set_loader(loader);
    env.add_extension(StringLoaderExtension).unwrap();
    env.add_extension(DebugExtension).unwrap();
    env
}

fn render(templates: &[(&str, &str)], data: Array) -> Result<String, twig_rs::Error> {
    env_with(templates, false).render("index", &data)
}

fn ok(tpl: &str) -> String {
    render(&[("index", tpl)], Array::new()).unwrap_or_else(|e| panic!("{tpl}: {e}"))
}

fn err(tpl: &str) -> String {
    render(&[("index", tpl)], Array::new())
        .unwrap_err()
        .to_string()
}

#[test]
fn template_values_work_as_names() {
    assert_eq!(
        ok("{% include template_from_string('x{{ 1 + 1 }}') %}"),
        "x2"
    );
    assert_eq!(ok("{{ include(template_from_string('{{ 1 }}')) }}"), "1");
    assert_eq!(
        ok(
            "{% extends template_from_string('{% block a %}P{% endblock %}') %}{% block a %}C{{ parent() }}{% endblock %}"
        ),
        "CP"
    );
    assert_eq!(
        ok(
            "{% embed template_from_string('[{% block a %}E{% endblock %}]') %}{% block a %}X{% endblock %}{% endembed %}"
        ),
        "[X]"
    );
    assert_eq!(
        ok("{% import template_from_string('{% macro m() %}M{% endmacro %}') as h %}{{ h.m() }}"),
        "M"
    );
    assert_eq!(ok("{% include [template_from_string('a'), 'nope'] %}"), "a");
    assert_eq!(ok("{% include ['nope', template_from_string('b')] %}"), "b");
    assert_eq!(
        ok("{% include template_from_string('{{ v }}') with {v: 3} only %}"),
        "3"
    );
}

#[test]
fn template_from_string_names_and_errors() {
    assert_eq!(ok("{% include template_from_string('x', 'my') %}"), "x");
    let e = err("{% include template_from_string('{% if %}') %}");
    assert!(e.contains("Unexpected token"), "{e}");
    let e = err("{% include template_from_string('{{ 1 ') %}");
    assert!(e.contains("Unclosed \"variable\""), "{e}");
    assert!(!err("{{ template_from_string(1) }}").is_empty());
}

#[derive(Debug)]
struct Bag;

impl Object for Bag {
    fn type_name(&self) -> &str {
        "Bag"
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn iterate(&self) -> Option<Vec<(Value, Value)>> {
        Some(vec![(Value::str("k"), Value::str("v"))])
    }
}

#[test]
fn include_accepts_iterable_objects_as_variables() {
    let mut data = Array::new();
    data.insert(
        Key::from_str_normalized("bag"),
        Value::Object(Arc::new(Bag)),
    );
    let out = render(
        &[
            ("index", "{% include 'f' with bag only %}"),
            ("f", "[{{ k }}]"),
        ],
        data,
    )
    .unwrap();
    assert_eq!(out, "[v]");
}

#[test]
fn embed_ignore_missing_skips_a_missing_parent() {
    assert_eq!(
        ok("a{% embed 'nope' ignore missing %}{% endembed %}b"),
        "ab"
    );
    assert!(err("a{% embed 'nope' %}{% endembed %}b").contains("Template \"nope\" is not defined"));
}

#[test]
fn parent_without_a_parent_block_fails() {
    let e = err("{% extends 'base' %}{% block b %}{{ parent() }}{% endblock %}");
    assert!(!e.is_empty());
    let e = render(
        &[
            (
                "index",
                "{% extends 'base' %}{% block b %}{{ parent() }}{% endblock %}",
            ),
            ("base", "{{ block('b') }}"),
        ],
        Array::new(),
    )
    .unwrap_err()
    .to_string();
    assert!(
        e.contains("should not call parent()")
            && e.contains("does not exist in the parent template"),
        "{e}"
    );
}

#[test]
fn block_defined_checks_follow_the_lineage() {
    let templates = [
        ("index", "{% extends 'mid' %}{% block c %}{% endblock %}"),
        ("mid", "{% extends 'base' %}{% block b %}{% endblock %}"),
        (
            "base",
            "{% block a %}{{ block('b') is defined ? 'y' : 'n' }}{{ block('z', 'base') is defined ? 'y' : 'n' }}{{ block('a', 'base') is defined ? 'y' : 'n' }}{% endblock %}",
        ),
    ];
    assert_eq!(render(&templates, Array::new()).unwrap(), "yny");
}

#[test]
fn dump_prints_the_context_or_the_arguments_in_debug_mode() {
    let templates = [(
        "index",
        "{{ dump() }}|{{ dump(1, 'a', [1, {k: null}], 1.5, true) }}",
    )];
    let mut data = Array::new();
    data.insert(Key::from_str_normalized("a"), Value::Int(1));
    let out = env_with(&templates, true).render("index", &data).unwrap();
    assert!(
        out.starts_with("array(1) {\n  [\"a\"]=>\n  int(1)\n}\n|int(1)\nstring(1) \"a\"\n"),
        "{out}"
    );
    assert!(out.contains("float(1.5)\nbool(true)\n"), "{out}");
    assert_eq!(
        env_with(&templates, false).render("index", &data).unwrap(),
        "|"
    );
}

#[test]
fn the_macro_host_api_reports_non_string_results() {
    let env = env_with(
        &[(
            "m",
            "{% macro n() %}{{ 1 }}{% endmacro %}{% macro nul() %}{% endmacro %}",
        )],
        false,
    );
    let t = env.load("m").unwrap();
    assert!(t.has_macro("n").0);
    assert!(!t.has_macro("zz").0);
    assert_eq!(t.call_macro("n", &Array::new()).unwrap().output, "1");
    assert_eq!(t.call_macro("nul", &Array::new()).unwrap().output, "");
}

#[test]
fn the_use_tag_is_checked_in_non_strict_sandboxes() {
    let mut env = env_with(
        &[
            ("index", "{% use 'base' %}x"),
            ("base", "{% block a %}A{% endblock %}"),
        ],
        false,
    );
    env.add_extension(SandboxExtension::new(SecurityPolicy::new(), true))
        .unwrap();
    let out = env
        .load("index")
        .unwrap()
        .render_detailed(&Array::new())
        .unwrap();
    assert_eq!(out.output, "x");
    assert!(
        out.deprecations
            .iter()
            .any(|d| d.to_string().contains("\"use\" tag is always allowed"))
    );
    let mut env = env_with(&[("index", "{% use 'base' %}x"), ("base", "")], false);
    env.add_extension(SandboxExtension::new(
        SecurityPolicy::new().with_strict(true),
        true,
    ))
    .unwrap();
    let e = env.render("index", &Array::new()).unwrap_err();
    assert_eq!(
        e.to_string(),
        "Tag \"use\" is not allowed in \"index\" at line 1."
    );
}
