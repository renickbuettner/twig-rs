//! `for` loops: the context bookkeeping (`_parent`, `loop`, shadowed names) must look the same
//! whether the interpreter takes the snapshot-free path or the PHP-exact one.

use twig_rs::loader::ArrayLoader;
use twig_rs::{Array, Environment, Value};

fn render(templates: &[(&str, &str)], vars: &[(&str, Value)]) -> String {
    let mut env = Environment::new();
    let l = ArrayLoader::new();
    for (n, s) in templates {
        l.set_template(*n, *s);
    }
    env.set_loader(l);
    let mut ctx = Array::new();
    for (k, v) in vars {
        ctx.insert_str(k, v.clone());
    }
    env.load("main")
        .and_then(|t| t.render(&ctx))
        .unwrap_or_else(|e| format!("ERROR: {e}"))
}

fn one(src: &str) -> String {
    render(&[("main", src)], &[])
}

#[test]
fn body_variables_do_not_leak_but_outer_updates_do() {
    let src = "{% set x = 1 %}{% for i in [1, 2] %}{% set x = i %}{% set y = i %}{% endfor %}\
               {{ x }}{{ y is defined ? 'd' : 'u' }}{{ i is defined ? 'd' : 'u' }}";
    assert_eq!(one(src), "2uu");
}

#[test]
fn loop_variables_restore_shadowed_names() {
    assert_eq!(
        one("{% set i = 'o' %}{% for i in [1, 2] %}{% endfor %}{{ i }}"),
        "o"
    );
    assert_eq!(
        one("{% set loop = 'L' %}{% for i in [1] %}{% endfor %}{{ loop }}"),
        "L"
    );
}

#[test]
fn loop_array_values() {
    let src = "{% for k, v in {a: 1, b: 2} %}{{ loop.index }}{{ loop.revindex }}\
               {{ loop.first ? 'F' : '' }}{{ loop.last ? 'L' : '' }}{{ loop.length }}{{ k }}{{ v }},{% endfor %}";
    assert_eq!(one(src), "12F2a1,21L2b2,");
}

#[test]
fn else_branch_runs_only_for_empty_sequences() {
    assert_eq!(
        one("{% for i in [] %}x{% else %}empty{% endfor %}"),
        "empty"
    );
    assert_eq!(one("{% for i in [1] %}x{% else %}empty{% endfor %}"), "x");
}

#[test]
fn nested_loops_keep_their_own_loop_variable() {
    let src = "{% for a in [1, 2] %}{% for b in [3, 4] %}{{ a }}{{ b }}{{ loop.index }}\
               {% endfor %}{{ loop.index }}{% endfor %}";
    assert_eq!(one(src), "13114212312422");
}

#[test]
fn loop_parent_is_available() {
    let src = "{% for a in [1, 2] %}{% for b in [3] %}{{ loop.parent.loop.index }}{{ a }}{{ b }}\
               {% endfor %}{% endfor %}";
    assert_eq!(one(src), "113223");
}

#[test]
fn included_templates_see_the_loop_context() {
    let t = [
        ("main", "{% for i in [1, 2] %}{% include 'p' %}{% endfor %}"),
        ("p", "[{{ i }}{{ loop.index }}]"),
    ];
    assert_eq!(render(&t, &[]), "[11][22]");
    let only = [
        (
            "main",
            "{% for i in [1] %}{% include 'p' only %}{% endfor %}",
        ),
        ("p", "[{{ i is defined ? 'd' : 'u' }}]"),
    ];
    assert_eq!(render(&only, &[]), "[u]");
}

#[test]
fn sequence_expression_sees_outer_variables_and_loop_is_unset_after() {
    let r = render(
        &[(
            "main",
            "{% for i in items %}{{ i }}{% endfor %}{{ loop is defined ? 'd' : 'u' }}",
        )],
        &[(
            "items",
            Value::array(Array::from_list([Value::Int(7), Value::Int(8)])),
        )],
    );
    assert_eq!(r, "78u");
}

#[test]
fn shadowed_names_return_at_the_end_in_their_old_order() {
    // Verified against PHP Twig 3.31.1: the loop variable is unset and merged back from `_parent`.
    assert_eq!(
        one(
            "{% set i = 0 %}{% set z = 1 %}{% for i in [1] %}{% endfor %}{{ _context|keys|join(',') }}"
        ),
        "z,i"
    );
    assert_eq!(
        one(
            "{% set a = 1 %}{% for a in [1] %}{% for b in [2] %}{% endfor %}{% endfor %}{{ _context|keys|join(',') }}"
        ),
        "a"
    );
}

#[test]
fn loop_properties_are_built_only_when_read_without_changing_results() {
    for (src, expected) in [
        (
            "{% for i in [1, 2, 3] %}{{ loop.last ? i : '' }}{% endfor %}",
            "3",
        ),
        (
            "{% for i in [1, 2, 3] %}{{ loop.revindex0 }}{{ loop.length }}{% endfor %}",
            "231303",
        ),
        (
            "{% for i in [1, 2] %}{{ loop['index'] }}{{ loop.first ? 'F' : '' }}{% endfor %}",
            "1F2",
        ),
        // An inner loop that never reads `loop` leaves the outer one readable in its `else`.
        (
            "{% for a in [1, 2] %}{% for b in [] %}{% else %}{{ loop.index }}{% endfor %}\
             {% for b in [7] %}{{ b }}{% endfor %}{{ loop.last ? 'L' : '' }}{% endfor %}",
            "1727L",
        ),
        (
            "{% set loop = 'o' %}{% for i in [1] %}{{ i }}{% endfor %}{{ loop }}",
            "1o",
        ),
        (
            "{% for i in [1] %}{{ loop.length is defined ? 'd' : 'u' }}{{ loop.nope is defined ? 'd' : 'u' }}{% endfor %}",
            "du",
        ),
    ] {
        assert_eq!(one(src), expected, "{src}");
    }
    // The strict error for an unknown property still names every property `loop` has.
    let mut env = Environment::with_options(twig_rs::env::EnvironmentOptions {
        strict_variables: true,
        ..Default::default()
    });
    env.set_loader(ArrayLoader::with_templates([(
        "main",
        "{% for i in [1] %}{{ loop.nope }}{% endfor %}",
    )]));
    let error = env.render("main", Array::new()).unwrap_err().to_string();
    assert!(
        error.contains("\"index0, index, first, revindex0, revindex, length, last\""),
        "{error}"
    );
}
