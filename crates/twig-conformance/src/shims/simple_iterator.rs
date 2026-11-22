//! `Twig\Tests\SimpleIteratorForTesting`: seven items, `__toString()` of a different length.

use std::any::Any;
use twig_rs::{Error, Object, Value};

#[derive(Debug)]
pub struct SimpleIterator;

impl Object for SimpleIterator {
    fn type_name(&self) -> &str {
        "Twig\\Tests\\SimpleIteratorForTesting"
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn is_stringable(&self) -> bool {
        true
    }
    fn parent_types(&self) -> Vec<String> {
        vec!["Iterator".into(), "Traversable".into(), "Stringable".into()]
    }
    fn iterate(&self) -> Option<Vec<(Value, Value)>> {
        Some((0..7).map(|i| (Value::Int(i), Value::Int(i))).collect())
    }
    fn to_php_string(&self) -> Option<Result<String, Error>> {
        Some(Ok("X".repeat(17)))
    }
}
