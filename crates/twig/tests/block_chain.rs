//! Port of `Twig\Tests\BlockChainTest`.

use std::sync::Arc;
use twig_rs::env::{Autoescape, EnvironmentOptions};
use twig_rs::loader::ArrayLoader;
use twig_rs::{Array, BlockChain, ChainEntry, Environment, Key, Value};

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

fn ctx(pairs: &[(&str, &str)]) -> Array {
    let mut a = Array::new();
    for (k, v) in pairs {
        a.insert(Key::from_str_normalized(k), Value::str(v));
    }
    a
}

fn names(items: &[&str]) -> Vec<ChainEntry<'static>> {
    items
        .iter()
        .map(|n| ChainEntry::Name((*n).to_owned()))
        .collect()
}

fn none() -> Array {
    Array::new()
}

#[test]
fn block_source_is_the_defining_template_and_the_line_of_the_block_tag() {
    let e = env(&[
        (
            "theme",
            "{% extends 'parent' %}\n{% use 'trait' with field as aliased %}\n\n{% block first %}{% endblock %}",
        ),
        ("parent", "\n{% block inherited %}{% endblock %}"),
        ("trait", "{# trait #}\n\n{% block field %}{% endblock %}"),
    ]);
    let chain = BlockChain::new(&e, names(&["theme"]), none()).unwrap();
    for (block, template, line) in [
        ("first", "theme", 4),
        ("inherited", "parent", 2),
        ("aliased", "trait", 3),
    ] {
        let (source, at) = chain.block_source(block, &none()).unwrap();
        assert_eq!((source.name(), at), (template, line), "{block}");
    }
    assert!(chain.block_source("missing", &none()).is_err());
}

#[test]
fn composes_complete_lineages_in_precedence_order() {
    let e = env(&[
        (
            "theme1",
            "{% extends \"parent1\" %}{% block first %}theme1{% endblock %}",
        ),
        (
            "parent1",
            "{% block shared %}parent1{% endblock %}{% block parent1 %}parent1{% endblock %}",
        ),
        (
            "theme2",
            "{% extends \"parent2\" %}{% block shared %}theme2{% endblock %}{% block second %}theme2{% endblock %}",
        ),
        ("parent2", "{% block parent2 %}parent2{% endblock %}"),
    ]);
    let theme2 = e.load("theme2").unwrap();
    let chain = BlockChain::new(
        &e,
        vec![
            ChainEntry::Name("theme1".into()),
            ChainEntry::Template(theme2),
        ],
        none(),
    )
    .unwrap();
    assert_eq!(
        chain.block_names(&none()).unwrap(),
        ["first", "shared", "parent1", "second", "parent2"]
    );
    assert!(chain.has_block("shared", &none()).unwrap());
    assert!(!chain.has_block("missing", &none()).unwrap());
    assert_eq!(chain.render_block("shared", &none()).unwrap(), "parent1");
    assert_eq!(chain.render_block("second", &none()).unwrap(), "theme2");
}

#[test]
fn nested_blocks_use_the_composed_set_and_parent_uses_the_render_context_lineage() {
    let e = env(&[
        (
            "theme",
            "{% extends parent %}{% block field %}theme/{{ parent() }}/{{ block(\"suffix\") }}{% endblock %}",
        ),
        ("parent1", "{% block field %}parent1{% endblock %}"),
        ("parent2", "{% block field %}parent2{% endblock %}"),
        ("suffix", "{% block suffix %}suffix{% endblock %}"),
    ]);
    let chain = BlockChain::new(
        &e,
        names(&["theme", "suffix"]),
        ctx(&[("parent", "parent1")]),
    )
    .unwrap();
    assert_eq!(
        chain.render_block("field", &none()).unwrap(),
        "theme/parent1/suffix"
    );
    assert_eq!(
        chain
            .render_block("field", &ctx(&[("parent", "parent2")]))
            .unwrap(),
        "theme/parent2/suffix"
    );
}

