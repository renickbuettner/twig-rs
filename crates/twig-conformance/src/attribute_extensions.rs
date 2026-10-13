//! The attribute-based extensions of `IntegrationTest.php`:
//! `TwigTestExtensionWithAttributes` and `AttributeExtension(TwigTestLazyExtensionWithAttributes)`.
//!
//! The PHP versions read `#[AsTwigFunction]`, `#[AsTwigFilter]` and `#[AsTwigTest]`
//! attributes by reflection; here the resulting callables are declared directly.

use twig_rs::env::{Extension, Filter, Function, Test};

/// An extension with one function, one filter and one test, all taking a
/// single string argument and none requesting any implicit argument.
#[derive(Debug, Clone)]
pub struct AttributeFixtureExtension {
    name: &'static str,
    function: &'static str,
    filter: &'static str,
    test: &'static str,
}

impl AttributeFixtureExtension {
    /// `TwigTestExtensionWithAttributes`.
    pub fn with_attributes() -> Self {
        Self {
            name: "Twig\\Tests\\TwigTestExtensionWithAttributes",
            function: "attribute_function",
            filter: "attribute_filter",
            test: "attribute_test",
        }
    }

    /// `new AttributeExtension(TwigTestLazyExtensionWithAttributes::class)`.
    pub fn lazy() -> Self {
        Self {
            name: "Twig\\Extension\\AttributeExtension",
            function: "lazy_attribute_function",
            filter: "lazy_attribute_filter",
            test: "lazy_attribute_test",
        }
    }
}

impl Extension for AttributeFixtureExtension {
    fn name(&self) -> &str {
        self.name
    }

    fn functions(&self) -> Vec<Function> {
        vec![Function::new(self.function)]
    }

    fn filters(&self) -> Vec<Filter> {
        vec![Filter::new(self.filter)]
    }

    fn tests(&self) -> Vec<Test> {
        vec![Test::new(self.test)]
    }
}
