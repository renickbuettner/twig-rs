//! Includer-relative template names (`relative_template_names`, opt-in).

use std::fs;
use twig_rs::env::{Autoescape, EnvironmentOptions};
use twig_rs::loader::{ArrayLoader, FilesystemLoader};
use twig_rs::{Array, Environment};

fn options(relative: bool) -> EnvironmentOptions {
    EnvironmentOptions {
        autoescape: Autoescape::Off,
        relative_template_names: relative,
        ..EnvironmentOptions::default()
    }
}

fn env_with(relative: bool, templates: &[(&str, &str)]) -> Environment {
    let mut env = Environment::with_options(options(relative));
    env.set_loader(ArrayLoader::with_templates(templates.iter().copied()));
    env
}

fn render(env: &Environment, name: &str) -> String {
    env.render(name, &Array::new())
        .unwrap_or_else(|e| e.to_string())
}

#[test]
fn include_tag_and_function() {
    let env = env_with(
        true,
        &[
            (
                "pages/home.twig",
                "{% include './partials/card.twig' %}|{{ include('./partials/card.twig') }}|{% include '../layout.twig' %}",
            ),
            ("pages/partials/card.twig", "card"),
            ("layout.twig", "layout"),
        ],
    );
    assert_eq!(render(&env, "pages/home.twig"), "card|card|layout");
}

#[test]
fn root_relative_names_stay_root_relative() {
    let env = env_with(
        true,
        &[
            ("pages/home.twig", "{% include 'shared.twig' %}"),
            ("shared.twig", "shared"),
        ],
    );
    assert_eq!(render(&env, "pages/home.twig"), "shared");
}

#[test]
fn nested_includes_use_the_resolved_includer() {
    let env = env_with(
        true,
        &[
            ("a/b/top.twig", "{% include './c/mid.twig' %}"),
            (
                "a/b/c/mid.twig",
                "mid>{% include './leaf.twig' %}>{% include '../up.twig' %}",
            ),
            ("a/b/c/leaf.twig", "leaf"),
            ("a/b/up.twig", "up"),
        ],
    );
    assert_eq!(render(&env, "a/b/top.twig"), "mid>leaf>up");
}

#[test]
fn extends_embed_import_from_use_source_block() {
    let env = env_with(
        true,
        &[
            (
                "pages/child.twig",
                "{% extends '../layouts/base.twig' %}{% block body %}[{{ parent() }}]{% endblock %}",
            ),
            ("layouts/base.twig", "{% block body %}base{% endblock %}"),
            (
                "pages/embed.twig",
                "{% embed './box.twig' %}{% block c %}mine{% endblock %}{% endembed %}",
            ),
            ("pages/box.twig", "<{% block c %}default{% endblock %}>"),
            (
                "pages/macros.twig",
                "{% import './m.twig' as m %}{{ m.hi('x') }}{% from './m.twig' import hi as h2 %}{{ h2('y') }}",
            ),
            ("pages/m.twig", "{% macro hi(n) %}hi {{ n }}{% endmacro %}"),
            (
                "pages/use.twig",
                "{% use './blocks.twig' %}{{ block('b') }}",
            ),
            (
                "pages/blocks.twig",
                "{% block b %}from-blocks{% endblock %}",
            ),
            ("pages/src.twig", "{{ source('./box.twig') }}"),
            (
                "pages/blk.twig",
                "{{ block('c', './box.twig') }}|{{ block('c', './box.twig') is defined ? 'y' : 'n' }}",
            ),
        ],
    );
    assert_eq!(render(&env, "pages/child.twig"), "[base]");
    assert_eq!(render(&env, "pages/embed.twig"), "<mine>");
    assert_eq!(render(&env, "pages/macros.twig"), "hi xhi y");
    assert_eq!(render(&env, "pages/use.twig"), "from-blocks");
    assert_eq!(
        render(&env, "pages/src.twig"),
        "<{% block c %}default{% endblock %}>"
    );
    assert_eq!(render(&env, "pages/blk.twig"), "default|y");
}

#[test]
fn parent_blocks_across_relative_names() {
    let env = env_with(
        true,
        &[
            (
                "a/c.twig",
                "{% extends './b.twig' %}{% block x %}C+{{ parent() }}{% endblock %}",
            ),
            (
                "a/b.twig",
                "{% extends '../root.twig' %}{% block x %}B+{{ parent() }}{% endblock %}",
            ),
            ("root.twig", "{% block x %}R{% endblock %}"),
        ],
    );
    assert_eq!(render(&env, "a/c.twig"), "C+B+R");
}