#[test]
fn explicit_template_block_calls_resolve_outside_the_chain_namespace() {
    let e = env(&[
        (
            "theme",
            "{% block field %}{{ block(\"suffix\", \"explicit\") }}{% endblock %}",
        ),
        ("chain", "{% block suffix %}chain{% endblock %}"),
        ("explicit", "{% block suffix %}explicit{% endblock %}"),
    ]);
    let chain = BlockChain::new(&e, names(&["theme", "chain"]), none()).unwrap();
    assert_eq!(chain.render_block("field", &none()).unwrap(), "explicit");
}

#[test]
fn the_constructor_context_is_a_default_the_render_context_can_override() {
    let e = env(&[
        (
            "theme",
            "{% extends parent %}{% block field %}{{ parent() }}{% endblock %}",
        ),
        ("parent1", "{% block field %}one{% endblock %}"),
        ("parent2", "{% block field %}two{% endblock %}"),
    ]);
    let chain = BlockChain::new(&e, names(&["theme"]), ctx(&[("parent", "parent1")])).unwrap();
    assert_eq!(chain.render_block("field", &none()).unwrap(), "one");
    assert_eq!(
        chain
            .render_block("field", &ctx(&[("parent", "parent2")]))
            .unwrap(),
        "two"
    );
    assert_eq!(chain.render_block("field", &none()).unwrap(), "one");
}

#[test]
fn introspection_and_rendering_agree_on_the_same_context() {
    let e = env(&[
        (
            "theme",
            "{% extends parent %}{% block field %}{{ parent() }}{% endblock %}",
        ),
        (
            "parent1",
            "{% block field %}one{% endblock %}{% block only1 %}{% endblock %}",
        ),
        (
            "parent2",
            "{% block field %}two{% endblock %}{% block only2 %}{% endblock %}",
        ),
    ]);
    let chain = BlockChain::new(&e, names(&["theme"]), ctx(&[("parent", "parent1")])).unwrap();
    assert_eq!(chain.block_names(&none()).unwrap(), ["field", "only1"]);
    assert!(chain.has_block("only1", &none()).unwrap());
    assert!(!chain.has_block("only2", &none()).unwrap());
    let context = ctx(&[("parent", "parent2")]);
    assert_eq!(chain.block_names(&context).unwrap(), ["field", "only2"]);
    assert!(!chain.has_block("only1", &context).unwrap());
    assert!(chain.has_block("only2", &context).unwrap());
    assert_eq!(chain.render_block("field", &context).unwrap(), "two");
}

#[test]
fn rendering_through_the_chain_does_not_change_the_loaded_template() {
    let e = env(&[
        (
            "theme",
            "{% extends parent %}{% block field %}{{ parent() }}{% endblock %}",
        ),
        ("parent1", "{% block field %}one{% endblock %}"),
        ("parent2", "{% block field %}two{% endblock %}"),
    ]);
    let template = e.load("theme").unwrap();
    let chain = BlockChain::new(
        &e,
        vec![ChainEntry::Template(template.clone())],
        ctx(&[("parent", "parent1")]),
    )
    .unwrap();
    assert_eq!(chain.render_block("field", &none()).unwrap(), "one");
    assert_eq!(
        template
            .render_block("field", &ctx(&[("parent", "parent2")]))
            .unwrap(),
        "two"
    );
    assert_eq!(chain.render_block("field", &none()).unwrap(), "one");
}

#[test]
fn the_structural_context_includes_environment_globals() {
    let mut e = env(&[
        (
            "theme",
            "{% extends layout %}{% block field %}{{ parent() }}{% endblock %}",
        ),
        ("parent", "{% block field %}parent{% endblock %}"),
    ]);
    e.add_global("layout", Value::str("parent"));
    let chain = BlockChain::new(&e, names(&["theme"]), none()).unwrap();
    assert_eq!(chain.render_block("field", &none()).unwrap(), "parent");
}

#[test]
fn trait_aliases_keep_their_local_parent_lineage() {
    let e = env(&[
        ("base_trait", "{% block field %}base{% endblock %}"),
        (
            "trait",
            "{% use \"base_trait\" %}{% block field %}trait/{{ parent() }}{% endblock %}",
        ),
        ("theme", "{% use \"trait\" with field as aliased %}"),
    ]);
    let chain = BlockChain::new(&e, names(&["theme"]), none()).unwrap();
    assert_eq!(chain.block_names(&none()).unwrap(), ["aliased"]);
    assert_eq!(
        chain.render_block("aliased", &none()).unwrap(),
        "trait/base"
    );
}

