//! `Twig\Tests\IteratorAggregateStub`.

use std::any::Any;
use twig_rs::{Array, Object};

#[derive(Debug)]
pub struct IteratorAggregateStub(pub Array);

impl Object for IteratorAggregateStub {
    fn type_name(&self) -> &str {
        "Twig\\Tests\\IteratorAggregateStub"
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn parent_types(&self) -> Vec<String> {
        vec!["IteratorAggregate".into(), "Traversable".into()]
    }
    fn iterate(&self) -> Option<Vec<(twig_rs::Value, twig_rs::Value)>> {
        Some(
            self.0
                .iter()
                .map(|(k, v)| (k.to_value(), v.clone()))
                .collect(),
        )
    }
}
