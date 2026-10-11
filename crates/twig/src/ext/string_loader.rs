//! `Twig\Extension\StringLoaderExtension`: `template_from_string()`.

use crate::env::{Extension, Function};

#[derive(Debug, Default, Clone)]
pub struct StringLoaderExtension;

impl Extension for StringLoaderExtension {
    fn name(&self) -> &str {
        "Twig\\Extension\\StringLoaderExtension"
    }

    fn functions(&self) -> Vec<Function> {
        Vec::new()
    }
}
