use super::*;
use crate::value::{Array, Value};

fn invoke(value: &UnicodeString, method: &str, args: &[Value]) -> Value {
    value
        .call_method(method, args)
        .and_then(Result::ok)
        .unwrap_or_else(|| panic!("{method}"))
}

fn text(value: Value) -> String {
    match value {
        Value::Object(object) => object
            .as_any()
            .downcast_ref::<UnicodeString>()
            .map(|s| s.0.clone())
            .unwrap_or_default(),
        Value::Str(value) => value.to_string(),
        _ => String::new(),
    }
}

fn check(value: &UnicodeString, method: &str, args: &[Value], expected: &str) {
    assert_eq!(text(invoke(value, method, args)), expected);
}

#[test]
fn chainable_case_and_character_methods() {
    let value = UnicodeString("  XMLParser café-name 42!  ".into());
    check(&value, "trim", &[], "XMLParser café-name 42!");
    check(&value, "camel", &[], "xmlParserCaféName42");
    check(&value, "snake", &[], "xml_parser_café_name_42");
    check(
        &value,
        "title",
        &[Value::Bool(true)],
        "  XMLParser Café-Name 42!  ",
    );
    check(
        &UnicodeString("hello WORLD".into()),
        "title",
        &[],
        "Hello WORLD",
    );
    check(&UnicodeString("éß".into()), "upper", &[], "ÉSS");
    check(&UnicodeString("ÉSS".into()), "lower", &[], "éss");
    assert!(value.has_method("uPpEr") && !value.has_method("missing"));
    let trimmed = invoke(&value, "trim", &[]);
    let Value::Object(object) = trimmed else {
        panic!("trim should return an object")
    };
    let trimmed = object
        .as_any()
        .downcast_ref::<UnicodeString>()
        .unwrap_or_else(|| panic!("wrong type"));
    assert_eq!(
        invoke(trimmed, "toString", &[]),
        Value::from("XMLParser café-name 42!")
    );
    check(
        trimmed,
        "truncate",
        &[Value::from(12), Value::from("..."), Value::Bool(false)],
        "XMLParser...",
    );
}

#[test]
fn trim_slice_replace_predicates_and_length() {
    let value = UnicodeString("  héllo  ".into());
    check(&value, "trimStart", &[], "héllo  ");
    check(&value, "trimEnd", &[Value::from(" ")], "  héllo");
    check(&value, "slice", &[Value::from(-4)], "lo  ");
    check(
        &UnicodeString("aé日z".into()),
        "slice",
        &[Value::from(1), Value::from(2)],
        "é日",
    );
    check(
        &value,
        "replace",
        &[Value::from("ll"), Value::from("y")],
        "  héyo  ",
    );
    assert_eq!(
        invoke(&value, "startsWith", &[Value::from("  hé")]),
        Value::Bool(true)
    );
    assert_eq!(
        invoke(&value, "endsWith", &[Value::from("  ")]),
        Value::Bool(true)
    );
    assert_eq!(
        invoke(&value, "containsAny", &[Value::from("hé")]),
        Value::Bool(true)
    );
    let needles = Value::array(Array::from_list([Value::from("none"), Value::from("llo")]));
    assert_eq!(invoke(&value, "containsAny", &[needles]), Value::Bool(true));
    assert_eq!(invoke(&value, "length", &[]), Value::Int(9));
}

#[test]
fn truncation_wrapping_and_named_arguments() {
    let value = UnicodeString("one two three".into());
    check(
        &value,
        "truncate",
        &[Value::from(5), Value::from("…"), Value::Bool(false)],
        "one…",
    );
    check(&value, "wordwrap", &[Value::from(5)], "one\ntwo\nthree");
    check(
        &UnicodeString("abcdefgh".into()),
        "wordwrap",
        &[Value::from(3), Value::from("|"), Value::Bool(true)],
        "abc|def|gh",
    );
    assert_eq!(
        value.method_params("TrUnCaTe"),
        Some(vec!["length".into(), "ellipsis".into(), "cut".into()])
    );
    assert_eq!(value.method_params("endsWith"), Some(vec!["suffix".into()]));
    assert_eq!(value.method_params("missing"), None);
}
