//! Arrow functions as values.

use super::scope::{BlockTable, Macros, Scope};
use super::template::Template;
use crate::ast::Node;
use crate::value::{Array, Object};
use std::any::Any;
use std::sync::Arc;

/// `fn(x) => expr` with the context captured at creation (`function ($__x__) use ($context)`).
#[derive(Debug)]
pub struct Closure {
    pub(crate) names: Vec<String>,
    pub(crate) expr: Arc<Node>,
    pub(crate) captured: Array,
    pub(crate) tpl: Arc<Template>,
    pub(crate) blocks: Arc<BlockTable>,
    pub(crate) macros: Macros,
}

impl Closure {
    pub(crate) fn scope(&self) -> Scope {
        let mut s = Scope::new(self.captured.clone(), self.tpl.clone());
        s.blocks = self.blocks.clone();
        s.macros = self.macros.clone();
        s
    }
}

impl Object for Closure {
    fn type_name(&self) -> &str {
        "Closure"
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
