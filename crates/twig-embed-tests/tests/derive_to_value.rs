//! `#[derive(ToValue)]` on structs of every supported shape.

use std::collections::BTreeMap;
use twig_rs::loader::ArrayLoader;
use twig_rs::{Array, Environment, ToValue, Value, context};

#[derive(ToValue)]
struct Item {
    name: String,
    price: f64,
    tags: Vec<&'static str>,
}

/// Doc comments and other attributes on the struct and the fields are skipped.
#[derive(ToValue, Debug, Clone)]
#[allow(dead_code)]
pub(crate) struct Page {
    /// the title
    #[doc = "x"]
    pub title: String,
    pub(crate) items: Vec<Item2>,
    #[twig(rename = "meta-data")]
    meta: BTreeMap<String, u32>,
    #[twig(skip)]
    secret: String,
    r#type: &'static str,
    maybe: Option<i64>,
}

#[derive(ToValue, Debug, Clone)]
struct Item2 {
    n: u8,
}

#[derive(ToValue)]
struct Base {
    site: &'static str,
    lang: &'static str,
}

#[derive(ToValue)]
struct Full {
    #[twig(flatten)]
    base: Base,
    title: &'static str,
    #[twig(flatten)]
    not_an_array: u8,
    #[twig(flatten)]
    optional: Option<Base>,
}

#[derive(ToValue)]
#[allow(dead_code)]
struct Generic<'a, T: Clone, const N: usize = 2>
where
    T: Default,
{
    text: &'a str,
    value: T,
    pair: [u8; N],
    #[twig(skip)]
    func: Option<Box<dyn Fn() -> Vec<u8>>>,
}

#[derive(ToValue)]
#[twig(crate = "twig_rs")]
struct Renamed {
    a: u8,
}

#[derive(ToValue)]
struct Empty {}

fn render(code: &str, ctx: impl AsRef<Array>) -> String {
    let mut env = Environment::new();
    env.set_loader(ArrayLoader::with_templates([("t", code)]));
    env.render("t", ctx).expect("render")
}

#[test]
fn struct_becomes_an_array_with_ordered_keys() {
    let item = Item {
        name: "Pen".into(),
        price: 2.5,
        tags: vec!["a", "b"],
    };
    let a = item.to_array();
    let keys: Vec<String> = a.keys().map(ToString::to_string).collect();
    assert_eq!(keys, ["name", "price", "tags"]);
    assert_eq!(a.get_str("price"), Some(&Value::Float(2.5)));
    assert_eq!(item.to_value().as_array(), Some(&a));
}

#[test]
fn nested_structs_render_in_a_template() {
    let page = Page {
        title: "Hi".into(),
        items: vec![Item2 { n: 1 }, Item2 { n: 2 }],
        meta: BTreeMap::from([("k".to_owned(), 7)]),
        secret: "nope".into(),
        r#type: "post",
        maybe: None,
    };
    let out = render(
        "{{ title }}|{% for i in items %}{{ i.n }}{% endfor %}|{{ attribute(_context, 'meta-data').k }}|{{ type }}|{{ maybe is null ? 'null' : 'set' }}|{{ secret is defined ? 'leak' : 'hidden' }}",
        page.to_array(),
    );
    assert_eq!(out, "Hi|12|7|post|null|hidden");
    // `..parent` takes the derived array
    let ctx = context! { "title" => "Own", ..page.to_array() };
    assert_eq!(render("{{ title }}", ctx), "Own");
    // and the struct itself is a value
    assert_eq!(context! { page }.len(), 1);
}

#[test]
fn flatten_merges_array_fields_and_ignores_the_rest() {
    let f = Full {
        base: Base {
            site: "s",
            lang: "en",
        },
        title: "t",
        not_an_array: 3,
        optional: None,
    };
    let a = f.to_array();
    let keys: Vec<String> = a.keys().map(ToString::to_string).collect();
    assert_eq!(keys, ["site", "lang", "title"]);
}

#[test]
fn generics_lifetimes_const_params_and_where_clauses() {
    let g = Generic::<u8> {
        text: "x",
        value: 9u8,
        pair: [1, 2],
        func: None,
    };
    let a = g.to_array();
    assert_eq!(a.len(), 3);
    assert_eq!(a.get_str("value"), Some(&Value::Int(9)));
    assert!(a.get_str("func").is_none());
}

#[test]
fn crate_option_and_empty_struct() {
    assert_eq!(Renamed { a: 1 }.to_array().len(), 1);
    assert!(Empty {}.to_array().is_empty());
}
