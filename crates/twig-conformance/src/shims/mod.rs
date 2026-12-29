//! Hand-written equivalents of the PHP helper classes and `--DATA--` code the literal parser
//! cannot evaluate, selected by fixture name.

mod cases;
mod countable_stub;
mod generator;
mod iterator_aggregate_stub;
mod magic_call_attributes;
mod magic_call_stub;
mod set_stubs;
mod simple_iterator;
mod simple_xml_element;
mod to_string_stub;
mod twig_test_foo;

pub use cases::{context_for, skip_reason, template_context};

#[cfg(test)]
mod tests {
    use super::*;
    use twig_rs::{Object, Value};

    #[test]
    fn every_shimmed_fixture_builds_a_context() {
        for name in [
            "expressions/const.test",
            "expressions/dynamic_attribute.test",
            "functions/attribute.legacy.test",
            "expressions/magic_call.test",
            "expressions/method_call.test",
            "filters/default.test",
            "tests/defined.test",
            "filters/join.test",
            "filters/column.test",
            "filters/date_float_timestamp.test",
            "filters/merge.test",
            "filters/reverse.test",
            "tags/for/loop_without_context_read.test",
            "tests/empty_generator.test",
            "tests/null_coalesce.test",
            "tests/in_with_objects.test",
            "tests/in_with_iterator.test",
            "filters/find.test",
            "tests/empty.test",
            "filters/length.test",
            "filters/slice.test",
            "expressions/set.test",
        ] {
            assert!(context_for(name, 0).is_some(), "{name}");
        }
        assert!(context_for("nope.test", 0).is_none());
        assert!(skip_reason("tests/in.test").is_some() && skip_reason("x").is_none());
        let load = |_: &str| Some(Value::Null);
        assert!(template_context("tags/include/template_instance.test", &load).is_some());
        assert!(template_context("functions/block_with_template.test", &load).is_some());
        assert!(template_context("x", &load).is_none());
    }

    #[test]
    fn twig_test_foo_behaves_like_the_php_class() {
        let foo = twig_test_foo::TwigTestFoo::new();
        assert!(foo.has_method("GETFOO") && !foo.has_method("nope"));
        let call = |n: &str, a: &[Value]| foo.call_method(n, a).and_then(Result::ok);
        assert_eq!(
            call("bar", &[Value::str("a"), Value::Int(2)]),
            Some(Value::str("bar_a-2"))
        );
        assert_eq!(call("bar", &[]), Some(Value::str("bar")));
        assert_eq!(call("getEmpty", &[]), Some(Value::str("")));
        assert_eq!(call("getNull", &[]), Some(Value::Null));
        assert_eq!(call("is", &[]), Some(Value::str("is")));
        assert_eq!(call("in", &[]), Some(Value::str("in")));
        assert_eq!(call("not", &[]), Some(Value::str("not")));
        assert_eq!(
            call("strToLower", &[Value::str("AB")]),
            Some(Value::str("ab"))
        );
        assert_eq!(call("current", &[]), Some(Value::Int(1)));
        assert!(matches!(call("getSelf", &[]), Some(Value::Object(_))));
        assert!(call("zzz", &[]).is_none());
        assert_eq!(foo.method_params("bar").map(|p| p.len()), Some(2));
        assert!(foo.method_params("getfoo").is_none());
        assert_eq!(foo.iterate().map(|v| v.len()), Some(2));
        foo.set_position(Value::Int(3));
        assert_eq!(foo.property("position"), Some(Value::Int(3)));
        assert_eq!(foo.property("BAR_NAME"), Some(Value::str("bar")));
        assert!(foo.property("array").is_some() && foo.property("x").is_none());
        assert_eq!(foo.type_name(), "Twig\\Tests\\TwigTestFoo");
        assert_eq!(foo.parent_types().len(), 2);
    }

    #[test]
    fn stubs_report_their_php_behaviour() {
        let ts = to_string_stub::ToStringStub("x".into());
        assert!(ts.is_stringable() && ts.to_php_string().is_some());
        assert_eq!(ts.type_name(), "Twig\\Tests\\ToStringStub");
        assert_eq!(ts.parent_types(), ["Stringable"]);
        let c = countable_stub::CountableStub(3);
        assert_eq!(c.count(), Some(3));
        assert!(matches!(c.to_php_string(), Some(Err(_))) && c.is_stringable());
        assert_eq!(c.type_name(), "Twig\\Tests\\CountableStub");
        assert_eq!(c.parent_types().len(), 2);
        let ia = iterator_aggregate_stub::IteratorAggregateStub(twig_rs::Array::new());
        assert_eq!(ia.iterate().map(|v| v.len()), Some(0));
        assert_eq!(ia.type_name(), "Twig\\Tests\\IteratorAggregateStub");
        assert_eq!(ia.parent_types().len(), 2);
        let m = magic_call_stub::MagicCallStub;
        assert!(m.has_call_magic() && matches!(m.call_method("x", &[]), Some(Err(_))));
        assert_eq!(m.type_name(), "Twig\\Tests\\MagicCallStub");
        let a = magic_call_attributes::MagicCallAttributes;
        assert!(a.has_method("getBar") && a.has_call_magic());
        assert_eq!(a.type_name(), "TestClassForMagicCallAttributes");
        assert_eq!(
            a.call_method("foo", &[]).and_then(Result::ok),
            Some(Value::str("foo_from_call"))
        );
        assert_eq!(
            a.call_method("zzz", &[]).and_then(Result::ok),
            Some(Value::Bool(false))
        );
        let it = simple_iterator::SimpleIterator;
        assert_eq!(it.iterate().map(|v| v.len()), Some(7));
        assert!(it.is_stringable() && it.to_php_string().is_some());
        assert_eq!(it.type_name(), "Twig\\Tests\\SimpleIteratorForTesting");
        assert_eq!(it.parent_types().len(), 3);
        let x = simple_xml_element::SimpleXmlElement(vec![("a", "1")]);
        assert_eq!(x.count(), Some(1));
        assert_eq!(x.iterate().map(|v| v.len()), Some(1));
        assert_eq!(x.type_name(), "SimpleXMLElement");
        assert_eq!(x.parent_types().len(), 3);
    }
}
