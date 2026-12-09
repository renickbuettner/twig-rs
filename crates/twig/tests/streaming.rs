//! Streaming rendering writes template output directly to an `std::io::Write` sink.

use std::io::{self, Write};
use twig_rs::env::{EnvironmentOptions, Limits};
use twig_rs::loader::ArrayLoader;
use twig_rs::{Array, Environment, Sandbox, SecurityPolicy, Value};

fn env(templates: &[(&str, &str)]) -> Environment {
    let mut env = Environment::with_options(EnvironmentOptions::default());
    env.set_loader(ArrayLoader::with_templates(templates.iter().copied()));
    env
}

fn context() -> Array {
    let mut context = Array::new();
    context.insert_str("name", Value::str("Twig"));
    let mut html = "a".repeat(255);
    html.push_str("é<& \"b\">");
    context.insert_str("html", Value::str(html));
    context.insert_str("number", Value::Int(-12345));
    context.insert_str(
        "values",
        Value::Array(Array::from_list([Value::Int(1), Value::Int(2), Value::Int(3)]).into()),
    );
    context
}

#[test]
fn streamed_output_matches_string_rendering() {
    let templates = [
        ("plain", "plain text\n"),
        ("variables", "Hello {{ name }}!"),
        ("escaping", "{{ html|e }}"),
        ("integer", "{{ number }}"),
        ("loop", "{% for value in values %}[{{ value }}]{% endfor %}"),
        (
            "macro",
            "{% macro greeting(name) %}Hello {{ name }}{% endmacro %}{{ _self.greeting(name) }}",
        ),
        (
            "capture",
            "{% set captured %}<b>{{ name }}</b>{% endset %}[{{ captured }}]",
        ),
        ("base", "base[{% block body %}base body{% endblock %}]"),
        (
            "middle",
            "{% extends 'base' %}{% block body %}middle({{ parent() }}){% endblock %}",
        ),
        (
            "child",
            "{% extends 'middle' %}{% block body %}child({{ parent() }}){% endblock %}",
        ),
    ];
    let env = env(&templates);
    let context = context();

    for name in [
        "plain",
        "variables",
        "escaping",
        "integer",
        "loop",
        "macro",
        "capture",
        "child",
    ] {
        let expected = env.render(name, &context).unwrap();
        let mut streamed = Vec::new();
        env.load(name)
            .unwrap()
            .render_to_writer(&context, &mut streamed)
            .unwrap();
        assert_eq!(streamed.as_slice(), expected.as_bytes(), "template {name}");
    }

    let expected = env.render("child", &context).unwrap();
    let mut streamed = Vec::new();
    env.render_to_writer("child", &context, &mut streamed)
        .unwrap();
    assert_eq!(streamed.as_slice(), expected.as_bytes());
}

#[test]
fn output_limit_stops_streaming_before_exceeding_the_limit() {
    let mut env = env(&[("t", "{{ value }}xyz")]);
    env.set_limits(Limits {
        max_output_bytes: 10,
        ..Limits::default()
    });
    let mut context = Array::new();
    context.insert_str("value", Value::str("123456789"));
    let mut streamed = Vec::new();
    let error = env
        .render_to_writer("t", &context, &mut streamed)
        .unwrap_err();
    assert!(error.to_string().contains("output exceeded"));
    assert_eq!(streamed, b"123456789");
}

struct FailingWriter;

impl Write for FailingWriter {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::Error::other("writer failure"))
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn writer_errors_are_reported() {
    let env = env(&[("t", "template output")]);
    let error = env
        .render_to_writer("t", Array::new(), &mut FailingWriter)
        .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("Output write failed: writer failure")
    );
}

#[test]
fn sandbox_streaming_enforces_the_sandbox_policy() {
    let sandbox = Sandbox::new(
        env(&[("t", "{{ 'x'|upper }}")]),
        SecurityPolicy::new().with_strict(true),
    )
    .unwrap();
    let mut streamed = Vec::new();
    let error = sandbox
        .render_to_writer("t", Array::new(), &mut streamed)
        .unwrap_err();
    assert_eq!(
        error.php_class(),
        "Twig\\Sandbox\\SecurityNotAllowedFilterError"
    );
    assert!(streamed.is_empty());
}
