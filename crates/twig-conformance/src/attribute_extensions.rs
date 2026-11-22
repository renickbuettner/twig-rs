//! The attribute-based extensions of `IntegrationTest.php`:
//! `TwigTestExtensionWithAttributes` and `AttributeExtension(TwigTestLazyExtensionWithAttributes)`.
//!
//! The PHP versions read `#[AsTwigFunction]`, `#[AsTwigFilter]` and `#[AsTwigTest]`
//! attributes by reflection; here the resulting callables are declared directly.

use twig_rs::env::{Extension, Filter, Function, Test};
use twig_rs::runtime::{Natives, Params};
use twig_rs::{Error, Value};

/// An extension with one function, one filter and one test, all taking a
/// single string argument and none requesting any implicit argument.
#[derive(Debug, Clone)]
pub struct AttributeFixtureExtension {
    name: &'static str,
    function: &'static str,
    filter: &'static str,
    test: &'static str,
    wrapper: &'static str,
}

impl AttributeFixtureExtension {
    /// `TwigTestExtensionWithAttributes`.
    pub fn with_attributes() -> Self {
        Self {
            name: "Twig\\Tests\\TwigTestExtensionWithAttributes",
            function: "attribute_function",
            filter: "attribute_filter",
            test: "attribute_test",
            wrapper: "*",
        }
    }

    /// `new AttributeExtension(TwigTestLazyExtensionWithAttributes::class)`.
    pub fn lazy() -> Self {
        Self {
            name: "Twig\\Extension\\AttributeExtension",
            function: "lazy_attribute_function",
            filter: "lazy_attribute_filter",
            test: "lazy_attribute_test",
            wrapper: "+",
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

    fn register_natives(&self, natives: &mut Natives) {
        self.natives(natives);
    }
}

/// The wrapped string, or the PHP `TypeError` text for a non-string argument.
fn string_arg(v: &Value) -> Result<String, Error> {
    match v {
        Value::Str(s) => Ok(s.to_string()),
        other => Err(Error::runtime(format!(
            "An exception has been thrown during the rendering of a template (\"Argument #1 ($value) must be of type string, {} given\").",
            other.type_name()
        ))),
    }
}

impl AttributeFixtureExtension {
    fn wrap(wrapper: &'static str, v: &Value) -> Result<Value, Error> {
        let value = string_arg(v)?;
        Ok(Value::from(format!("{wrapper}{value}{wrapper}")))
    }
}

impl AttributeFixtureExtension {
    /// The runtime of the three callables (`attributeFunction`, `attributeFilter`, `attributeTest`).
    pub fn natives(&self, natives: &mut Natives) {
        let w = self.wrapper;
        natives.function(self.function, Params::new().req("value"), move |_, a| {
            Self::wrap(w, &a[0])
        });
        natives.filter(self.filter, Params::new().req("value"), move |_, a| {
            Self::wrap(w, &a[0])
        });
        natives.test(self.test, Params::new().req("value"), move |_, a| {
            Ok(Value::Bool(string_arg(&a[0])? == w))
        });
    }
}

#[cfg(test)]
mod tests {
    use crate::env::fixture_environment;
    use twig_rs::Array;
    use twig_rs::loader::ArrayLoader;

    fn render(template: &str) -> Result<String, twig_rs::Error> {
        let mut env = fixture_environment();
        let loader = ArrayLoader::new();
        loader.set_template("index", template);
        env.set_loader(loader);
        env.render("index", &Array::new())
    }

    #[test]
    fn the_attribute_callables_wrap_their_argument() {
        let out = render(
            "{{ attribute_function('a') }}{{ 'b'|attribute_filter }}{{ '*' is attribute_test ? 'y' : 'n' }}\
             {{ lazy_attribute_function('a') }}{{ 'b'|lazy_attribute_filter }}{{ '*' is lazy_attribute_test ? 'y' : 'n' }}",
        )
        .unwrap();
        assert_eq!(out, "*a**b*y+a++b+n");
    }

    #[test]
    fn non_string_arguments_are_a_type_error() {
        let e = render("{{ attribute_function(1) }}").unwrap_err();
        assert!(
            e.raw_message()
                .contains("must be of type string, int given"),
            "{e}"
        );
    }
}
