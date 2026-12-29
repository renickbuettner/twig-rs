//! The per-fixture DATA contexts.

use super::countable_stub::CountableStub;
use super::generator::Generator;
use super::iterator_aggregate_stub::IteratorAggregateStub;
use super::magic_call_attributes::MagicCallAttributes;
use super::magic_call_stub::MagicCallStub;
use super::set_stubs::{CountingGenerator, GetNameObject, StdObject};
use super::simple_iterator::SimpleIterator;
use super::simple_xml_element::SimpleXmlElement;
use super::to_string_stub::ToStringStub;
use super::twig_test_foo::TwigTestFoo;
use crate::phpdata::PhpObject;
use std::sync::Arc;
use twig_rs::{Array, Markup, Value};

fn obj(o: impl twig_rs::Object + 'static) -> Value {
    Value::Object(Arc::new(o))
}

fn map<const N: usize>(items: [(&str, Value); N]) -> Array {
    let mut a = Array::new();
    for (k, v) in items {
        a.insert_str(k, v);
    }
    a
}

fn strings<const N: usize>(items: [&str; N]) -> Value {
    Value::array(Array::from_list(items.map(Value::str)))
}

fn strings_array<const N: usize>(items: [&str; N]) -> Array {
    Array::from_list(items.map(Value::str))
}

fn foo() -> Value {
    TwigTestFoo::new().value()
}

fn array_iterator(items: Array) -> Value {
    obj(PhpObject::collection("ArrayIterator", items))
}

fn generator<const N: usize>(items: [(Value, Value); N]) -> Value {
    obj(Generator(items.into()))
}

fn ints<const N: usize>(items: [i64; N]) -> Array {
    Array::from_list(items.map(Value::Int))
}

fn array_object(items: Array) -> Value {
    obj(PhpObject::collection("ArrayObject", items))
}

fn abcd() -> Array {
    map([
        ("a", Value::Int(1)),
        ("b", Value::Int(2)),
        ("c", Value::Int(5)),
        ("d", Value::Int(8)),
    ])
}

fn defined_vars(with_empty: bool) -> Array {
    let mut nested = map([
        ("definedVar", Value::str("defined")),
        ("zeroVar", Value::Int(0)),
        ("nullVar", Value::Null),
        (
            "definedArray",
            Value::array(Array::from_list([Value::Int(0)])),
        ),
    ]);
    let mut top = map([
        ("definedVar", Value::str("defined")),
        ("zeroVar", Value::Int(0)),
        ("nullVar", Value::Null),
    ]);
    if with_empty {
        nested.insert_str("emptyVar", Value::str(""));
        top.insert_str("emptyVar", Value::str(""));
    }
    top.insert_str("nested", Value::array(nested));
    top.insert_str("object", foo());
    top
}

fn cyclic_pair() -> (Arc<TwigTestFoo>, Arc<TwigTestFoo>) {
    let (a, b) = (TwigTestFoo::new(), TwigTestFoo::new());
    a.set_position(b.value());
    b.set_position(a.value());
    (a, b)
}

/// Fixtures that stay skipped, with the reason (PHP-only behaviour the engine cannot mirror).
pub fn skip_reason(fixture: &str) -> Option<&'static str> {
    match fixture {
        "filters/filter.test" => Some(
            "PHP-only: filter() is a lazy CallbackFilterIterator, so a SimpleXMLElement keeps its duplicate keys",
        ),
        "tests/in.test" => Some("PHP-only: SplFileInfo and an opendir() resource"),
        "expressions/array.test" => Some("PHP-only: SplObjectStorage keyed by object identity"),
        _ => None,
    }
}

/// Fixtures whose DATA calls `$twig->load()`: their context needs the loaded templates.
pub fn template_context(fixture: &str, load: &dyn Fn(&str) -> Option<Value>) -> Option<Array> {
    Some(match fixture {
        "functions/block_with_template.test" | "tests/defined_for_blocks_with_template.test" => {
            map([
                ("included_loaded", load("included.twig")?),
                ("included_loaded_internal", load("included.twig")?),
            ])
        }
        "functions/include/template_instance.test"
        | "tags/include/template_instance.test"
        | "tags/inheritance/parent_as_template_wrapper.test"
        | "tags/inheritance/template_instance.test" => map([("foo", load("foo.twig")?)]),
        _ => return None,
    })
}

