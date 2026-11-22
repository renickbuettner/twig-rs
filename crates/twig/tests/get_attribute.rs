//! Port of the `TemplateTest::getGetAttributeTests()` matrix (lax, strict, `is defined`) with
//! host objects modelled on the PHP fixture classes, plus the call-exception cases.

use std::any::Any;
use std::sync::Arc;
use twig_rs::env::{Autoescape, EnvironmentOptions};
use twig_rs::loader::ArrayLoader;
use twig_rs::{Array, Environment, Error, Key, Object, Value};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    ArrayAccess,
    MagicProperty,
    Property,
    PropertyArrayAccess,
    Method,
    MagicMethod,
    MagicMethodException,
    MethodAndProp,
}

#[derive(Debug)]
struct Host(Kind);

fn data() -> Vec<(&'static str, Value)> {
    vec![
        ("defined", Value::str("defined")),
        ("zero", Value::Int(0)),
        ("null", Value::Null),
        ("1", Value::Int(1)),
        ("bar", Value::Bool(true)),
        ("foo", Value::Bool(true)),
        ("baz", Value::str("baz")),
        ("baf", Value::str("baf")),
        ("09", Value::str("09")),
        ("+4", Value::str("+4")),
    ]
}

fn lookup(name: &str) -> Option<Value> {
    data().into_iter().find(|(k, _)| *k == name).map(|(_, v)| v)
}

fn offset_name(key: &Value) -> String {
    match key {
        Value::Float(f) => (*f as i64).to_string(),
        Value::Int(i) => i.to_string(),
        Value::Str(s) => s.to_string(),
        _ => String::new(),
    }
}

