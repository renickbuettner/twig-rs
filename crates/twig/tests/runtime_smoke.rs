//! End-to-end rendering through the public API.

use twig_rs::env::EnvironmentOptions;
use twig_rs::loader::ArrayLoader;
use twig_rs::{Array, Environment, Value};

fn env(templates: &[(&str, &str)]) -> Environment {
    let mut env = Environment::with_options(EnvironmentOptions {
        strict_variables: true,
        ..EnvironmentOptions::default()
    });
    let loader = ArrayLoader::new();
    for (n, s) in templates {
        loader.set_template(*n, *s);
    }
    env.set_loader(loader);
    env
}

fn ctx(pairs: &[(&str, Value)]) -> Array {
    let mut a = Array::new();
    for (k, v) in pairs {
        a.insert_str(k, v.clone());
    }
    a
}

fn render(src: &str, c: &Array) -> String {
    let e = env(&[("t.twig", src)]);
    match e.render("t.twig", c) {
        Ok(s) => s,
        Err(err) => format!("ERR {err}"),
    }
}

#[test]
fn prints_and_escapes() {
    let c = ctx(&[("a", Value::str("<b>"))]);
    assert_eq!(render("Hi {{ a }}!", &c), "Hi &lt;b&gt;!");
    assert_eq!(render("{{ a|raw }}", &c), "<b>");
    assert_eq!(render("{{ 1 + 2 * 3 }}", &c), "7");
}

#[test]
fn control_flow() {
    let c = ctx(&[("xs", Value::list([Value::Int(1), Value::Int(2)]))]);
    assert_eq!(
        render("{% for x in xs %}{{ loop.index }}={{ x }},{% endfor %}", &c),
        "1=1,2=2,"
    );
    assert_eq!(
        render("{% for x in [] %}a{% else %}none{% endfor %}", &c),
        "none"
    );
    assert_eq!(
        render(
            "{% set y = 3 %}{% if y > 2 %}big{% else %}small{% endif %}",
            &c
        ),
        "big"
    );
    assert_eq!(render("{{ xs|join('-') }}|{{ xs|length }}", &c), "1-2|2");
}

#[test]
fn inheritance() {
    let e = env(&[
        ("base.twig", "[{% block a %}base{% endblock %}]"),
        (
            "child.twig",
            "{% extends 'base.twig' %}{% block a %}child+{{ parent() }}{% endblock %}",
        ),
    ]);
    assert_eq!(
        e.render("child.twig", &Array::new()).unwrap_or_default(),
        "[child+base]"
    );
}

#[test]
fn undefined_variable_is_an_error() {
    let c = Array::new();
    assert!(render("{{ nope }}", &c).starts_with("ERR Variable \"nope\" does not exist"));
}

#[test]
fn apply_filters_the_captured_body() {
    let c = ctx(&[("v", Value::str("x"))]);
    assert_eq!(
        render("{% apply upper %}hi {{ v }}{% endapply %}", &c),
        "HI X"
    );
    assert_eq!(render("{% set a %}k{% endset %}[{{ a }}]", &c), "[k]");
}
