//! A `SimpleXMLElement` reduced to what the fixtures use: an element with named text children.

use std::any::Any;
use twig_rs::{Object, Value};

#[derive(Debug)]
pub struct SimpleXmlElement(pub Vec<(&'static str, &'static str)>);

impl Object for SimpleXmlElement {
    fn type_name(&self) -> &str {
        "SimpleXMLElement"
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn parent_types(&self) -> Vec<String> {
        vec![
            "Traversable".into(),
            "Countable".into(),
            "Stringable".into(),
        ]
    }
    fn iterate(&self) -> Option<Vec<(Value, Value)>> {
        Some(
            self.0
                .iter()
                .map(|(k, v)| (Value::str(k), Value::str(v)))
                .collect(),
        )
    }
    fn count(&self) -> Option<usize> {
        Some(self.0.len())
    }
}
