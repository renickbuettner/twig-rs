//! `Twig\Tests\TwigTestFoo` from `tests/IntegrationTest.php`.

use std::any::Any;
use std::sync::{Arc, Mutex, Weak};
use twig_rs::{Array, Error, Object, Value};

/// An `Iterator` over `[1, 2]` (key `a`) with a public, writable `position`.
#[derive(Debug)]
pub struct TwigTestFoo {
    position: Mutex<Value>,
    me: Weak<TwigTestFoo>,
}

impl TwigTestFoo {
    pub fn new() -> Arc<Self> {
        Arc::new_cyclic(|me| TwigTestFoo {
            position: Mutex::new(Value::Int(0)),
            me: me.clone(),
        })
    }

    /// `$foo->position = $other`.
    pub fn set_position(&self, value: Value) {
        if let Ok(mut p) = self.position.lock() {
            *p = value;
        }
    }

    pub fn value(self: &Arc<Self>) -> Value {
        Value::Object(self.clone())
    }
}

const METHODS: [&str; 10] = [
    "bar",
    "getfoo",
    "getempty",
    "getnull",
    "getself",
    "is",
    "in",
    "not",
    "strtolower",
    "current",
];

impl Object for TwigTestFoo {
    fn type_name(&self) -> &str {
        "Twig\\Tests\\TwigTestFoo"
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn parent_types(&self) -> Vec<String> {
        vec!["Iterator".into(), "Traversable".into()]
    }

    fn property(&self, name: &str) -> Option<Value> {
        match name {
            "position" => self.position.lock().ok().map(|p| p.clone()),
            "BAR_NAME" => Some(Value::str("bar")),
            "array" => Some(Value::array(Array::from_list([
                Value::Int(1),
                Value::Int(2),
            ]))),
            _ => None,
        }
    }

    fn has_method(&self, name: &str) -> bool {
        METHODS.contains(&name.to_ascii_lowercase().as_str())
    }

    fn method_params(&self, name: &str) -> Option<Vec<String>> {
        match name.to_ascii_lowercase().as_str() {
            "bar" => Some(vec!["param1".into(), "param2".into()]),
            _ => None,
        }
    }

    fn call_method(&self, name: &str, args: &[Value]) -> Option<Result<Value, Error>> {
        let arg = |i: usize| args.get(i).filter(|v| twig_rs::value::php::truthy(v));
        let text = |v: &Value| match v {
            Value::Str(s) => s.to_string(),
            Value::Int(i) => i.to_string(),
            _ => String::new(),
        };
        Some(Ok(match name.to_ascii_lowercase().as_str() {
            "bar" => {
                let mut out = String::from("bar");
                if let Some(a) = arg(0) {
                    out.push('_');
                    out.push_str(&text(a));
                }
                if let Some(b) = arg(1) {
                    out.push('-');
                    out.push_str(&text(b));
                }
                Value::from(out)
            }
            "getfoo" => Value::str("foo"),
            "getempty" => Value::str(""),
            "getnull" => Value::Null,
            "getself" => self.me.upgrade().map_or(Value::Null, |m| Value::Object(m)),
            "is" => Value::str("is"),
            "in" => Value::str("in"),
            "not" => Value::str("not"),
            "strtolower" => Value::from(args.first().map(text).unwrap_or_default().to_lowercase()),
            "current" => Value::Int(1),
            _ => return None,
        }))
    }

    fn iterate(&self) -> Option<Vec<(Value, Value)>> {
        Some(vec![
            (Value::str("a"), Value::Int(1)),
            (Value::str("a"), Value::Int(2)),
        ])
    }
}
