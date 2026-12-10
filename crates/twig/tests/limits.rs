//! `Limits`: hostile templates fail with an error instead of hanging or overflowing the stack.

use twig_rs::env::{EnvironmentOptions, Limits};
use twig_rs::loader::ArrayLoader;
use twig_rs::{Array, Environment, Error};

fn env(limits: Limits, code: &str) -> Environment {
    let mut env = Environment::with_options(EnvironmentOptions::default());
    env.set_limits(limits);
    env.set_loader(ArrayLoader::with_templates([("t", code)]));
    env
}

fn render(limits: Limits, code: &str) -> Result<String, Error> {
    env(limits, code).render("t", Array::new())
}

/// Runs `f` on a thread with a fixed 8 MiB stack (unoptimised frames are large).
fn small_stack<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    std::thread::Builder::new()
        .stack_size(8 << 20)
        .spawn(f)
        .and_then(|h| h.join().map_err(|_| std::io::Error::other("panicked")))
        .expect("thread ran")
}

#[test]
fn deep_parentheses_are_a_syntax_error() {
    let code = format!("{{{{ {}1{} }}}}", "(".repeat(100_000), ")".repeat(100_000));
    let e = small_stack(move || render(Limits::default(), &code)).expect_err("rejected");
    assert!(e.to_string().contains("nested more than"), "{e}");
}

#[test]
fn long_operator_chains_are_rejected() {
    let code = format!("{{{{ 1{} }}}}", " + 1".repeat(100_000));
    let e = small_stack(move || render(Limits::default(), &code)).expect_err("rejected");
    assert!(e.to_string().contains("nested more than"), "{e}");
}

#[test]
fn deep_tag_nesting_is_rejected() {
    let code = format!(
        "{}x{}",
        "{% if 1 %}".repeat(50_000),
        "{% endif %}".repeat(50_000)
    );
    let e = small_stack(move || render(Limits::default(), &code)).expect_err("rejected");
    assert!(e.to_string().contains("nested more than"), "{e}");
}

#[test]
fn nesting_just_below_the_limit_still_works() {
    let n = Limits::default().max_nesting - 10;
    let code = format!("{{{{ {}7{} }}}}", "(".repeat(n / 2), ")".repeat(n / 2));
    assert_eq!(
        small_stack(move || render(Limits::default(), &code))
            .ok()
            .as_deref(),
        Some("7")
    );
    let code = format!("{{{{ 1{} }}}}", " + 1".repeat(n - 5));
    let out = small_stack(move || render(Limits::default(), &code));
    assert_eq!(out.ok().as_deref(), Some(&*(n - 4).to_string()));
}

#[test]
fn step_budget_stops_endless_work() {
    let limits = Limits {
        max_steps: 10_000,
        ..Limits::default()
    };
    let code = "{% for i in 1..1000000 %}{% for j in 1..1000000 %}x{% endfor %}{% endfor %}";
    let e = render(limits, code).expect_err("stopped");
    assert!(e.to_string().contains("execution limit"), "{e}");
}

#[test]
fn step_budget_stops_exponential_macro_recursion() {
    let limits = Limits {
        max_steps: 100_000,
        ..Limits::default()
    };
    let code = "{% macro f(n) %}{% if n > 0 %}{{ _self.f(n - 1) }}{{ _self.f(n - 1) }}{% endif %}{% endmacro %}{{ _self.f(60) }}";
    let e = render(limits, code).expect_err("stopped");
    assert!(e.to_string().contains("execution limit"), "{e}");
}

#[test]
fn output_budget_stops_runaway_output() {
    let limits = Limits {
        max_output_bytes: 1_000,
        ..Limits::default()
    };
    let e = render(limits, "{% for i in 1..100000 %}0123456789{% endfor %}").expect_err("stopped");
    assert!(e.to_string().contains("output exceeded"), "{e}");
    assert!(render(limits, "{% for i in 1..10 %}0123456789{% endfor %}").is_ok());
}
#[test]
fn output_budget_rejects_one_oversized_text_node() {
    let limits = Limits {
        max_output_bytes: 10,
        ..Limits::default()
    };
    let e = render(limits, "0123456789x").expect_err("stopped");
    assert!(e.to_string().contains("output exceeded"), "{e}");
}

#[test]
fn output_budget_counts_integer_prints() {
    let limits = Limits {
        max_output_bytes: 10,
        ..Limits::default()
    };
    let e = render(limits, "{% for i in 1..10 %}{{ i }}{% endfor %}").expect_err("stopped");
    assert!(e.to_string().contains("output exceeded"), "{e}");
}

#[test]
fn output_budget_counts_optimized_html_escaping() {
    let limits = Limits {
        max_output_bytes: 10,
        ..Limits::default()
    };
    let e = render(limits, "{% for i in 1..3 %}{{ '<'|e }}{% endfor %}").expect_err("stopped");
    assert!(e.to_string().contains("output exceeded"), "{e}");
}

#[test]
fn range_limit_applies_to_function_and_operator() {
    let limits = Limits {
        max_range_elements: 100,
        ..Limits::default()
    };
    assert!(render(limits, "{{ range(1, 1000)|length }}").is_err());
    assert!(render(limits, "{{ (1..1000)|length }}").is_err());
    assert_eq!(
        render(limits, "{{ (1..50)|length }}").ok().as_deref(),
        Some("50")
    );
}

#[test]
fn array_nesting_limit_stops_growing_structures() {
    let limits = Limits {
        max_value_depth: 50,
        ..Limits::default()
    };
    let e = render(
        limits,
        "{% set a = [] %}{% for i in 1..1000 %}{% set a = [a] %}{% endfor %}",
    )
    .expect_err("stopped");
    assert!(e.to_string().contains("nested more than 50"), "{e}");
}

#[test]
fn defaults_leave_normal_templates_alone() {
    let out = render(Limits::default(), "{% for i in 1..100000 %}{% endfor %}ok");
    assert_eq!(out.ok().as_deref(), Some("ok"));
}

#[test]
fn regex_backtracking_budget_is_host_configurable() {
    let code = "{{ 'aX' matches '/^(a+)+$/' }}";
    let limits = Limits {
        max_regex_backtracks: 1,
        ..Limits::default()
    };
    let e = render(limits, code).expect_err("backtrack budget exceeded");
    assert!(e.raw_message().contains("Backtrack limit exhausted"), "{e}");
    assert_eq!(render(Limits::default(), code).unwrap(), "0");
}
