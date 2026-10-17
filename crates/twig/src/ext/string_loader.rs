//! `Twig\Extension\StringLoaderExtension`: `template_from_string()`.

use crate::env::{Extension, Function};

#[derive(Debug, Default, Clone)]
pub struct StringLoaderExtension;

impl Extension for StringLoaderExtension {
    fn name(&self) -> &str {
        "Twig\\Extension\\StringLoaderExtension"
    }

    fn functions(&self) -> Vec<Function> {
        vec![Function::new("template_from_string").needs_environment()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_template_from_string() {
        let functions = StringLoaderExtension.functions();
        assert_eq!(functions.len(), 1);
        assert_eq!(functions[0].name(), "template_from_string");
        assert!(functions[0].requires_environment());
        assert!(!functions[0].requires_context());
    }
}

#[cfg(test)]
mod name_tests {
    use super::*;

    #[test]
    fn extension_name_is_the_php_class() {
        assert_eq!(
            StringLoaderExtension.name(),
            "Twig\\Extension\\StringLoaderExtension"
        );
    }
}
