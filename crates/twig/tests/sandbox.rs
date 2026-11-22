//! Port of `Twig\Tests\Sandbox\SandboxTest` and `Twig\Tests\Extension\SandboxBridgeExtensionTest`
//! (the dedicated `Sandbox` and `render_sandboxed()`); policy semantics are covered by
//! `render_ext_golden.rs` against the PHP oracle.

use std::any::Any;
use std::sync::Arc;
use twig_rs::env::{Autoescape, EnvironmentOptions, Extension, Test};
use twig_rs::ext::SandboxBridgeExtension;
use twig_rs::loader::ArrayLoader;
use twig_rs::runtime::{Natives, Params};
use twig_rs::{Array, Environment, Error, ErrorKind, Object, Sandbox, SecurityPolicy, Value};

fn env(templates: &[(&str, &str)]) -> Environment {
    let mut env = Environment::with_options(EnvironmentOptions {
        autoescape: Autoescape::Off,
        ..EnvironmentOptions::default()
    });
    let loader = ArrayLoader::new();
    for (n, s) in templates {
        loader.set_template(*n, *s);
    }
    env.set_loader(loader);
    env
}

fn strict() -> SecurityPolicy {
    SecurityPolicy::new().with_strict(true)
}

fn ctx(pairs: &[(&str, Value)]) -> Array {
    let mut a = Array::new();
    for (k, v) in pairs {
        a.insert(twig_rs::Key::from(*k), v.clone());
    }
    a
}

fn class_and_message(e: &Error) -> (&'static str, String) {
    (e.php_class(), e.to_string())
}

/// A host extension with a `funky` test (always true).
struct Funky;

impl Extension for Funky {
    fn name(&self) -> &str {
        "Funky"
    }
    fn tests(&self) -> Vec<Test> {
        vec![Test::new("funky")]
    }
    fn register_natives(&self, natives: &mut Natives) {
        natives.test("funky", Params::new().req("value"), |_, _| {
            Ok(Value::Bool(true))
        });
    }
}

fn with_funky(mut e: Environment) -> Environment {
    e.add_extension(Funky).unwrap();
    e
}

#[derive(Debug)]
struct Foo;

