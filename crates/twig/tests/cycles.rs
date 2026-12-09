use twig_rs::loader::ArrayLoader;
use twig_rs::{Array, Environment};

fn env(templates: &[(&str, &str)]) -> Environment {
    let mut env = Environment::new();
    env.set_loader(ArrayLoader::with_templates(templates.iter().copied()));
    env
}

fn empty() -> Array {
    Array::new()
}

#[test]
fn self_use_trait_returns_runtime_error() {
    let env = env(&[(
        "a.twig",
        "{% use \"a.twig\" %}{% block body %}a{% endblock %}",
    )]);
    let err = env.render("a.twig", empty()).unwrap_err();
    assert!(err.to_string().contains("Circular trait"));
}

#[test]
fn mutual_use_traits_return_runtime_error() {
    let env = env(&[
        ("a.twig", "{% use \"b.twig\" %}{% block a %}a{% endblock %}"),
        ("b.twig", "{% use \"a.twig\" %}{% block b %}b{% endblock %}"),
    ]);
    let err = env.render("a.twig", empty()).unwrap_err();
    assert!(err.to_string().contains("Circular trait"));
}

#[test]
fn cyclic_extends_block_lookup_returns_runtime_error() {
    let env = env(&[
        ("main.twig", "{{ block('missing', 'a.twig') }}"),
        ("a.twig", "{% extends \"b.twig\" %}"),
        ("b.twig", "{% extends \"a.twig\" %}"),
    ]);
    let err = env.render("main.twig", empty()).unwrap_err();
    assert!(
        err.to_string().contains("Circular template inheritance"),
        "unexpected error: {err}"
    );
}

#[test]
fn cyclic_extends_has_block_returns_runtime_error() {
    let env = env(&[
        ("main.twig", "{{ block('missing', 'a.twig') is defined }}"),
        ("a.twig", "{% extends \"b.twig\" %}"),
        ("b.twig", "{% extends \"a.twig\" %}"),
    ]);
    let err = env.render("main.twig", empty()).unwrap_err();
    assert!(
        err.to_string().contains("Circular template inheritance"),
        "unexpected error: {err}"
    );
}

#[test]
fn cyclic_extends_macro_lookup_returns_runtime_error() {
    let env = env(&[
        ("main.twig", "{% import \"a.twig\" as m %}{{ m.missing() }}"),
        ("a.twig", "{% extends \"b.twig\" %}"),
        ("b.twig", "{% extends \"a.twig\" %}"),
    ]);
    let err = env.render("main.twig", empty()).unwrap_err();
    assert!(
        err.to_string().contains("Circular template inheritance"),
        "unexpected error: {err}"
    );
}
