//! The JS-facing engine, exercised from Rust through `wasm-bindgen-test` (Node runner).
#![cfg(target_arch = "wasm32")]

use js_sys::{Function, Reflect};
use twig_wasm::Engine;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_test::*;

fn js(code: &str) -> JsValue {
    Function::new_no_args(&format!("return ({code});"))
        .call0(&JsValue::UNDEFINED)
        .expect("js evaluates")
}

fn engine(options: &str) -> Engine {
    Engine::new(js(options)).expect("engine builds")
}

fn templates(e: &Engine, code: &str) {
    e.add_templates(js(code)).expect("templates added");
}

fn render(e: &Engine, name: &str, ctx: &str) -> String {
    e.render(name, js(ctx)).expect("renders")
}

fn failure(e: &Engine, name: &str, ctx: &str) -> JsValue {
    e.render(name, js(ctx)).expect_err("fails")
}

fn text(v: &JsValue, key: &str) -> String {
    Reflect::get(v, &JsValue::from_str(key))
        .ok()
        .and_then(|v| v.as_string())
        .unwrap_or_default()
}

#[wasm_bindgen_test]
fn numbers_are_int_or_float() {
    let e = engine("{}");
    templates(
        &e,
        "{ t: '{{ a is same as(1) ? \"int\" : \"float\" }} {{ b is same as(1.5) ? \"float\" : \"int\" }} {{ c }} {{ d }}' }",
    );
    assert_eq!(
        render(&e, "t", "{ a: 1, b: 1.5, c: 2 ** 53, d: 3.0 }"),
        "int float 9007199254740992 3"
    );
}

#[wasm_bindgen_test]
fn bigint_is_an_int_and_range_checked() {
    let e = engine("{}");
    templates(&e, "{ t: '{{ n + 1 }}' }");
    assert_eq!(
        render(&e, "t", "{ n: 9007199254740993n }"),
        "9007199254740994"
    );
    let err = failure(&e, "t", "{ n: 2n ** 70n }");
    assert_eq!(text(&err, "kind"), "api");
    assert!(text(&err, "message").contains("64-bit"));
}

#[wasm_bindgen_test]
fn objects_keep_insertion_order_and_maps_work() {
    let e = engine("{}");
    templates(
        &e,
        "{ t: '{% for k, v in m %}{{ k }}={{ v }};{% endfor %}' }",
    );
    assert_eq!(render(&e, "t", "{ m: { b: 1, a: 2 } }"), "b=1;a=2;");
    assert_eq!(
        render(&e, "t", "{ m: new Map([['z', 1], [3, 'x'], ['a', 2]]) }"),
        "z=1;3=x;a=2;"
    );
}

#[wasm_bindgen_test]
fn cycles_and_symbols_are_rejected() {
    let e = engine("{}");
    templates(&e, "{ t: '{{ a|length }}' }");
    let err = failure(
        &e,
        "t",
        "(() => { const a = {}; a.a = a; return { a }; })()",
    );
    assert!(text(&err, "message").contains("nested"));
    let err = failure(&e, "t", "{ a: Symbol('x') }");
    assert!(text(&err, "message").contains("Symbol"));
}

#[wasm_bindgen_test]
fn class_instances_are_lazy_proxies() {
    let e = engine("{}");
    templates(
        &e,
        "{ t: '{{ u.name }} {{ u.greet(\"x\") }} {{ u.upper }} {{ u }} {{ u.items|length }}' }",
    );
    let ctx = "(() => { class User { constructor() { this.name = 'Bob'; this.items = [1, 2]; } \
               greet(x) { return 'hi ' + x; } get upper() { return this.name.toUpperCase(); } \
               toString() { return 'user:' + this.name; } } return { u: new User() }; })()";
    assert_eq!(render(&e, "t", ctx), "Bob hi x BOB user:Bob 2");
}

#[wasm_bindgen_test]
fn callbacks_receive_declared_params_and_undefined_for_missing() {
    let e = engine("{}");
    e.add_filter(
        "money",
        js("(v, cur = 'EUR', places) => v + ' ' + cur + ' ' + typeof places"),
        js("{ params: ['cur', 'places'] }"),
    )
    .expect("filter");
    templates(
        &e,
        "{ t: '{{ 5|money }} | {{ 5|money(\"USD\", 2) }} | {{ 5|money(places=1) }}' }",
    );
    assert_eq!(
        render(&e, "t", "{}"),
        "5 EUR undefined | 5 USD number | 5 EUR number"
    );
}