impl Object for Foo {
    fn type_name(&self) -> &str {
        "Foo"
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn property(&self, name: &str) -> Option<Value> {
        (name == "bar").then(|| Value::str("bar"))
    }
    fn has_method(&self, name: &str) -> bool {
        name.eq_ignore_ascii_case("hello")
    }
    fn call_method(&self, _: &str, _: &[Value]) -> Option<Result<Value, Error>> {
        Some(Ok(Value::str("hi")))
    }
}

#[test]
fn renders_allowed_constructs() {
    let sandbox = Sandbox::new(
        env(&[("index", "{% if greet %}Hello {{ name|upper }}{% endif %}")]),
        strict().with_tags(&["if"]).with_filters(&["upper"]),
    )
    .unwrap();
    let out = sandbox
        .render(
            "index",
            &ctx(&[("greet", true.into()), ("name", Value::str("fabien"))]),
        )
        .unwrap();
    assert_eq!(out, "Hello FABIEN");
}

#[test]
fn a_non_strict_policy_is_rejected() {
    let err = Sandbox::new(env(&[]), SecurityPolicy::new()).err().unwrap();
    assert_eq!(
        err,
        "The sandbox requires a strict security policy, call \"setStrict(true)\" on a dedicated policy for this sandbox."
    );
}

#[test]
fn an_already_used_environment_is_rejected() {
    let e = env(&[("index", "plain content")]);
    e.render("index", &Array::new()).unwrap();
    let err = Sandbox::new(e, strict()).err().unwrap();
    assert!(err.contains("must be dedicated to it"), "{err}");
}

#[test]
fn an_environment_with_a_sandbox_extension_is_rejected() {
    let mut e = env(&[]);
    e.add_extension(twig_rs::ext::SandboxExtension::new(strict(), false))
        .unwrap();
    let err = Sandbox::new(e, strict()).err().unwrap();
    assert!(err.contains("must be dedicated to it"), "{err}");
}

#[test]
fn the_environment_stays_sandboxed() {
    let sandbox = Sandbox::new(env(&[("index", "{{ 'a'|upper }}")]), strict()).unwrap();
    let e = sandbox
        .environment()
        .render("index", &Array::new())
        .unwrap_err();
    assert_eq!(
        e.php_class(),
        "Twig\\Sandbox\\SecurityNotAllowedFilterError"
    );
}

#[test]
fn disallowed_constructs_are_rejected_with_their_source() {
    let cases = [
        (
            "{% if 1 %}x{% endif %}",
            "Twig\\Sandbox\\SecurityNotAllowedTagError",
            "Tag \"if\" is not allowed in \"index\" at line 1.",
        ),
        (
            "{{ 'a'|upper }}",
            "Twig\\Sandbox\\SecurityNotAllowedFilterError",
            "Filter \"upper\" is not allowed in \"index\" at line 1.",
        ),
        (
            "{{ max(1, 2) }}",
            "Twig\\Sandbox\\SecurityNotAllowedFunctionError",
            "Function \"max\" is not allowed in \"index\" at line 1.",
        ),
        (
            "{{ 1 is funky }}",
            "Twig\\Sandbox\\SecurityNotAllowedTestError",
            "Test \"funky\" is not allowed in \"index\" at line 1.",
        ),
    ];
    for (tpl, class, message) in cases {
        let sandbox = Sandbox::new(with_funky(env(&[("index", tpl)])), strict()).unwrap();
        let e = sandbox.render("index", &Array::new()).unwrap_err();
        assert_eq!(e.kind(), ErrorKind::Security);
        assert_eq!(class_and_message(&e), (class, message.to_owned()), "{tpl}");
    }
}

#[test]
fn an_allowed_test_is_accepted() {
    let sandbox = Sandbox::new(
        with_funky(env(&[("index", "{{ 1 is funky ? 'y' : 'n' }}")])),
        strict().with_tests(&["funky"]),
    )
    .unwrap();
    assert_eq!(sandbox.render("index", &Array::new()).unwrap(), "y");
}

#[test]
fn method_and_property_access_follow_the_policy() {
    let data = ctx(&[("o", Value::Object(Arc::new(Foo)))]);
    let render = |policy: SecurityPolicy, tpl: &str| {
        Sandbox::new(env(&[("index", tpl)]), policy)
            .unwrap()
            .render("index", &data)
    };
    let e = render(strict(), "{{ o.hello() }}").unwrap_err();
    assert_eq!(
        class_and_message(&e),
        (
            "Twig\\Sandbox\\SecurityNotAllowedMethodError",
            "Calling \"hello\" method on a \"Foo\" object is not allowed in \"index\" at line 1."
                .to_owned()
        )
    );
    assert_eq!(
        render(strict().with_methods("Foo", &["HELLO"]), "{{ o.hello() }}").unwrap(),
        "hi"
    );
    let e = render(strict(), "{{ o.bar }}").unwrap_err();
    assert_eq!(
        e.php_class(),
        "Twig\\Sandbox\\SecurityNotAllowedPropertyError"
    );
    assert_eq!(
        render(strict().with_properties("Foo", &["bar"]), "{{ o.bar }}").unwrap(),
        "bar"
    );
}

#[test]
fn included_templates_are_sandboxed() {
    let sandbox = Sandbox::new(
        env(&[("index", "{% include 'inc' %}"), ("inc", "{{ 'a'|upper }}")]),
        strict().with_tags(&["include"]),
    )
    .unwrap();
    let e = sandbox.render("index", &Array::new()).unwrap_err();
    assert_eq!(
        e.to_string(),
        "Filter \"upper\" is not allowed in \"inc\" at line 1."
    );
}

#[test]
fn the_extends_and_use_tags_must_be_allowed_in_strict_mode() {
    let templates = [
        ("base", "{% block a %}A{% endblock %}"),
        ("child", "{% extends 'base' %}"),
        ("user", "{% use 'base' %}x"),
    ];
    for (tpl, tag) in [("child", "extends"), ("user", "use")] {
        let sandbox = Sandbox::new(env(&templates), strict()).unwrap();
        let e = sandbox.render(tpl, &Array::new()).unwrap_err();
        assert_eq!(e.raw_message(), format!("Tag \"{tag}\" is not allowed."));
        let sandbox = Sandbox::new(env(&templates), strict().with_tags(&[tag, "block"])).unwrap();
        assert!(sandbox.render(tpl, &Array::new()).is_ok(), "{tpl}");
    }
}

#[test]
fn auto_escaping_requires_the_escape_filter() {
    let mut e = Environment::with_options(EnvironmentOptions::default());
    let loader = ArrayLoader::new();
    loader.set_template("index", "{{ v }}");
    e.set_loader(loader);
    let sandbox = Sandbox::new(e, strict()).unwrap();
    let data = ctx(&[("v", Value::str("a&b"))]);
    let err = sandbox.render("index", &data).unwrap_err();
    assert_eq!(err.raw_message(), "Filter \"escape\" is not allowed.");
    let mut e = Environment::with_options(EnvironmentOptions::default());
    let loader = ArrayLoader::new();
    loader.set_template("index", "{{ v }}");
    e.set_loader(loader);
    let sandbox = Sandbox::new(e, strict().with_filters(&["escape"])).unwrap();
    assert_eq!(sandbox.render("index", &data).unwrap(), "a&amp;b");
}

#[test]
fn render_block_and_create_template_are_sandboxed() {
    let sandbox = Sandbox::new(
        env(&[("index", "{% block b %}x{{ 'a'|upper }}{% endblock %}")]),
        strict().with_tags(&["block"]),
    )
    .unwrap();
    let e = sandbox
        .render_block("index", "b", &Array::new())
        .unwrap_err();
    assert_eq!(
        e.php_class(),
        "Twig\\Sandbox\\SecurityNotAllowedFilterError"
    );
    let template = sandbox
        .create_template("{{ 'a'|lower }}", Some("adhoc"))
        .unwrap();
    let e = template.render(&Array::new()).unwrap_err();
    assert_eq!(
        e.to_string(),
        "Filter \"lower\" is not allowed in \"adhoc (string template 6813ce1ecce10bd345bf33f3de693867)\" at line 1."
    );
}

// ---- SandboxBridgeExtensionTest

fn trusted(template: &str) -> Environment {
    let sandbox_env = env(&[("content", "<strong>{{ name }}</strong>")]);
    let sandbox = Sandbox::new(sandbox_env, strict().with_filters(&["escape"])).unwrap();
    let mut e = Environment::with_options(EnvironmentOptions::default());
    let loader = ArrayLoader::new();
    loader.set_template("index", template);
    e.set_loader(loader);
    e.add_extension(SandboxBridgeExtension).unwrap();
    e.set_sandbox_runtime(Arc::new(sandbox));
    e
}

fn run(template: &str) -> Result<String, Error> {
    trusted(template).render("index", &Array::new())
}

#[test]
fn renders_output_safe_for_the_declared_strategy() {
    assert_eq!(
        run("{{ render_sandboxed('content', {name: 'Fabien'}, 'html') }}").unwrap(),
        "<strong>Fabien</strong>"
    );
}

#[test]
fn escapes_output_for_another_strategy() {
    assert_eq!(
        run("{% autoescape 'js' %}{{ render_sandboxed('content', {name: 'Fabien'}, 'html') }}{% endautoescape %}")
            .unwrap(),
        "\\u003Cstrong\\u003EFabien\\u003C\\/strong\\u003E"
    );
}

#[test]
fn supports_named_and_normalized_named_output_strategies() {
    for name in ["output_strategy", "outputStrategy"] {
        let tpl =
            format!("{{{{ render_sandboxed('content', {{name: 'Fabien'}}, {name}: 'html') }}}}");
        assert_eq!(run(&tpl).unwrap(), "<strong>Fabien</strong>", "{name}");
    }
}

#[test]
fn rejects_invalid_output_strategies() {
    let literal = "The \"output_strategy\" argument of the \"render_sandboxed\" function must be a non-empty literal string other than \"all\"";
    for (tpl, message) in [
        (
            "{{ render_sandboxed('content', {name: 'Fabien'}, strategy) }}",
            literal,
        ),
        (
            "{{ render_sandboxed('content', {name: 'Fabien'}, 'all') }}",
            literal,
        ),
        (
            "{{ render_sandboxed('content', {name: 'Fabien'}, '') }}",
            literal,
        ),
        (
            "{{ render_sandboxed('content', {name: 'Fabien'}) }}",
            "Value for argument \"output_strategy\" is required",
        ),
    ] {
        let e = trusted(tpl).load("index").err().unwrap();
        assert!(e.is_syntax(), "{tpl}");
        assert!(
            e.raw_message().starts_with(message),
            "{tpl}: {}",
            e.raw_message()
        );
    }
}

#[test]
fn security_errors_of_the_sandboxed_template_propagate() {
    let sandbox_env = env(&[("content", "{{ name|upper }}")]);
    let sandbox = Sandbox::new(sandbox_env, strict()).unwrap();
    let mut e = Environment::with_options(EnvironmentOptions::default());
    let loader = ArrayLoader::new();
    loader.set_template(
        "index",
        "{{ render_sandboxed('content', {name: 'x'}, 'html') }}",
    );
    e.set_loader(loader);
    e.add_extension(SandboxBridgeExtension).unwrap();
    e.set_sandbox_runtime(Arc::new(sandbox));
    let err = e.render("index", &Array::new()).unwrap_err();
    assert_eq!(
        err.php_class(),
        "Twig\\Sandbox\\SecurityNotAllowedFilterError"
    );
}

#[test]
fn a_missing_runtime_is_reported() {
    let mut e = Environment::with_options(EnvironmentOptions::default());
    let loader = ArrayLoader::new();
    loader.set_template("index", "{{ render_sandboxed('content', {}, 'html') }}");
    e.set_loader(loader);
    e.add_extension(SandboxBridgeExtension).unwrap();
    let err = e.render("index", &Array::new()).unwrap_err();
    assert!(err.raw_message().contains("SandboxBridgeRuntime"), "{err}");
}

#[test]
fn the_context_must_be_an_array() {
    let err = run("{{ render_sandboxed('content', 1, 'html') }}").unwrap_err();
    assert!(err.raw_message().contains("must be of type array"), "{err}");
}

#[test]
fn the_use_tag_is_checked_when_blocks_are_resolved_without_displaying() {
    let templates = [
        ("index", "{% use 'base' %}"),
        ("base", "{% block a %}A{% endblock %}"),
    ];
    let sandbox = Sandbox::new(env(&templates), strict().with_tags(&["block"])).unwrap();
    let e = sandbox
        .render_block("index", "a", &Array::new())
        .unwrap_err();
    assert_eq!(
        e.to_string(),
        "Tag \"use\" is not allowed in \"index\" at line 1."
    );
    let sandbox = Sandbox::new(env(&templates), strict().with_tags(&["use", "block"])).unwrap();
    assert_eq!(
        sandbox.render_block("index", "a", &Array::new()).unwrap(),
        "A"
    );
}

#[test]
fn the_use_tag_is_checked_once_per_render() {
    let templates = [
        ("index", "{% use 'base' %}{{ block('a') }}{{ block('a') }}"),
        ("base", "{% block a %}A{% endblock %}"),
    ];
    let sandbox = Sandbox::new(
        env(&templates),
        strict()
            .with_tags(&["use", "block"])
            .with_functions(&["block"]),
    )
    .unwrap();
    assert_eq!(sandbox.render("index", &Array::new()).unwrap(), "AA");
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
    fn offset(&self, key: &Value) -> Option<Option<Value>> {
        Some(matches!(key, Value::Str(s) if &**s == "k").then(|| Value::str("v")))
    }
}

#[test]
fn array_access_objects_need_the_property_to_be_allowed_in_a_sandbox() {
    let data = ctx(&[("o", Value::Object(Arc::new(Bag)))]);
    let render = |policy: SecurityPolicy, tpl: &str| {
        Sandbox::new(env(&[("index", tpl)]), policy)
            .unwrap()
            .render("index", &data)
    };
    assert_eq!(
        render(strict().with_properties("Bag", &["k"]), "{{ o['k'] }}").unwrap(),
        "v"
    );
    let e = render(strict(), "{{ o['k'] }}").unwrap_err();
    assert_eq!(
        class_and_message(&e),
        (
            "Twig\\Sandbox\\SecurityNotAllowedPropertyError",
            "Calling \"k\" property on a \"Bag\" object is not allowed in \"index\" at line 1."
                .to_owned()
        )
    );
}
