//! `TestClassForMagicCallAttributes` from `expressions/magic_call.test`.

use std::any::Any;
use twig_rs::{Error, Object, Value};

#[derive(Debug)]
pub struct MagicCallAttributes;

impl Object for MagicCallAttributes {
    fn type_name(&self) -> &str {
        "TestClassForMagicCallAttributes"
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn has_method(&self, name: &str) -> bool {
        name.eq_ignore_ascii_case("getbar")
    }
    fn has_call_magic(&self) -> bool {
        true
    }
    fn call_method(&self, name: &str, _: &[Value]) -> Option<Result<Value, Error>> {
        Some(Ok(match name {
            n if n.eq_ignore_ascii_case("getbar") => Value::str("bar_from_getbar"),
            "foo" => Value::str("foo_from_call"),
            _ => Value::Bool(false),
        }))
    }
}
