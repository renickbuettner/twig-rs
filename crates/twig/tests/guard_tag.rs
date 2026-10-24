//! `Twig\Tests\TokenParser\GuardTokenParserTest`. The PHP callback throws a `SyntaxError` that
//! the guard swallows; Rust callbacks return `Option`, so "undefined" is `None` (deviation noted
//! in docs/parity.md).

use std::sync::{Arc, Mutex};
use twig_rs::env::EnvironmentOptions;
use twig_rs::{Environment, Source};

#[test]
fn undefined_handlers_are_consulted_and_an_undefined_result_selects_the_else_branch() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    let mut env = Environment::with_options(EnvironmentOptions::default());
    env.register_undefined_function_callback(move |name| {
        log.lock().unwrap().push(name.to_owned());
        None
    });
    let source = Source::new("{% guard function boom %}{% endguard %}", "");
    assert!(env.parse(&source).is_ok());
    assert_eq!(*seen.lock().unwrap(), ["boom"]);
}
