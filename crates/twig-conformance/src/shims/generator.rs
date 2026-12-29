//! A PHP `Generator` fixture value: keys may repeat.

use std::any::Any;
use twig_rs::{Object, Value};

#[derive(Debug)]
pub struct Generator(pub Vec<(Value, Value)>);

impl Object for Generator {
    fn type_name(&self) -> &str {
        "Generator"
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn parent_types(&self) -> Vec<String> {
        vec!["Iterator".into(), "Traversable".into()]
    }
    fn iterate(&self) -> Option<Vec<(Value, Value)>> {
        Some(self.0.clone())
    }
}
