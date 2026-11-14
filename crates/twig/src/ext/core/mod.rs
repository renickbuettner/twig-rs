//! `Twig\Extension\CoreExtension`: tags, operators, filters, functions and tests.
//!
//! Only metadata lives here (names and options); runtime implementations are
//! attached in a later milestone.

mod filters_meta;
mod function_parsers;
mod functions_meta;
mod operators;
mod tests_meta;

pub use operators::expression_parsers;

use crate::ast::NodeVisitor;
use crate::ast::visitors::CorrectnessNodeVisitor;
use crate::env::{Extension, Filter, Function, Test};
use crate::parser::operators::ExpressionParser;
use crate::parser::tags::{TokenParser, core_token_parsers};
use std::sync::Arc;

/// The extension that is always registered first.
#[derive(Debug, Default, Clone)]
pub struct CoreExtension;

impl Extension for CoreExtension {
    fn name(&self) -> &str {
        "Twig\\Extension\\CoreExtension"
    }

    fn token_parsers(&self) -> Vec<Arc<dyn TokenParser>> {
        core_token_parsers()
    }

    fn node_visitors(&self) -> Vec<Box<dyn NodeVisitor>> {
        vec![Box::new(CorrectnessNodeVisitor::new())]
    }

    fn filters(&self) -> Vec<Filter> {
        filters_meta::filters()
    }

    fn functions(&self) -> Vec<Function> {
        functions_meta::functions()
    }

    fn tests(&self) -> Vec<Test> {
        tests_meta::tests()
    }

    fn expression_parsers(&self) -> Vec<ExpressionParser> {
        operators::expression_parsers()
    }
}
