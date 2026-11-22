//! `Twig\Tests\ToStringStub`.

use std::any::Any;
use twig_rs::{Error, Object};

#[derive(Debug)]
pub struct ToStringStub(pub String);

impl Object for ToStringStub {
    fn type_name(&self) -> &str {
        "Twig\\Tests\\ToStringStub"
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn is_stringable(&self) -> bool {
        true
    }
    fn parent_types(&self) -> Vec<String> {
        vec!["Stringable".into()]
    }
    fn to_php_string(&self) -> Option<Result<String, Error>> {
        Some(Ok(self.0.clone()))
    }
}
