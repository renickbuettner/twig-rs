//! `Twig\Tests\MagicCallStub`: `__call()` throws, so it proves it is never used implicitly.

use std::any::Any;
use twig_rs::{Error, Object, Value};

#[derive(Debug)]
pub struct MagicCallStub;

impl Object for MagicCallStub {
    fn type_name(&self) -> &str {
        "Twig\\Tests\\MagicCallStub"
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn has_call_magic(&self) -> bool {
        true
    }
    fn call_method(&self, _: &str, _: &[Value]) -> Option<Result<Value, Error>> {
        Some(Err(Error::runtime("__call shall not be called.")))
    }
}
