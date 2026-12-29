//! Escaper behaviour that needs host objects: stringable safe classes, custom escapers and
//! the `Markup` strategy rules (ports of `EscaperTest`, `EscaperRuntimeTest`, `MarkupTest`).

use std::any::Any;
use std::sync::Arc;
use twig_rs::env::{Autoescape, EnvironmentOptions, StrategyCallback};
use twig_rs::loader::ArrayLoader;
use twig_rs::{Array, Environment, Markup, Object, Value};

#[derive(Debug)]
struct Stringy(&'static str, Vec<String>);

impl Object for Stringy {
    fn type_name(&self) -> &str {
        "App\\Stringy"
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn to_php_string(&self) -> Option<Result<String, twig_rs::Error>> {
        Some(Ok(self.0.to_owned()))
    }
    fn parent_types(&self) -> Vec<String> {
        self.1.clone()
    }
}

#[derive(Debug)]
struct Plain;

impl Object for Plain {
    fn type_name(&self) -> &str {
        "App\\Plain"
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

fn env(autoescape: Autoescape, template: &str) -> Environment {
    let mut env = Environment::with_options(EnvironmentOptions {
        autoescape,
        ..EnvironmentOptions::default()
    });
    let loader = ArrayLoader::new();
    loader.set_template("index.twig", template);
    env.set_loader(loader);
    env
}

fn data(v: Value) -> Array {
    let mut a = Array::new();
    a.insert_str("v", v);
    a
}

fn render(env: &Environment, v: Value) -> String {
    env.render("index.twig", data(v))
        .unwrap_or_else(|e| e.to_string())
}

#[test]
fn stringable_objects_are_escaped_unless_their_class_is_safe() {
    let mut e = env(
        Autoescape::Strategy("html".into()),
        "{{ v }}|{{ v|e('js') }}",
    );
    let o = Value::Object(Arc::new(Stringy("<b>", vec!["App\\Base".into()])));
    assert_eq!(render(&e, o.clone()), "&lt;b&gt;|\\u003Cb\\u003E");
    e.add_safe_class("App\\Base", &["html"]);
    assert_eq!(render(&e, o.clone()), "<b>|\\u003Cb\\u003E");
    e.add_safe_class("\\App\\Stringy", &["js"]);
    assert_eq!(render(&e, o), "<b>|\\u003Cb\\u003E");
}

#[test]
fn explicit_escape_ignores_safe_classes_and_non_stringable_objects_pass_through() {
    let mut e = env(Autoescape::Off, "{{ v|e }}|{{ v|e('js') }}");
    e.add_safe_class("App\\Stringy", &["all"]);
    let o = Value::Object(Arc::new(Stringy("<b>", vec![])));
    assert_eq!(render(&e, o), "&lt;b&gt;|\\u003Cb\\u003E");
    let plain = Value::Object(Arc::new(Plain));
    let e = env(Autoescape::Off, "{{ v|e }}");
    assert!(e.render("index.twig", data(plain)).is_err());
}

#[test]
fn markup_strategies_and_implied_safety() {
    let e = env(
        Autoescape::Strategy("html".into()),
        "{{ v }}|{{ v|e('html_attr') }}|{{ v|e('js') }}",
    );
    let attr = Value::Markup(Arc::new(Markup::safe_for("<a b>", &["html_attr"])));
    // Safe for html and html_attr_relaxed through the implied strategies; escaped otherwise.
    assert_eq!(
        render(&e, attr),
        "<a b>|&lt;a&#x20;b&gt;|\\u003Ca\\u0020b\\u003E"
    );
}

#[test]
fn custom_escapers_receive_the_charset() {
    let mut e = env(
        Autoescape::Off,
        "{{ v|e('twice') }}|{{ v|e('twice', 'ISO-8859-1') }}",
    );
    e.set_escaper("twice", |s, cs| Ok(format!("{s}{s}@{cs}")));
    assert_eq!(render(&e, Value::str("a")), "aa@UTF-8|aa@ISO-8859-1");
    assert_eq!(e.escaper_runtime().escaper_names(), ["twice"]);
}

#[test]
fn autoescape_can_be_chosen_by_callback() {
    let cb = StrategyCallback::new(|name| (name == "index.twig").then(|| "js".to_owned()));
    let e = env(Autoescape::Callback(cb.clone()), "{{ v }}");
    assert_eq!(render(&e, Value::str("<")), "\\u003C");
    assert_eq!(Autoescape::Callback(cb.clone()), Autoescape::Callback(cb));
    let none = env(
        Autoescape::Callback(StrategyCallback::new(|_| None)),
        "{{ v }}",
    );
    assert_eq!(render(&none, Value::str("<")), "<");
}

#[test]
fn invalid_utf8_follows_php_per_strategy() {
    let e = env(
        Autoescape::Strategy("html".into()),
        "{{ v|e('html') }}|{{ v|e('url') }}",
    );
    assert_eq!(
        render(&e, Value::from_bytes(b"a\xC3\x28")),
        "a\u{FFFD}(|a%C3%28"
    );
    for strategy in ["js", "css", "html_attr", "html_attr_relaxed"] {
        let e = env(Autoescape::Off, &format!("{{{{ v|e('{strategy}') }}}}"));
        assert!(
            render(&e, Value::from_bytes(b"\xC3\x28"))
                .contains("The string to escape is not a valid UTF-8 string"),
            "{strategy}"
        );
    }
}

#[test]
fn macros_and_embedded_blocks_keep_the_enclosing_autoescape_strategy() {
    for template in [
        "{% autoescape 'html' %}{% macro m(v) %}{{ v }}{% endmacro %}{% endautoescape %}{% from _self import m %}{{ m(v) }}",
        "{% autoescape 'html' %}{% embed 'part' %}{% block b %}{{ v }}{% endblock %}{% endembed %}{% endautoescape %}",
    ] {
        let mut e = Environment::with_options(EnvironmentOptions {
            autoescape: Autoescape::Off,
            ..EnvironmentOptions::default()
        });
        let loader = ArrayLoader::new();
        loader.set_template("index.twig", template);
        loader.set_template("part", "{% block b %}{% endblock %}");
        e.set_loader(loader);
        assert_eq!(render(&e, Value::str("<")), "&lt;", "{template}");
    }
}
