//! Port of the parts of `EnvironmentTest.php` that are not about PHP code generation or the
//! PHP template cache (`cache`, `auto_reload`, compiled classes, runtime loaders, cloning).

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use twig_rs::ast::{Node, NodeVisitor, VisitContext, expr, stmt};
use twig_rs::env::{
    Autoescape, EnvironmentOptions, Extension, Filter, Function, StrategyCallback, Test,
};
use twig_rs::loader::ArrayLoader;
use twig_rs::parser::Parser;
use twig_rs::parser::tags::TokenParser;
use twig_rs::token::{Token, TokenType};
use twig_rs::{Array, Environment, Error, Value};

fn env_with(templates: &[(&str, &str)]) -> Environment {
    let mut env = Environment::new();
    env.set_loader(ArrayLoader::with_templates(templates.iter().copied()));
    env
}

#[test]
fn version_constants_are_consistent() {
    let (version, extra) = Environment::VERSION
        .split_once('-')
        .unwrap_or((Environment::VERSION, ""));
    assert_eq!(extra, Environment::EXTRA_VERSION);
    let parts: Vec<u32> = version.split('.').filter_map(|p| p.parse().ok()).collect();
    assert_eq!(
        parts,
        [
            Environment::MAJOR_VERSION,
            Environment::MINOR_VERSION,
            Environment::RELEASE_VERSION
        ]
    );
    assert_eq!(
        Environment::VERSION_ID,
        Environment::MAJOR_VERSION * 10_000
            + Environment::MINOR_VERSION * 100
            + Environment::RELEASE_VERSION
    );
    assert_eq!(Environment::VERSION, "3.31.1");
}

#[test]
fn autoescape_option_callback_chooses_the_strategy_per_template() {
    let mut env = Environment::with_options(EnvironmentOptions {
        debug: true,
        autoescape: Autoescape::Callback(StrategyCallback::new(|name| Some(name.to_owned()))),
        ..EnvironmentOptions::default()
    });
    env.set_loader(ArrayLoader::with_templates([
        ("html", "{{ foo }} {{ foo }}"),
        ("js", "{{ bar }} {{ bar }}"),
    ]));
    let mut ctx = Array::new();
    ctx.insert_str("foo", Value::str("foo<br/ >"));
    ctx.insert_str("bar", Value::str("foo<br/ >"));
    assert_eq!(
        env.render("html", &ctx).ok().as_deref(),
        Some("foo&lt;br/ &gt; foo&lt;br/ &gt;")
    );
    assert_eq!(
        env.render("js", &ctx).ok().as_deref(),
        Some("foo\\u003Cbr\\/\\u0020\\u003E foo\\u003Cbr\\/\\u0020\\u003E")
    );
}

#[test]
fn globals_can_be_changed_before_and_after_loading() {
    let mut env = env_with(&[("index", "{{ foo }}")]);
    env.add_global("foo", Value::str("foo"));
    assert_eq!(env.globals().get_str("foo"), Some(&Value::str("foo")));
    env.add_global("foo", Value::str("bar"));
    assert_eq!(env.globals().get_str("foo"), Some(&Value::str("bar")));
    assert_eq!(
        env.render("index", &Array::new()).ok().as_deref(),
        Some("bar")
    );
    // Rust borrows the environment while a template reference lives, so a global can only be
    // changed between uses; unlike PHP no LogicException is needed (see docs/parity.md).
    env.add_global("foo", Value::str("baz"));
    assert_eq!(
        env.render("index", &Array::new()).ok().as_deref(),
        Some("baz")
    );
}

struct Globals(Arc<AtomicUsize>);

impl Extension for Globals {
    fn name(&self) -> &str {
        "Globals"
    }

    fn globals(&self) -> Vec<(String, Value)> {
        let n = self.0.fetch_add(1, Ordering::SeqCst);
        vec![
            ("global_ext".to_owned(), Value::Int(n as i64)),
            ("shadowed".to_owned(), Value::str("extension")),
        ]
    }
}

#[test]
fn resetting_globals_asks_the_extensions_again() {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut env = env_with(&[("index", "{{ global_ext }}-{{ shadowed }}")]);
    assert!(env.add_extension(Globals(calls.clone())).is_ok());
    env.add_global("shadowed", Value::str("added"));
    let g1 = env.globals();
    let g2 = env.globals();
    assert_eq!(g1.get_str("global_ext"), g2.get_str("global_ext"));
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(
        env.render("index", &Array::new()).ok().as_deref(),
        Some("0-added")
    );
    env.reset_globals();
    assert_eq!(
        env.render("index", &Array::new()).ok().as_deref(),
        Some("1-added")
    );
    assert_ne!(
        env.globals().get_str("global_ext"),
        g2.get_str("global_ext")
    );
}

struct TestTag;

impl TokenParser for TestTag {
    fn tag(&self) -> &str {
        "test"
    }

    fn parse(&self, parser: &mut Parser<'_>, token: Token) -> Result<Node, Error> {
        parser.expect(TokenType::BlockEnd)?;
        Ok(stmt::print(
            expr::constant("bar", token.line()),
            token.line(),
        ))
    }
}