#[wasm_bindgen_test]
fn thrown_errors_become_runtime_errors_with_a_cause() {
    let e = engine("{}");
    e.add_function(
        "boom",
        js("() => { throw new Error('nope'); }"),
        JsValue::UNDEFINED,
    )
    .expect("function");
    templates(&e, "{ t: 'line1\\n{{ boom() }}' }");
    let err = failure(&e, "t", "{}");
    assert_eq!(text(&err, "kind"), "runtime");
    assert!(text(&err, "message").contains("nope"));
    assert_eq!(
        Reflect::get(&err, &"line".into())
            .ok()
            .and_then(|v| v.as_f64()),
        Some(2.0)
    );
    let cause = Reflect::get(&err, &"cause".into()).expect("cause");
    assert_eq!(text(&cause, "message"), "nope");
}

#[wasm_bindgen_test]
fn throwing_autoescape_callback_keeps_html_escaping_enabled() {
    let e = engine("{ autoescape: () => { throw new Error('autoescape failed'); } }");
    templates(&e, "{ t: '{{ value }}' }");
    assert_eq!(render(&e, "t", "{ value: '<script>' }"), "&lt;script&gt;");
}

#[wasm_bindgen_test]
fn loader_bridge_reports_missing_templates() {
    let e = engine("{ loader: { getSource: (n) => n === 'a' ? 'A{% include \"b\" %}' : null } }");
    let err = failure(&e, "a", "{}");
    assert_eq!(text(&err, "kind"), "loader");
    assert_eq!(text(&err, "missingTemplate"), "b");
    assert_eq!(text(&err, "templateName"), "a");
}

#[wasm_bindgen_test]
fn modifying_during_a_render_is_refused_not_a_panic() {
    let e = std::rc::Rc::new(engine("{}"));
    let inner = e.clone();
    let cb = wasm_bindgen::closure::Closure::<dyn Fn() -> JsValue>::new(move || {
        match inner.add_global("x", JsValue::from_f64(1.0)) {
            Ok(()) => JsValue::from_str("modified"),
            Err(err) => JsValue::from_str(&text(&err, "message")),
        }
    });
    let f: Function = cb.as_ref().unchecked_ref::<Function>().clone();
    e.add_function("poke", f.into(), JsValue::UNDEFINED)
        .expect("function");
    templates(&e, "{ t: '{{ poke() }}' }");
    assert!(render(&e, "t", "{}").contains("while a template is rendering"));
}

#[wasm_bindgen_test]
fn limits_stop_hostile_templates() {
    let e = engine("{ limits: { maxSteps: 1000, maxOutputBytes: 100 } }");
    templates(
        &e,
        "{ spin: '{% for i in 1..100000 %}{% endfor %}', out: '{% for i in 1..50 %}0123456789{% endfor %}', \
           deep: '{{ ' + '('.repeat(5000) + '1' + ')'.repeat(5000) + ' }}' }",
    );
    assert!(text(&failure(&e, "spin", "{}"), "message").contains("execution limit"));
    assert!(text(&failure(&e, "out", "{}"), "message").contains("output exceeded"));
    assert_eq!(text(&failure(&e, "deep", "{}"), "kind"), "syntax");
}

#[wasm_bindgen_test]
fn static_dependencies_and_blocks() {
    let e = engine("{}");
    templates(
        &e,
        "{ t: '{% extends \"base\" %}{% block a %}{% include \"p\" %}{% endblock %}', base: '{% block a %}{% endblock %}', p: 'P' }",
    );
    let deps = e.static_dependencies("t").expect("deps");
    assert_eq!(deps.length(), 2);
    let names = e.block_names("base").expect("blocks");
    assert_eq!(names.get(0).as_string().as_deref(), Some("a"));
    assert!(e.has_block("base", "a").expect("has"));
    assert_eq!(
        e.render_block("t", "a", JsValue::UNDEFINED).expect("block"),
        "P"
    );
}

#[wasm_bindgen_test]
fn clock_and_random_hooks_are_used() {
    let e = engine("{ now: () => 86400000 * 365, random: () => 0, timezone: 'UTC' }");
    templates(
        &e,
        "{ t: '{{ \"now\"|date(\"Y-m-d\") }} {{ random(10) }}' }",
    );
    assert_eq!(render(&e, "t", "{}"), "1971-01-01 0");
}
