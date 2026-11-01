//! Assignment expressions and destructuring (`SetBinary` and friends).

use std::any::Any;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};
use twig_rs::env::EnvironmentOptions;
use twig_rs::loader::ArrayLoader;
use twig_rs::{Array, Environment, Object, Value};

fn render(src: &str, ctx: &Array) -> Result<String, String> {
    let mut env = Environment::with_options(EnvironmentOptions {
        strict_variables: true,
        ..EnvironmentOptions::default()
    });
    let l = ArrayLoader::new();
    l.set_template("t", src);
    env.set_loader(l);
    env.load("t")
        .and_then(|t| t.render(ctx))
        .map_err(|e| e.to_string())
}

#[derive(Debug, Default)]
struct Gen {
    pulled: AtomicI64,
}

impl Object for Gen {
    fn type_name(&self) -> &str {
        "Gen"
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn property(&self, name: &str) -> Option<Value> {
        (name == "pulled").then(|| Value::Int(self.pulled.load(Ordering::SeqCst)))
    }
    fn iterate(&self) -> Option<Vec<(Value, Value)>> {
        self.iterate_lazy().map(Iterator::collect)
    }
    fn iterate_lazy(&self) -> Option<Box<dyn Iterator<Item = (Value, Value)> + '_>> {
        Some(Box::new((0..5).map(|i| {
            self.pulled.fetch_add(1, Ordering::SeqCst);
            (Value::Int(i), Value::Int(i * 10))
        })))
    }
}

#[derive(Debug)]
struct Plain;

impl Object for Plain {
    fn type_name(&self) -> &str {
        "Plain"
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn property(&self, name: &str) -> Option<Value> {
        (name == "a").then(|| Value::Int(1))
    }
}

fn ctx(items: &[(&str, Value)]) -> Array {
    let mut a = Array::new();
    for (k, v) in items {
        a.insert_str(k, v.clone());
    }
    a
}

#[test]
fn simple_and_chained_assignment() {
    let out = render(
        "{% do a = b = 3 %}{{ a }}{{ b }}{{ c = 4 }}{{ c }}",
        &Array::new(),
    );
    assert_eq!(out, Ok("3344".to_owned()));
}

#[test]
fn sequence_from_array_pads_and_skips() {
    let out = render(
        "{% do [a, , c] = [1, 2] %}{{ a }}|{{ c is same as(null) ? 'n' : c }}",
        &Array::new(),
    );
    assert_eq!(out, Ok("1|n".to_owned()));
    let out = render(
        "{% do [a, b] = [b, a] %}{{ a }}{{ b }}",
        &ctx(&[("a", Value::Int(1)), ("b", Value::Int(2))]),
    );
    assert_eq!(out, Ok("21".to_owned()));
}

#[test]
fn sequence_from_traversable_is_lazy() {
    let g = Arc::new(Gen::default());
    let c = ctx(&[("g", Value::Object(g.clone()))]);
    let out = render("{% do [x, y] = g %}{{ x }},{{ y }},{{ g.pulled }}", &c);
    assert_eq!(out, Ok("0,10,2".to_owned()));
    assert_eq!(g.pulled.load(Ordering::SeqCst), 2);
}

#[test]
fn sequence_from_short_traversable_pads_with_null() {
    let g = Arc::new(Gen::default());
    let c = ctx(&[("g", Value::Object(g))]);
    let out = render(
        "{% do [a, b, c, d, e, f] = g %}{{ e }}{{ f is same as(null) ? 'n' : f }}",
        &c,
    );
    assert_eq!(out, Ok("40n".to_owned()));
}

#[test]
fn sequence_rejects_scalars_and_plain_objects() {
    let e = render("{% do [a] = 1 %}", &Array::new())
        .err()
        .unwrap_or_default();
    assert!(e.contains("array_pad()") && e.contains("int given"), "{e}");
    let c = ctx(&[("p", Value::Object(Arc::new(Plain)))]);
    let e = render("{% do [a] = p %}", &c).err().unwrap_or_default();
    assert!(e.contains("Plain given"), "{e}");
}

#[test]
fn object_destructuring_reads_properties_and_keys() {
    let c = ctx(&[
        ("p", Value::Object(Arc::new(Plain))),
        ("m", Value::array(ctx(&[("k", Value::str("v"))]))),
    ]);
    assert_eq!(render("{% do {a} = p %}{{ a }}", &c), Ok("1".to_owned()));
    assert_eq!(render("{% do {k: z} = m %}{{ z }}", &c), Ok("v".to_owned()));
    let e = render("{% do {missing} = m %}", &c)
        .err()
        .unwrap_or_default();
    assert!(e.contains("missing"), "{e}");
}
