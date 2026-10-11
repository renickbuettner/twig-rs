//! `Twig\Extension\EscaperExtension`: the `autoescape` tag and the escaping filters.

use crate::env::{Autoescape, Extension, Filter};
use crate::parser::tags::{AutoEscapeTokenParser, TokenParser};
use std::sync::Arc;

pub struct EscaperExtension {
    default_strategy: Autoescape,
}

impl EscaperExtension {
    pub fn new(default_strategy: Autoescape) -> Self {
        Self { default_strategy }
    }

    pub fn default_strategy(&self) -> &Autoescape {
        &self.default_strategy
    }
}

impl Extension for EscaperExtension {
    fn name(&self) -> &str {
        "Twig\\Extension\\EscaperExtension"
    }

    fn token_parsers(&self) -> Vec<Arc<dyn TokenParser>> {
        vec![Arc::new(AutoEscapeTokenParser)]
    }

    fn filters(&self) -> Vec<Filter> {
        Vec::new()
    }
}