struct CountingVisitor(Arc<AtomicUsize>);

impl NodeVisitor for CountingVisitor {
    fn enter_node(&mut self, node: Node, _: &VisitContext<'_>) -> Result<Node, Error> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(node)
    }

    fn leave_node(&mut self, node: Node, _: &VisitContext<'_>) -> Result<Option<Node>, Error> {
        Ok(Some(node))
    }

    fn priority(&self) -> i32 {
        0
    }
}

struct Everything(Arc<AtomicUsize>);

impl Extension for Everything {
    fn name(&self) -> &str {
        "Twig\\Tests\\EnvironmentTest_Extension"
    }

    fn token_parsers(&self) -> Vec<Arc<dyn TokenParser>> {
        vec![Arc::new(TestTag)]
    }

    fn node_visitors(&self) -> Vec<Box<dyn NodeVisitor>> {
        vec![Box::new(CountingVisitor(self.0.clone()))]
    }

    fn filters(&self) -> Vec<Filter> {
        vec![Filter::new("foo_filter")]
    }

    fn tests(&self) -> Vec<Test> {
        vec![Test::new("foo_test")]
    }

    fn functions(&self) -> Vec<Function> {
        vec![Function::new("foo_function")]
    }

    fn globals(&self) -> Vec<(String, Value)> {
        vec![("foo_global".to_owned(), Value::str("foo_global"))]
    }
}

#[test]
fn adding_an_extension_registers_everything_it_provides() {
    let visits = Arc::new(AtomicUsize::new(0));
    let mut env = env_with(&[("t", "A{% test %}B")]);
    assert!(env.add_extension(Everything(visits.clone())).is_ok());
    assert!(env.has_extension("Twig\\Tests\\EnvironmentTest_Extension"));
    assert!(env.token_parser("test").is_some());
    assert!(env.filter("foo_filter").is_some());
    assert!(env.function("foo_function").is_some());
    assert!(env.test("foo_test").is_some());
    assert!(env.globals().get_str("foo_global").is_some());
    assert_eq!(
        env.render("t", &Array::new()).ok().as_deref(),
        Some("AbarB")
    );
    assert!(visits.load(Ordering::SeqCst) > 0, "the node visitor ran");
}

#[test]
fn registering_an_extension_twice_fails() {
    let mut env = env_with(&[]);
    let v = Arc::new(AtomicUsize::new(0));
    assert!(env.add_extension(Everything(v.clone())).is_ok());
    let e = env.add_extension(Everything(v)).err();
    assert_eq!(
        e.as_deref(),
        Some(
            "Unable to register extension \"Twig\\Tests\\EnvironmentTest_Extension\" as it is already registered."
        )
    );
}

#[test]
fn undefined_callbacks_supply_callables_on_demand() {
    let mut env = env_with(&[]);
    env.register_undefined_function_callback(|n| {
        (n == "dynamic").then(|| Function::new("dynamic"))
    });
    env.register_undefined_filter_callback(|n| (n == "dynamic").then(|| Filter::new("dynamic")));
    env.register_undefined_test_callback(|n| (n == "dynamic").then(|| Test::new("dynamic")));
    assert!(env.function("does_not_exist").is_none());
    assert_eq!(
        env.function("dynamic")
            .map(|f| f.name().to_owned())
            .as_deref(),
        Some("dynamic")
    );
    assert!(env.filter("does_not_exist").is_none());
    assert_eq!(
        env.filter("dynamic")
            .map(|f| f.name().to_owned())
            .as_deref(),
        Some("dynamic")
    );
    assert!(env.test("does_not_exist").is_none());
    assert_eq!(
        env.test("dynamic").map(|f| f.name().to_owned()).as_deref(),
        Some("dynamic")
    );
    env.register_undefined_token_parser_callback(|n| {
        (n == "dynamic").then(|| Arc::new(TestTag) as Arc<dyn TokenParser>)
    });
    assert!(env.token_parser("does_not_exist").is_none());
    assert_eq!(
        env.token_parser("dynamic")
            .map(|p| p.tag().to_owned())
            .as_deref(),
        Some("test")
    );
}

#[test]
fn loading_twice_reuses_the_compiled_template_until_the_cache_is_cleared() {
    let loader = Arc::new(ArrayLoader::with_templates([("index.twig", "x")]));
    let mut env = Environment::new();
    env.set_loader(loader.clone());
    assert_eq!(
        env.render("index.twig", &Array::new()).ok().as_deref(),
        Some("x")
    );
    loader.set_template("index.twig", "y");
    // hot cache: the old compilation is used (PHP: `testHotCache`)
    assert_eq!(
        env.render("index.twig", &Array::new()).ok().as_deref(),
        Some("x")
    );
    env.clear_cache();
    assert_eq!(
        env.render("index.twig", &Array::new()).ok().as_deref(),
        Some("y")
    );
}

#[test]
fn a_failing_load_is_a_loader_error() {
    let env = env_with(&[]);
    let e = env.load("nope").err().map(|e| e.to_string());
    assert_eq!(e.as_deref(), Some("Template \"nope\" is not defined."));
}
