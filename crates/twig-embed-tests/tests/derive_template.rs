//! `#[derive(Template)]`: path resolution, debug/release behaviour, loaders, errors.

use twig_embed_tests::app_templates;
use twig_embed_tests::pages::{Badge, Broken, Card, Home, Post, Sum, Typo};
use twig_rs::derive::{DerivedTemplate, TemplateSet};
use twig_rs::loader::ChainLoader;
use twig_rs::{Environment, ErrorKind, testing};

#[derive(twig_rs::ToValue, twig_rs::Template)]
#[allow(dead_code)]
#[template(source = "{{ value }}")]
struct FnBound<T>
where
    T: Fn() -> bool,
{
    value: &'static str,
    #[twig(skip)]
    callback: T,
}

fn env() -> Environment {
    let mut env = Environment::new();
    env.set_loader(app_templates());
    env
}

fn home() -> Home {
    Home {
        title: "News".into(),
        posts: vec![
            Post {
                title: "A".into(),
                author: "x",
            },
            Post {
                title: "B".into(),
                author: "y",
            },
        ],
        badge: "new",
        internal: 7,
    }
}

/// `Home` extends `layouts/base.twig` (from `templates!`) and includes `partials/badge.twig`
/// (the derived `Badge`, registered through a `TemplateSet`).
fn chained_env() -> Environment {
    let chain = ChainLoader::new();
    chain.add_loader(app_templates());
    chain.add_loader(TemplateSet::new().with::<Badge>());
    let mut env = Environment::new();
    env.set_loader(chain);
    env
}

#[test]
fn path_next_to_the_rust_file_with_extends_and_include_from_the_environment() {
    let out = home().render(&chained_env()).expect("render");
    assert_eq!(
        out.trim_end(),
        "<main><h1>News</h1><p>A by x</p><p>B by y</p>[new]\n</main>"
    );
    // without the set the include cannot be found, and says so
    let err = home().render(&env()).unwrap_err();
    assert!(err.to_string().contains("partials/badge.twig"), "{err}");
}

#[test]
fn manifest_templates_directory_is_the_fallback() {
    let out = Card { heading: "Hi" }
        .render(&Environment::new())
        .expect("render");
    assert_eq!(out, "card:Hi\n");
    let desc = <Card as DerivedTemplate>::template();
    assert_eq!(desc.name(), "derived/card.twig");
    assert!(
        desc.key().ends_with("templates/derived/card.twig"),
        "{}",
        desc.key()
    );
}

#[test]
fn debug_builds_read_the_file_release_builds_embed() {
    let desc = <Home as DerivedTemplate>::template();
    assert_eq!(desc.is_reloading(), cfg!(debug_assertions));
    assert_eq!(
        desc.path()
            .is_some_and(|p| p.ends_with("src/pages/home.twig")),
        cfg!(debug_assertions)
    );
    let src = desc.source();
    assert!(src.code().contains("{% extends"));
    assert_eq!(src.name(), "home.twig");
}

#[test]
fn inline_source_generics_and_escapes() {
    let env = Environment::new();
    assert_eq!(Sum { a: 2, b: 3 }.render(&env).unwrap(), "2+3=5\ntab\there");
    assert_eq!(
        Sum { a: 1.5, b: 1.0 }.render(&env).unwrap(),
        "1.5+1=2.5\ntab\there"
    );
    let desc = <Sum<u8> as DerivedTemplate>::template();
    assert!(!desc.is_reloading());
    assert_eq!(desc.name(), "Sum");
    assert!(desc.key().ends_with("pages::Sum"), "{}", desc.key());
}

#[test]
fn set_makes_derived_templates_includable() {
    let mut env = Environment::new();
    env.set_loader(TemplateSet::new().with::<Badge>());
    let out = env
        .render("partials/badge.twig", &twig_rs::context! { "label" => "x" })
        .unwrap();
    assert_eq!(out, "[x]\n");
    assert!(env.template_exists("partials/badge.twig"));
    assert!(!env.template_exists("nope"));
}

#[test]
fn render_to_writes_and_errors_leave_the_output_untouched() {
    let env = Environment::new();
    let mut out = String::from(">");
    Card { heading: "a" }.render_to(&env, &mut out).unwrap();
    assert_eq!(out, ">card:a\n");
    let mut out = String::from(">");
    assert!(Broken {}.render_to(&env, &mut out).is_err());
    assert_eq!(out, ">");
}

#[test]
fn syntax_errors_name_the_template_and_check_derived_finds_them() {
    let env = Environment::new();
    let err = Broken {}.render(&env).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Syntax);
    assert!(err.to_string().contains("broken.twig"), "{err}");
    assert!(testing::check_derived::<Broken>(&env).is_err());
    assert!(testing::check_derived::<Card>(&env).is_ok());
}

#[test]
fn strict_variables_catch_a_typo_in_the_template() {
    let lax = Environment::new();
    assert_eq!(Typo {}.render(&lax).unwrap(), "");
    let strict = Environment::builder()
        .strict_variables(true)
        .build()
        .unwrap();
    let err = Typo {}.render(&strict).unwrap_err();
    assert!(err.to_string().contains("missing"), "{err}");
}

#[test]
fn the_cache_is_keyed_by_struct_not_by_content() {
    let env = Environment::new();
    for _ in 0..3 {
        Card { heading: "a" }.render(&env).unwrap();
        Sum { a: 1, b: 2 }.render(&env).unwrap();
        Sum { a: 1.0, b: 2.0 }.render(&env).unwrap();
    }
    // Card + Sum: two entries (Sum<i32> and Sum<f64> share one template)
    assert_eq!(env.cache_stats().entries, 2);
}