impl Object for Host {
    fn type_name(&self) -> &str {
        match self.0 {
            Kind::ArrayAccess => "TemplateArrayAccessObject",
            Kind::MagicProperty => "TemplateMagicPropertyObject",
            Kind::Property => "TemplatePropertyObject",
            Kind::PropertyArrayAccess => "TemplatePropertyObjectAndArrayAccess",
            Kind::Method => "TemplateMethodObject",
            Kind::MagicMethod => "TemplateMagicMethodObject",
            Kind::MagicMethodException => "TemplateMagicMethodExceptionObject",
            Kind::MethodAndProp => "TemplateMethodAndPropObject",
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn property(&self, name: &str) -> Option<Value> {
        match self.0 {
            Kind::MagicProperty => match name {
                "defined" => Some(Value::str("defined")),
                "1" | "zero" | "null" | "bar" | "foo" | "baz" | "baf" | "09" | "+4" => lookup(name),
                _ => None,
            },
            Kind::Property | Kind::PropertyArrayAccess => match name {
                "defined" | "zero" | "null" | "bar" | "foo" | "baz" | "baf" => lookup(name),
                _ => None,
            },
            Kind::MethodAndProp => (name == "b").then(|| Value::str("b_prop")),
            _ => None,
        }
    }
    fn offset(&self, key: &Value) -> Option<Option<Value>> {
        match self.0 {
            Kind::ArrayAccess => Some(lookup(&offset_name(key))),
            Kind::PropertyArrayAccess => {
                let n = offset_name(key);
                Some(match n.as_str() {
                    "defined" | "zero" | "null" | "bar" | "foo" | "baz" | "baf" => lookup(&n),
                    _ => None,
                })
            }
            _ => None,
        }
    }
    fn has_method(&self, name: &str) -> bool {
        let n = name.to_ascii_lowercase();
        match self.0 {
            Kind::Method => matches!(
                n.as_str(),
                "getdefined"
                    | "get1"
                    | "get09"
                    | "getzero"
                    | "getnull"
                    | "isbar"
                    | "hasfoo"
                    | "hasbaz"
                    | "isbaz"
                    | "getbaz"
                    | "baz"
                    | "hasbaf"
                    | "isbaf"
                    | "getstatic"
            ),
            Kind::MagicMethod | Kind::MagicMethodException => true,
            Kind::MethodAndProp => matches!(n.as_str(), "geta" | "getb"),
            _ => false,
        }
    }
    fn is_magic_call(&self, _name: &str) -> bool {
        matches!(self.0, Kind::MagicMethod | Kind::MagicMethodException)
    }
    fn call_method(&self, name: &str, _args: &[Value]) -> Option<Result<Value, Error>> {
        let n = name.to_ascii_lowercase();
        let v = match self.0 {
            Kind::Method => match n.as_str() {
                "getdefined" => Value::str("defined"),
                "get1" => Value::Int(1),
                "get09" => Value::str("09"),
                "getzero" => Value::Int(0),
                "getnull" => Value::Null,
                "isbar" | "hasfoo" => Value::Bool(true),
                "hasbaz" => Value::str("should never be returned (has)"),
                "isbaz" => Value::str("should never be returned (is)"),
                "getbaz" => Value::str("Baz"),
                "baz" => Value::str("baz"),
                "hasbaf" => Value::str("should never be returned (has)"),
                "isbaf" => Value::str("baf"),
                "getstatic" => Value::str("static"),
                _ => return None,
            },
            Kind::MagicMethod => Value::str(format!("__call_{name}")),
            Kind::MagicMethodException => {
                return Some(Err(Error::bad_method_call(format!(
                    "Unknown method \"{name}\"."
                ))));
            }
            Kind::MethodAndProp => Value::str(if n == "geta" { "a" } else { "b" }),
            _ => return None,
        };
        Some(Ok(v))
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Call {
    Any,
    Method,
    Array,
}

struct Row {
    defined: bool,
    value: Value,
    object: Value,
    item: Value,
    call: Call,
}

fn host(kind: Kind) -> Value {
    Value::Object(Arc::new(Host(kind)))
}

fn plain_array() -> Value {
    let mut a = Array::new();
    for (k, v) in data() {
        a.insert(Key::from_str_normalized(k), v);
    }
    Value::array(a)
}

fn rows() -> Vec<Row> {
    let basic: Vec<(bool, Value, Value)> = vec![
        (true, Value::str("defined"), Value::str("defined")),
        (false, Value::Null, Value::str("undefined")),
        (false, Value::Null, Value::str("protected")),
        (true, Value::Int(0), Value::str("zero")),
        (true, Value::Int(1), Value::Int(1)),
        (true, Value::Int(1), Value::Float(1.0)),
        (true, Value::Null, Value::str("null")),
        (true, Value::Bool(true), Value::str("bar")),
        (true, Value::Bool(true), Value::str("foo")),
        (true, Value::str("baz"), Value::str("baz")),
        (true, Value::str("baf"), Value::str("baf")),
        (true, Value::str("09"), Value::str("09")),
        (true, Value::str("+4"), Value::str("+4")),
    ];
    let objects: Vec<(Value, Call, bool, bool)> = vec![
        (plain_array(), Call::Array, false, false),
        (host(Kind::ArrayAccess), Call::Array, false, false),
        (host(Kind::MagicProperty), Call::Any, false, false),
        (host(Kind::Method), Call::Method, false, true),
        (host(Kind::Method), Call::Any, false, true),
        (host(Kind::Property), Call::Any, true, false),
        (host(Kind::PropertyArrayAccess), Call::Any, true, false),
    ];
    let mut rows = Vec::new();
    for (object, call, numeric_skipped, is_method_object) in &objects {
        for (defined, value, item) in &basic {
            let numeric = matches!(item, Value::Int(_) | Value::Float(_))
                || matches!(item, Value::Str(s) if s.as_ref() == "09" || s.as_ref() == "+4");
            if *numeric_skipped && numeric {
                continue;
            }
            if *is_method_object && matches!(item, Value::Str(s) if s.as_ref() == "+4") {
                continue;
            }
            rows.push(Row {
                defined: *defined,
                value: value.clone(),
                object: object.clone(),
                item: item.clone(),
                call: *call,
            });
        }
    }
    let m = host(Kind::Method);
    let magic = host(Kind::MagicMethod);
    let extra = vec![
        (true, Value::str("defined"), m.clone(), "defined"),
        (true, Value::str("defined"), m.clone(), "DEFINED"),
        (true, Value::str("defined"), m.clone(), "getDefined"),
        (true, Value::str("defined"), m.clone(), "GETDEFINED"),
        (true, Value::str("static"), m.clone(), "static"),
        (true, Value::str("static"), m, "getStatic"),
        (
            true,
            Value::str("__call_undefined"),
            magic.clone(),
            "undefined",
        ),
        (true, Value::str("__call_UNDEFINED"), magic, "UNDEFINED"),
    ];
    for (defined, value, object, item) in extra {
        for call in [Call::Method, Call::Any] {
            rows.push(Row {
                defined,
                value: value.clone(),
                object: object.clone(),
                item: Value::str(item),
                call,
            });
        }
    }
    let mp = host(Kind::MethodAndProp);
    for (defined, value, item, call) in [
        (true, "a", "a", Call::Any),
        (true, "a", "a", Call::Method),
        (false, "", "a", Call::Array),
        (true, "b_prop", "b", Call::Any),
        (true, "b", "B", Call::Any),
        (true, "b", "b", Call::Method),
        (true, "b", "B", Call::Method),
        (false, "", "b", Call::Array),
        (false, "", "c", Call::Any),
        (false, "", "c", Call::Method),
        (false, "", "c", Call::Array),
    ] {
        rows.push(Row {
            defined,
            value: if value.is_empty() {
                Value::Null
            } else {
                Value::str(value)
            },
            object: mp.clone(),
            item: Value::str(item),
            call,
        });
    }
    rows
}

fn environment(strict: bool, template: &str) -> Environment {
    let mut env = Environment::with_options(EnvironmentOptions {
        strict_variables: strict,
        autoescape: Autoescape::Off,
        ..EnvironmentOptions::default()
    });
    let loader = ArrayLoader::new();
    loader.set_template("index.twig", template);
    env.set_loader(loader);
    env
}

fn expression(call: Call) -> &'static str {
    match call {
        Call::Any => "o.(item)",
        Call::Method => "o.(item)()",
        Call::Array => "o[item]",
    }
}

fn render(strict: bool, template: &str, row: &Row) -> Result<String, Error> {
    let mut ctx = Array::new();
    ctx.insert(Key::from_str_normalized("o"), row.object.clone());
    ctx.insert(Key::from_str_normalized("item"), row.item.clone());
    environment(strict, template).render("index.twig", &ctx)
}

fn shown(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::Bool(true) => "1".into(),
        Value::Bool(false) => String::new(),
        Value::Int(i) => i.to_string(),
        Value::Str(s) => s.to_string(),
        other => panic!("unexpected {other:?}"),
    }
}

fn describe(row: &Row) -> String {
    format!("{:?} {:?} {:?}", row.object, row.item, row.call)
}

#[test]
fn get_attribute_lax() {
    for row in rows() {
        let tpl = format!("{{{{ {} }}}}", expression(row.call));
        let got = render(false, &tpl, &row).unwrap_or_else(|e| panic!("{}: {e}", describe(&row)));
        assert_eq!(got, shown(&row.value), "{}", describe(&row));
    }
}

#[test]
fn get_attribute_strict() {
    for row in rows() {
        let tpl = format!("{{{{ {} }}}}", expression(row.call));
        let got = render(true, &tpl, &row);
        if row.defined {
            assert_eq!(got.unwrap(), shown(&row.value), "{}", describe(&row));
        } else {
            let e = got.expect_err(&describe(&row));
            assert_eq!(e.kind(), twig_rs::ErrorKind::Runtime, "{}", describe(&row));
        }
    }
}

#[test]
fn get_attribute_defined() {
    for strict in [false, true] {
        for row in rows() {
            let tpl = format!(
                "{{{{ ({}) is defined ? 'y' : 'n' }}}}",
                expression(row.call)
            );
            let got =
                render(strict, &tpl, &row).unwrap_or_else(|e| panic!("{}: {e}", describe(&row)));
            assert_eq!(
                got,
                if row.defined { "y" } else { "n" },
                "{}",
                describe(&row)
            );
        }
    }
}

#[test]
fn a_throwing_magic_call_yields_null() {
    let row = Row {
        defined: false,
        value: Value::Null,
        object: host(Kind::MagicMethodException),
        item: Value::str("foo"),
        call: Call::Any,
    };
    assert_eq!(render(false, "{{ o.(item) }}", &row).unwrap(), "");
}

#[test]
fn impossible_accesses_name_the_variable() {
    let run = |object: Value, item: &str| {
        let row = Row {
            defined: false,
            value: Value::Null,
            object,
            item: Value::str(item),
            call: Call::Any,
        };
        render(true, "{{ o.(item) }}", &row)
            .unwrap_err()
            .to_string()
    };
    assert_eq!(
        run(Value::Int(42), "a"),
        "Impossible to access an attribute (\"a\") on a int variable (\"42\") in \"index.twig\" at line 1."
    );
    assert_eq!(
        run(Value::str("string"), "a"),
        "Impossible to access an attribute (\"a\") on a string variable (\"string\") in \"index.twig\" at line 1."
    );
    assert_eq!(
        run(Value::array(Array::new()), "a"),
        "Key \"a\" does not exist as the sequence/mapping is empty in \"index.twig\" at line 1."
    );
}
