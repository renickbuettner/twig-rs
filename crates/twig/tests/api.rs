//! The public rendering API of `Environment` and `TemplateRef`.

use twig_rs::env::{Autoescape, EnvironmentOptions};
use twig_rs::loader::{ArrayLoader, Loader};
use twig_rs::{Array, Environment, ErrorKind, Source, Value};

fn env_with(templates: &[(&str, &str)]) -> Environment {
    let mut env = Environment::with_options(EnvironmentOptions {
        strict_variables: true,
        ..EnvironmentOptions::default()
    });
    let l = ArrayLoader::new();
    for (n, s) in templates {
        l.set_template(*n, *s);
    }
    env.set_loader(l);
    env
}

fn ctx(k: &str, v: Value) -> Array {
    let mut a = Array::new();
    a.insert_str(k, v);
    a
}

#[test]
fn load_render_and_blocks() {
    let env = env_with(&[(
        "a",
        "{% block x %}X{{ n }}{% endblock %}{% block y %}Y{% endblock %}",
    )]);
    let t = env.load("a").expect("loads");
    assert_eq!(t.name(), "a");
    assert_eq!(
        t.render(&ctx("n", Value::Int(1))).unwrap_or_default(),
        "X1Y"
    );
    assert_eq!(
        t.render_block("x", &ctx("n", Value::Int(2)))
            .unwrap_or_default(),
        "X2"
    );
    assert!(t.has_block("y") && !t.has_block("z"));
    let mut names = t.block_names();
    names.sort();
    assert_eq!(names, ["x", "y"]);
    let err = t
        .render_block("z", &Array::new())
        .err()
        .map(|e| e.to_string());
    assert!(err.is_some_and(|m| m.contains("Block \"z\" on template \"a\" does not exist")));
    assert_eq!(
        env.render("a", &ctx("n", Value::Int(3)))
            .unwrap_or_default(),
        "X3Y"
    );
}

#[test]
fn create_template_and_names() {
    let env = env_with(&[]);
    let t = env.create_template("{{ 1 + 1 }}").expect("compiles");
    assert!(t.name().starts_with("__string_template__"));
    assert_eq!(t.render(&Array::new()).unwrap_or_default(), "2");
    let named = env
        .create_template_named("{{ x }}", Some("mine"))
        .expect("compiles");
    assert!(named.name().starts_with("mine (string template "));
    let err = named.render(&Array::new()).err();
    assert!(err.is_some_and(|e| e.to_string().contains("in \"mine (string template ")));
    // `xxh128("{{ 1 + 1 }}")`, the name PHP derives
    assert_eq!(t.name().len(), "__string_template__".len() + 32);
    assert!(env.create_template("{{ ").is_err());
}

#[test]
fn deprecations_are_reported() {
    let env = env_with(&[(
        "d",
        "{% deprecated 'old thing' package='me' version='2.0' %}ok",
    )]);
    let t = env.load("d").expect("loads");
    let out = t.render_detailed(&Array::new()).expect("renders");
    assert_eq!(out.output, "ok");
    assert_eq!(out.deprecations.len(), 1);
    assert_eq!(
        out.deprecations[0].to_string(),
        "Since me 2.0: old thing in \"d\" at line 1."
    );
    let e2 = env_with(&[("s", "{{ 'a'|spaceless }}")]);
    let t2 = e2.load("s").expect("loads");
    assert!(!t2.load_deprecations().is_empty());
}

#[test]
fn globals_and_constants() {
    let mut env = env_with(&[(
        "g",
        "{{ site }}|{{ constant('MY_CONST') }}|{{ constant('PHP_INT_MAX') }}|{{ n }}",
    )]);
    env.add_global("site", Value::str("S"));
    env.add_constant("MY_CONST", Value::Int(42));
    // The context wins over globals.
    let mut c = ctx("n", Value::Int(1));
    c.insert_str("site", Value::str("override"));
    assert_eq!(
        env.render("g", &c).unwrap_or_default(),
        "override|42|9223372036854775807|1"
    );
    assert_eq!(
        env.render("g", &ctx("n", Value::Int(1)))
            .unwrap_or_default(),
        "S|42|9223372036854775807|1"
    );
}

#[test]
fn loader_errors_and_cache() {
    let mut env = Environment::new();
    let e = env.render("x", &Array::new()).err();
    assert!(e.is_some_and(|e| e.kind() == ErrorKind::Loader));
    assert!(!env.template_exists("x"));
    assert!(env.template_source("x").is_err());
    let l = ArrayLoader::new();
    l.set_template("x", "v1");
    env.set_loader(l);
    assert!(env.template_exists("x"));
    assert_eq!(env.template_source("x").unwrap_or_default(), "v1");
    assert_eq!(env.render("x", &Array::new()).unwrap_or_default(), "v1");
    let missing = env
        .render("nope", &Array::new())
        .err()
        .map(|e| e.to_string());
    assert_eq!(
        missing.as_deref(),
        Some("Template \"nope\" is not defined.")
    );
    env.clear_cache();
    assert_eq!(env.render("x", &Array::new()).unwrap_or_default(), "v1");
}

#[test]
fn loader_trait_objects() {
    let l = ArrayLoader::with_templates([("a", "A")]);
    assert!(l.exists("a") && !l.exists("b"));
    let s: Source = l.source("a").expect("source");
    assert_eq!((s.name(), s.code()), ("a", "A"));
}

#[test]
fn autoescape_strategies() {
    let mut env = Environment::with_options(EnvironmentOptions {
        autoescape: Autoescape::Off,
        ..EnvironmentOptions::default()
    });
    let l = ArrayLoader::new();
    l.set_template("t.twig", "{{ a }}");
    env.set_loader(l);
    assert_eq!(
        env.render("t.twig", &ctx("a", Value::str("<")))
            .unwrap_or_default(),
        "<"
    );
    assert_eq!(env.options().autoescape, Autoescape::Off);
    let (d, p, t) = env.number_format_defaults();
    assert_eq!((d, p.as_str(), t.as_str()), (0, ".", ","));
}

#[test]
fn natives_are_extensible() {
    let mut env = env_with(&[("n", "{{ 'x'|shout }}{{ 3 is lucky ? 'y' : 'n' }}")]);
    // Metadata is registered through an extension; the native body alone is not callable.
    env.natives_mut().filter(
        "shout",
        twig_rs::runtime::Params::new().req("value"),
        |_, a| Ok(Value::from(format!("{:?}!", a[0]))),
    );
    assert!(env.natives().get_filter("shout").is_some());
    assert!(env.natives().get_filter("nope").is_none());
    assert!(env.render("n", &Array::new()).is_err());
}
