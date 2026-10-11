//! `Twig\Extension\SandboxExtension`: the `sandbox` tag.

use crate::env::{Extension, Function};
use crate::parser::tags::{SandboxTokenParser, TokenParser};
use std::sync::Arc;

#[derive(Debug, Default, Clone)]
pub struct SandboxExtension;

impl Extension for SandboxExtension {
    fn name(&self) -> &str {
        "Twig\\Extension\\SandboxExtension"
    }

    fn token_parsers(&self) -> Vec<Arc<dyn TokenParser>> {
        vec![Arc::new(SandboxTokenParser)]
    }

    fn functions(&self) -> Vec<Function> {
        Vec::new()
    }
}