#[test]
fn render_failures_are_reported() {
    let e = env(&[(
        "theme",
        "{% block field %}{% set captured %}{{ missing.value }}{% endset %}{% endblock %}",
    )]);
    let chain = BlockChain::new(&e, names(&["theme"]), none()).unwrap();
    let strict = {
        let mut e = Environment::with_options(EnvironmentOptions {
            strict_variables: true,
            ..EnvironmentOptions::default()
        });
        let l = ArrayLoader::new();
        l.set_template(
            "theme",
            "{% block field %}{% set captured %}{{ missing.value }}{% endset %}{% endblock %}",
        );
        e.set_loader(l);
        e
    };
    assert!(chain.render_block("field", &none()).is_ok());
    let chain = BlockChain::new(&strict, names(&["theme"]), none()).unwrap();
    let err = chain.render_block("field", &none()).unwrap_err();
    assert!(
        err.to_string()
            .contains("Variable \"missing\" does not exist"),
        "{err}"
    );
}

#[test]
fn rendering_adds_globals() {
    let mut e = env(&[(
        "theme",
        "{% block field %}{{ local }}:{{ global|default(\"none\") }}{% endblock %}",
    )]);
    e.add_global("global", Value::str("GLOBAL"));
    let chain = BlockChain::new(&e, names(&["theme"]), none()).unwrap();
    assert_eq!(
        chain
            .render_block("field", &ctx(&[("local", "LOCAL")]))
            .unwrap(),
        "LOCAL:GLOBAL"
    );
}

#[test]
fn a_chained_chain_keeps_its_position_in_the_precedence_order() {
    let e = env(&[
        ("override", "{% block field %}override{% endblock %}"),
        (
            "base",
            "{% block field %}base{% endblock %}{% block shared %}base{% endblock %}",
        ),
        (
            "fallback",
            "{% block shared %}fallback{% endblock %}{% block last %}fallback{% endblock %}",
        ),
    ]);
    let base = Arc::new(BlockChain::new(&e, names(&["base"]), none()).unwrap());
    let chain = BlockChain::new(
        &e,
        vec![
            ChainEntry::Name("override".into()),
            ChainEntry::Chain(base.clone()),
            ChainEntry::Name("fallback".into()),
        ],
        none(),
    )
    .unwrap();
    assert_eq!(
        chain.block_names(&none()).unwrap(),
        ["field", "shared", "last"]
    );
    assert_eq!(chain.render_block("field", &none()).unwrap(), "override");
    assert_eq!(chain.render_block("shared", &none()).unwrap(), "base");
    assert_eq!(chain.render_block("last", &none()).unwrap(), "fallback");
    assert_eq!(base.block_names(&none()).unwrap(), ["field", "shared"]);
    assert_eq!(base.render_block("field", &none()).unwrap(), "base");
}

#[test]
fn nested_block_calls_see_the_blocks_of_a_chained_chain() {
    let e = env(&[
        (
            "override",
            "{% block field %}override/{{ block(\"widget\") }}{% endblock %}",
        ),
        (
            "base",
            "{% block field %}base{% endblock %}{% block widget %}base-widget{% endblock %}",
        ),
    ]);
    let inner = Arc::new(BlockChain::new(&e, names(&["base"]), none()).unwrap());
    let chain = BlockChain::new(
        &e,
        vec![
            ChainEntry::Name("override".into()),
            ChainEntry::Chain(inner),
        ],
        none(),
    )
    .unwrap();
    assert_eq!(
        chain.render_block("field", &none()).unwrap(),
        "override/base-widget"
    );
}

#[test]
fn a_chained_chain_is_composed_through_its_whole_lineage() {
    let e = env(&[
        ("override", "{% block field %}override{% endblock %}"),
        (
            "base",
            "{% extends \"layout\" %}{% block widget %}base-widget{% endblock %}",
        ),
        (
            "layout",
            "{% block field %}layout{% endblock %}{% block row %}layout-row{% endblock %}",
        ),
    ]);
    let inner = Arc::new(BlockChain::new(&e, names(&["base"]), none()).unwrap());
    let chain = BlockChain::new(
        &e,
        vec![
            ChainEntry::Name("override".into()),
            ChainEntry::Chain(inner),
        ],
        none(),
    )
    .unwrap();
    assert_eq!(
        chain.block_names(&none()).unwrap(),
        ["field", "widget", "row"]
    );
    assert_eq!(chain.render_block("field", &none()).unwrap(), "override");
    assert_eq!(chain.render_block("row", &none()).unwrap(), "layout-row");
}

