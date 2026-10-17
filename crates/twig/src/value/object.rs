//! The host extension point: anything that is not a scalar, array or markup.

use super::Value;
use crate::error::Error;
use std::any::Any;
use std::fmt::Debug;

/// A host object. Every method has a "not supported" default; the engine only
/// calls them through [`Access`](super::Access), which is where the sandbox
/// policy is enforced.
pub trait Object: Any + Debug + Send + Sync {
    /// The class name shown in error messages (`Foo\Bar`).
    fn type_name(&self) -> &str;

    fn as_any(&self) -> &dyn Any;

    /// A readable property (`isset($object->name)`), `None` when absent.
    fn property(&self, _name: &str) -> Option<Value> {
        None
    }

    /// Whether a property exists, without reading it.
    fn has_property(&self, name: &str) -> bool {
        self.property(name).is_some()
    }

    /// `ArrayAccess`: `None` when the object does not implement it,
    /// `Some(None)` when the offset does not exist.
    fn offset(&self, _key: &Value) -> Option<Option<Value>> {
        None
    }

    /// Whether the object has a method of that name (case-insensitive).
    fn has_method(&self, _name: &str) -> bool {
        false
    }

    /// Calls a method; `None` when the method does not exist.
    fn call_method(&self, _name: &str, _args: &[Value]) -> Option<Result<Value, Error>> {
        None
    }

    /// `__toString`; `None` when the object cannot be converted.
    fn to_php_string(&self) -> Option<Result<String, Error>> {
        None
    }

    /// `iterable`/`Traversable`: the key/value pairs, `None` when not iterable.
    fn iterate(&self) -> Option<Vec<(Value, Value)>> {
        None
    }

    /// `Countable::count()`.
    fn count(&self) -> Option<usize> {
        None
    }
}
