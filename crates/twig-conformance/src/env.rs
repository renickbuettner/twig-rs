//! The environment `IntegrationTest.php` builds for every fixture.

use crate::attribute_extensions::AttributeFixtureExtension;
use crate::test_extension::TwigTestExtension;
use twig_rs::Environment;
use twig_rs::env::{Autoescape, EnvironmentOptions, Test};
use twig_rs::ext::{DebugExtension, SandboxExtension, SecurityPolicy, StringLoaderExtension};

/// The options `IntegrationTestCase` applies before a fixture's `--CONFIG--`.
pub fn default_options() -> EnvironmentOptions {
    EnvironmentOptions {
        strict_variables: true,
        autoescape: Autoescape::Off,
        ..EnvironmentOptions::default()
    }
}

/// An environment with the fixture extensions and the default options.
pub fn fixture_environment() -> Environment {
    fixture_environment_with(default_options())
}

/// Like [`fixture_environment`] with the options of a fixture's `--CONFIG--` section.
pub fn fixture_environment_with(options: EnvironmentOptions) -> Environment {
    let mut env = Environment::with_options(options);
    // `SecurityPolicy([], [], [], [], ['dump'])`
    let policy = SecurityPolicy::new().with_functions(&["dump"]);
    // The extension names are distinct, so registration cannot fail.
    let _ = env.add_extension(DebugExtension);
    let _ = env.add_extension(SandboxExtension::new(policy, false));
    let _ = env.add_extension(StringLoaderExtension);
    let _ = env.add_extension(TwigTestExtension);
    let _ = env.add_extension(AttributeFixtureExtension::with_attributes());
    let _ = env.add_extension(AttributeFixtureExtension::lazy());
    // `IntegrationTest::getUndefinedTestCallbacks()`: ensures the callbacks do
    // not conflict with the `divisible by` and `same as` tests. The callbacks
    // that throw a `SyntaxError` for `throwing_undefined_*` cannot be expressed
    // with the current `Option`-returning callback type.
    env.register_undefined_test_callback(|name| {
        matches!(name, "divisible" | "same").then(|| Test::new(name))
    });
    env
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_all_fixture_extensions() {
        let env = fixture_environment();
        for name in [
            "Twig\\Extension\\DebugExtension",
            "Twig\\Extension\\SandboxExtension",
            "Twig\\Extension\\StringLoaderExtension",
            "Twig\\Tests\\TwigTestExtension",
            "Twig\\Tests\\TwigTestExtensionWithAttributes",
            "Twig\\Extension\\AttributeExtension",
        ] {
            assert!(env.has_extension(name), "{name}");
        }
        assert_eq!(env.options().autoescape, Autoescape::Off);
        assert!(env.options().strict_variables);
    }

    #[test]
    fn config_options_are_applied() {
        let options = EnvironmentOptions {
            debug: true,
            ..default_options()
        };
        assert!(fixture_environment_with(options).options().debug);
    }

    #[test]
    fn wildcard_callables_resolve_with_arguments() {
        let env = fixture_environment();
        let filter = env.filter("my_foo_x_bar").expect("wildcard filter");
        assert_eq!(filter.name(), "my_foo_x_bar");
        assert_eq!(filter.dynamic_name(), "*_foo_*_bar");
        assert_eq!(filter.arguments(), ["my", "x"]);
        let function = env.function("a_path").expect("wildcard function");
        assert_eq!(function.arguments(), ["a"]);
        let test = env.test("test_x").expect("wildcard test");
        assert_eq!(test.dynamic_name(), "test_*");
    }

    #[test]
    fn exact_names_win_and_unknown_names_are_absent() {
        let env = fixture_environment();
        assert!(env.filter("nl2br").is_some());
        assert!(env.filter("nope").is_none());
        assert!(env.function("dump").is_some());
        assert!(env.function("template_from_string").is_some());
        for name in [
            "attribute_function",
            "lazy_attribute_function",
            "deprecated_function",
        ] {
            assert!(env.function(name).is_some(), "{name}");
        }
        assert!(
            env.filter("attribute_filter").is_some()
                && env.filter("lazy_attribute_filter").is_some()
        );
        assert!(env.test("attribute_test").is_some() && env.test("lazy_attribute_test").is_some());
        assert!(env.test("multi word").is_some());
    }

    #[test]
    fn undefined_test_callback_does_not_shadow_core_tests() {
        let env = fixture_environment();
        assert_eq!(
            env.test("divisible by").expect("core").dynamic_name(),
            "divisible by"
        );
        assert!(env.test("divisible").is_some());
        assert!(env.test("same").is_some());
        assert!(env.test("other").is_none());
    }

    #[test]
    fn fixture_tag_is_registered() {
        let env = fixture_environment();
        assert!(env.token_parser("§").is_some());
        assert!(env.token_parser("sandbox").is_some());
        assert!(env.token_parser("autoescape").is_some());
    }
}