#[test]
fn a_chained_chain_keeps_its_own_default_context() {
    let e = env(&[
        ("theme", "{% extends parent %}"),
        ("parent1", "{% block field %}one{% endblock %}"),
        ("parent2", "{% block field %}two{% endblock %}"),
    ]);
    let base =
        Arc::new(BlockChain::new(&e, names(&["theme"]), ctx(&[("parent", "parent1")])).unwrap());
    let chain = BlockChain::new(&e, vec![ChainEntry::Chain(base)], none()).unwrap();
    assert_eq!(chain.render_block("field", &none()).unwrap(), "one");
    assert_eq!(
        chain
            .render_block("field", &ctx(&[("parent", "parent2")]))
            .unwrap(),
        "two"
    );
    assert_eq!(chain.render_block("field", &none()).unwrap(), "one");
}

#[test]
fn a_chained_chain_with_a_dynamic_parent_resolves_against_the_render_context() {
    let e = env(&[
        ("theme", "{% extends parent %}"),
        (
            "parent1",
            "{% block field %}one{% endblock %}{% block only1 %}{% endblock %}",
        ),
        (
            "parent2",
            "{% block field %}two{% endblock %}{% block only2 %}{% endblock %}",
        ),
    ]);
    let inner = Arc::new(BlockChain::new(&e, names(&["theme"]), none()).unwrap());
    let chain = BlockChain::new(&e, vec![ChainEntry::Chain(inner)], none()).unwrap();
    let context = ctx(&[("parent", "parent1")]);
    assert_eq!(chain.block_names(&context).unwrap(), ["field", "only1"]);
    assert_eq!(chain.render_block("field", &context).unwrap(), "one");
    let context = ctx(&[("parent", "parent2")]);
    assert_eq!(chain.block_names(&context).unwrap(), ["field", "only2"]);
    assert_eq!(chain.render_block("field", &context).unwrap(), "two");
}

#[test]
fn invalid_chains_are_rejected() {
    let e = env(&[("a", "{% block x %}{% endblock %}")]);
    let other = env(&[("a", "{% block x %}{% endblock %}")]);
    let empty = BlockChain::new(&e, vec![], none()).err().unwrap();
    assert_eq!(
        empty.raw_message(),
        "A block chain requires at least one template."
    );
    let foreign = other.load("a").unwrap();
    let err = BlockChain::new(&e, vec![ChainEntry::Template(foreign)], none())
        .err()
        .unwrap();
    assert_eq!(
        err.raw_message(),
        "A block chain cannot contain templates from different Twig environments."
    );
    let foreign_chain = Arc::new(BlockChain::new(&other, names(&["a"]), none()).unwrap());
    let err = BlockChain::new(&e, vec![ChainEntry::Chain(foreign_chain)], none())
        .err()
        .unwrap();
    assert_eq!(
        err.raw_message(),
        "A block chain cannot contain a block chain from a different Twig environment."
    );
    assert!(BlockChain::new(&e, names(&["missing"]), none()).is_err());
}

#[test]
fn unknown_blocks_and_circular_inheritance_are_reported() {
    let e = env(&[
        ("a", "{% block x %}{% endblock %}"),
        ("loop", "{% extends parent %}"),
    ]);
    let chain = BlockChain::new(&e, names(&["a"]), none()).unwrap();
    let err = chain.render_block("nope", &none()).unwrap_err();
    assert_eq!(
        err.to_string(),
        "Block \"nope\" on template \"a\" does not exist in \"a\"."
    );
    let looping = BlockChain::new(&e, names(&["loop"]), ctx(&[("parent", "loop")])).unwrap();
    let err = looping.block_names(&none()).unwrap_err();
    assert_eq!(
        err.raw_message(),
        "Circular template inheritance detected while building a block chain from \"loop\"."
    );
}
