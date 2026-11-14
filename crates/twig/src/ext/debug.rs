//! `Twig\Extension\DebugExtension`: the `dump()` function.

use crate::env::{Extension, Function};

#[derive(Debug, Default, Clone)]
pub struct DebugExtension;

impl Extension for DebugExtension {
    fn name(&self) -> &str {
        "Twig\\Extension\\DebugExtension"
    }

    fn functions(&self) -> Vec<Function> {
        Vec::new()
    }
}
