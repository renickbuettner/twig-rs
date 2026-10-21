//! `Twig\Tests\CountableStub`: `__toString()` must never be called.

use std::any::Any;
use twig_rs::{Error, Object};

#[derive(Debug)]
pub struct CountableStub(pub usize);

impl Object for CountableStub {
    fn type_name(&self) -> &str {
        "Twig\\Tests\\CountableStub"
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn is_stringable(&self) -> bool {
        true
    }
    fn parent_types(&self) -> Vec<String> {
        vec!["Countable".into(), "Stringable".into()]
    }
    fn count(&self) -> Option<usize> {
        Some(self.0)
    }
    fn to_php_string(&self) -> Option<Result<String, Error>> {
        Some(Err(Error::runtime(
            "__toString shall not be called on \\Countables.",
        )))
    }
}