/// The context of `fixture`'s case `index`, or `None` when no shim exists.
pub fn context_for(fixture: &str, index: usize) -> Option<Array> {
    let _ = index;
    Some(match fixture {
        "expressions/const.test" => map([("foo", foo())]),
        "expressions/dynamic_attribute.test" | "functions/attribute.legacy.test" => map([
            ("obj", foo()),
            ("method", Value::str("foo")),
            ("array", Value::array(map([("foo", Value::str("bar"))]))),
            ("item", Value::str("foo")),
            ("nonmethod", Value::str("xxx")),
            ("arguments", strings(["a", "b"])),
        ]),
        "expressions/set.test" => map([
            (
                "user",
                obj(StdObject(vec![
                    ("name", "Fabien"),
                    ("email", "fabien@example.com"),
                ])),
            ),
            (
                "user_map",
                Value::array(map([
                    ("first_name", Value::str("Fabien")),
                    ("last_name", Value::str("Potencier")),
                ])),
            ),
            ("user_obj", obj(GetNameObject)),
            ("null_obj", Value::Null),
            ("pair_traversable", obj(CountingGenerator::default())),
            ("short_traversable", array_iterator(strings_array(["one"]))),
        ]),
        "expressions/magic_call.test" => map([("foo", obj(MagicCallAttributes))]),
        "expressions/method_call.test" => map([
            ("foo", Value::str("bar")),
            (
                "items",
                Value::array(map([("foo", foo()), ("bar", Value::str("foo"))])),
            ),
        ]),
        "filters/default.test" => {
            let mut a = defined_vars(true);
            a.insert_str("zeroVar", Value::Int(0));
            a
        }
        "tests/defined.test" => defined_vars(false),
        "filters/join.test" => map([
            ("foo", foo()),
            ("bar", array_object(ints([3, 4]))),
            (
                "repeated_keys",
                generator([
                    (Value::str("same"), Value::str("one")),
                    (Value::str("same"), Value::str("two")),
                ]),
            ),
        ]),
        "filters/column.test" => {
            let pair = |first: (&str, &str), second: (&str, &str)| {
                Value::array(map([
                    (first.0, Value::str(first.1)),
                    (second.0, Value::str(second.1)),
                ]))
            };
            let items = Array::from_list([
                pair(("bar", "foo"), ("foo", "bar")),
                pair(("foo", "foo"), ("bar", "bar")),
            ]);
            let page = |title| Value::array(map([("foo", Value::str(title))]));
            map([
                ("array", Value::array(items.clone())),
                ("traversable", array_iterator(items)),
                (
                    "pages",
                    generator([
                        (Value::Int(0), page("first")),
                        (Value::Int(0), page("second")),
                    ]),
                ),
            ])
        }
        "filters/date_float_timestamp.test" => map([
            ("float", Value::Float(1_700_000_000.5)),
            ("negative", Value::Float(-1.25)),
            ("whole", Value::Float(1_700_000_000.0)),
        ]),
        "filters/merge.test" => map([
            ("items", Value::array(map([("foo", Value::str("bar"))]))),
            ("numerics", Value::array(ints([1, 2, 3]))),
            (
                "traversable",
                Value::array(map([
                    ("a", array_object(ints([1, 2, 3]))),
                    ("b", array_object(map([("a", Value::str("b"))]))),
                ])),
            ),
            (
                "pages",
                generator([
                    (Value::Int(0), Value::Int(2)),
                    (Value::str("x"), Value::Int(3)),
                    (Value::Int(0), Value::Int(4)),
                ]),
            ),
        ]),
        "filters/reverse.test" => map([
            ("arr", array_object(ints([1, 2, 3, 4]))),
            (
                "pages",
                generator([
                    (Value::Int(0), Value::Int(1)),
                    (Value::str("x"), Value::Int(2)),
                    (Value::Int(0), Value::Int(3)),
                ]),
            ),
        ]),
        // `count()` of the PHP class throws; this stub is not countable, so only the output is
        // checked (docs/parity.md).
        "tags/for/loop_without_context_read.test" => map([(
            "items",
            obj(IteratorAggregateStub(Array::from_list([Value::str(
                "apple",
            )]))),
        )]),
        "tests/empty_generator.test" => map([
            (
                "items",
                generator([
                    (Value::Int(0), Value::str("one")),
                    (Value::Int(1), Value::str("two")),
                ]),
            ),
            ("no_items", generator([])),
        ]),
        "tests/null_coalesce.test" => map([
            ("bar", Value::str("OK")),
            ("foo", Value::array(map([("bar", Value::str("OK"))]))),
            ("key", Value::array(map([("bar", Value::str("bar"))]))),
            ("obj", foo()),
            ("tag", Value::str("<br>")),
        ]),
        "tests/in_with_objects.test" => {
            let (first, second) = cyclic_pair();
            map([
                ("object", first.value()),
                (
                    "object_list",
                    Value::array(Array::from_list([second.value(), first.value()])),
                ),
            ])
        }
        "tests/in_with_iterator.test" => {
            let (first, second) = cyclic_pair();
            map([
                ("foo", first.value()),
                (
                    "iter",
                    array_iterator(Array::from_list([second.value(), first.value()])),
                ),
            ])
        }
        "filters/filter.test" | "filters/find.test" => map([
            ("it", array_iterator(abcd())),
            ("ita", obj(IteratorAggregateStub(abcd()))),
            (
                "xml",
                obj(SimpleXmlElement(vec![
                    ("elem", "foo"),
                    ("elem", "bar"),
                    ("elem", "baz"),
                ])),
            ),
        ]),
        "filters/slice.test" => map([
            ("start", Value::Int(1)),
            ("length", Value::Int(2)),
            (
                "arr",
                obj(PhpObject::collection(
                    "ArrayObject",
                    Array::from_list([Value::Int(1), Value::Int(2), Value::Int(3), Value::Int(4)]),
                )),
            ),
            (
                "xml",
                obj(SimpleXmlElement(vec![("item", "1"), ("item", "2")])),
            ),
        ]),
        "tests/empty.test" => map([
            ("string_empty", Value::str("")),
            ("string_zero", Value::str("0")),
            ("value_null", Value::Null),
            ("value_false", Value::Bool(false)),
            ("value_int_zero", Value::Int(0)),
            ("array_empty", Value::array(Array::new())),
            (
                "array_not_empty",
                Value::array(Array::from_list([Value::Int(1), Value::Int(2)])),
            ),
            ("magically_callable", obj(MagicCallStub)),
            ("countable_empty", obj(CountableStub(0))),
            ("countable_not_empty", obj(CountableStub(2))),
            ("tostring_empty", obj(ToStringStub(String::new()))),
            ("tostring_not_empty", obj(ToStringStub("0".into()))),
            (
                "markup_empty",
                Value::Markup(Arc::new(Markup::new(String::new()))),
            ),
            (
                "markup_not_empty",
                Value::Markup(Arc::new(Markup::new("test".to_owned()))),
            ),
            (
                "iterator",
                array_iterator(Array::from_list([Value::str("bar"), Value::str("foo")])),
            ),
            ("empty_iterator", array_iterator(Array::new())),
            (
                "callback_iterator",
                array_iterator(Array::from_list([Value::str("bar"), Value::str("foo")])),
            ),
            ("empty_callback_iterator", array_iterator(Array::new())),
        ]),
        "filters/length.test" => map([
            (
                "array",
                Value::array(Array::from_list([Value::Int(1), Value::Int(4)])),
            ),
            ("string", Value::str("foo")),
            ("number", Value::Int(1000)),
            ("to_string_able", obj(ToStringStub("foobar".into()))),
            ("countable", obj(CountableStub(42))),
            (
                "iterator_aggregate",
                obj(IteratorAggregateStub(Array::from_list([
                    Value::str("a"),
                    Value::str("b"),
                    Value::str("c"),
                ]))),
            ),
            ("null", Value::Null),
            ("magic", obj(MagicCallStub)),
            ("non_countable", obj(PhpObject::plain("StdClass"))),
            (
                "simple_xml_element",
                obj(SimpleXmlElement(vec![("elem", ""), ("elem", "")])),
            ),
            ("iterator", obj(SimpleIterator)),
        ]),
        _ => return None,
    })
}
