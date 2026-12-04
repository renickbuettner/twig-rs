//! The call-site macros against the fixture in `crates/twig-embed-tests`.

use twig_embed_tests::{app_templates, sub};
use twig_rs::loader::{ArrayLoader, Loader};
use twig_rs::{Array, Environment, Value};

fn ctx(key: &str, value: &str) -> Array {
    let mut a = Array::new();
    a.insert_str(key, Value::str(value));
    a
}

#[test]
fn templates_resolves_extends_and_include_by_relative_name() {
    let mut env = Environment::new();
    env.set_loader(app_templates());
    let out = env
        .render("page.twig", &ctx("name", "you"))
        .expect("render");
    assert_eq!(out.trim_end(), "<main>Hello you! (note)</main>");
}

#[test]
fn templates_follows_the_profile_and_has_one_type() {
    let dir = app_templates();
    assert_eq!(dir.is_embedded(), !cfg!(debug_assertions));
    for name in ["page.twig", "layouts/base.twig", "partials/note.twig"] {
        assert!(dir.exists(name), "{name}");
    }
    assert!(!dir.exists("missing.twig"));
}

#[test]
fn template_is_relative_to_the_calling_source_file() {
    // `src/sub/page.twig`, not a file next to `src/lib.rs` and not relative to twig-rs
    let (name, code) = sub::page();
    assert_eq!((name, code), ("page.twig", "sub page {{ n }}\n"));
    let (name, code) = sub::page_renamed();
    assert_eq!((name, code), ("pages/sub-page.twig", "sub page {{ n }}\n"));

    let mut env = Environment::new();
    env.set_loader(ArrayLoader::with_templates([
        sub::page(),
        sub::page_renamed(),
    ]));
    assert_eq!(
        env.render("pages/sub-page.twig", &ctx("n", "7"))
            .expect("render"),
        "sub page 7\n"
    );
}