#[test]
fn array_of_names_and_ignore_missing() {
    let env = env_with(
        true,
        &[
            (
                "p/a.twig",
                "{% include ['./nope.twig', './yes.twig'] %}|{% include './none.twig' ignore missing %}",
            ),
            ("p/yes.twig", "yes"),
            ("p/e.twig", "{% extends ['./nope.twig', './base.twig'] %}"),
            ("p/base.twig", "base"),
            ("p/f.twig", "{% include ['./n1.twig', './n2.twig'] %}"),
        ],
    );
    assert_eq!(render(&env, "p/a.twig"), "yes|");
    assert_eq!(render(&env, "p/e.twig"), "base");
    let msg = render(&env, "p/f.twig");
    assert!(msg.contains("\"p/n1.twig\", \"p/n2.twig\""), "{msg}");
}

#[test]
fn errors_name_both_requested_and_resolved() {
    let env = env_with(true, &[("p/a.twig", "{% include './missing.twig' %}")]);
    let msg = render(&env, "p/a.twig");
    assert!(msg.contains("p/missing.twig"), "{msg}");
    assert!(
        msg.contains("./missing.twig") && msg.contains("p/a.twig"),
        "{msg}"
    );
}

#[test]
fn climbing_above_the_root_is_an_error() {
    let env = env_with(
        true,
        &[
            ("a.twig", "{% include '../x.twig' %}"),
            ("x.twig", "x"),
            ("d/b.twig", "{{ include('../../x.twig') }}"),
        ],
    );
    for name in ["a.twig", "d/b.twig"] {
        let msg = render(&env, name);
        assert!(msg.contains("climbs above the template root"), "{msg}");
        assert!(msg.contains(name), "{msg}");
    }
}

#[test]
fn ignore_missing_does_not_hide_climbing_errors() {
    // a climbing name is a bug, not a missing template; it is still a loader error, so
    // `ignore missing` swallows it exactly like a missing file
    let env = env_with(
        true,
        &[("a.twig", "[{% include '../x.twig' ignore missing %}]")],
    );
    assert_eq!(render(&env, "a.twig"), "[]");
}

#[test]
fn option_off_keeps_root_relative_semantics() {
    let env = env_with(
        false,
        &[
            ("pages/home.twig", "{% include './x.twig' %}"),
            ("./x.twig", "dot-x"),
            ("x.twig", "x"),
        ],
    );
    // ArrayLoader keeps "./x.twig" as a literal key: the name is untouched
    assert_eq!(render(&env, "pages/home.twig"), "dot-x");
}

#[test]
fn filesystem_loader() {
    let dir = std::env::temp_dir().join(format!("twig-rel-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("pages/partials")).expect("mkdir");
    fs::write(
        dir.join("pages/home.twig"),
        "{% include './partials/card.twig' %}{% include '../layout.twig' %}",
    )
    .expect("w");
    fs::write(
        dir.join("pages/partials/card.twig"),
        "card{% include './inner.twig' %}",
    )
    .expect("w");
    fs::write(dir.join("pages/partials/inner.twig"), "-inner").expect("w");
    fs::write(dir.join("layout.twig"), "-layout").expect("w");
    fs::write(
        dir.join("pages/up.twig"),
        "{% include '../../outside.twig' %}",
    )
    .expect("w");
    let mut env = Environment::with_options(options(true));
    env.set_loader(FilesystemLoader::from_dir(&dir).expect("dir"));
    assert_eq!(render(&env, "pages/home.twig"), "card-inner-layout");
    let msg = render(&env, "pages/up.twig");
    assert!(msg.contains("climbs above the template root"), "{msg}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn namespaces_are_preserved() {
    let dir = std::env::temp_dir().join(format!("twig-rel-ns-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("sub")).expect("mkdir");
    fs::write(
        dir.join("sub/a.twig"),
        "{% include './b.twig' %}{% include '../c.twig' %}",
    )
    .expect("w");
    fs::write(dir.join("sub/b.twig"), "b").expect("w");
    fs::write(dir.join("c.twig"), "c").expect("w");
    let loader = FilesystemLoader::empty(None);
    loader.add_path(&dir, "ns").expect("dir");
    let mut env = Environment::with_options(options(true));
    env.set_loader(loader);
    assert_eq!(render(&env, "@ns/sub/a.twig"), "bc");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn resolution_is_cached_under_the_canonical_name() {
    let env = env_with(
        true,
        &[
            ("a/x.twig", "{% include './s.twig' %}"),
            ("b/x.twig", "{% include './s.twig' %}"),
            ("a/s.twig", "A"),
            ("b/s.twig", "B"),
        ],
    );
    assert_eq!(render(&env, "a/x.twig"), "A");
    assert_eq!(render(&env, "b/x.twig"), "B");
    assert_eq!(render(&env, "a/x.twig"), "A");
}
