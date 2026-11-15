//! Port of `TwigTestExtension` from `vendor/twig/tests/IntegrationTest.php`
//! (metadata only: names and options, no runtime implementation).

use std::sync::Arc;
use twig_rs::ast::{LINE_UNKNOWN, Node, expr, stmt};
use twig_rs::env::{DeprecatedCallableInfo, Extension, Filter, Function, Test};
use twig_rs::error::Error;
use twig_rs::parser::Parser;
use twig_rs::parser::tags::TokenParser;
use twig_rs::token::{Token, TokenType};

/// `TwigTestTokenParser_§`: `{% § %}` prints the constant `§`.
pub struct SectionTokenParser;

impl TokenParser for SectionTokenParser {
    fn tag(&self) -> &str {
        "§"
    }

    fn parse(&self, parser: &mut Parser<'_>, _token: Token) -> Result<Node, Error> {
        parser.expect(TokenType::BlockEnd)?;
        // PHP uses line -1 here.
        Ok(stmt::print(expr::constant("§", LINE_UNKNOWN), LINE_UNKNOWN))
    }
}

/// `Twig\Tests\TwigTestExtension`.
#[derive(Debug, Default, Clone)]
pub struct TwigTestExtension;

impl Extension for TwigTestExtension {
    fn name(&self) -> &str {
        "Twig\\Tests\\TwigTestExtension"
    }

    fn token_parsers(&self) -> Vec<Arc<dyn TokenParser>> {
        vec![Arc::new(SectionTokenParser)]
    }

    fn filters(&self) -> Vec<Filter> {
        vec![
            Filter::new("§"),
            Filter::new("escape_and_nl2br")
                .needs_environment()
                .is_safe(&["html"]),
            Filter::new("nl2br").pre_escape("html").is_safe(&["html"]),
            Filter::new("escape_something").is_safe(&["something"]),
            Filter::new("preserves_safety").preserves_safety(&["html"]),
            Filter::new("static_call_string"),
            Filter::new("static_call_array"),
            Filter::new("magic_call"),
            Filter::new("magic_call_closure"),
            Filter::new("magic_call_string"),
            Filter::new("magic_call_array"),
            Filter::new("*_path"),
            Filter::new("*_foo_*_bar"),
            Filter::new("not"),
            Filter::new("anon_foo"),
        ]
    }

    fn functions(&self) -> Vec<Function> {
        let mut info = DeprecatedCallableInfo::new("foo/bar", "1.1");
        info.alt_name = Some("not_deprecated_function".to_owned());
        vec![
            Function::new("§"),
            Function::new("safe_br").is_safe(&["html"]),
            Function::new("unsafe_br"),
            Function::new("static_call_string"),
            Function::new("static_call_array"),
            Function::new("*_path"),
            Function::new("*_foo_*_bar"),
            Function::new("anon_foo"),
            Function::new("deprecated_function").deprecated(info),
        ]
    }

    fn tests(&self) -> Vec<Test> {
        vec![Test::new("multi word"), Test::new("test_*")]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_the_fixture_callables() {
        let ext = TwigTestExtension;
        assert_eq!(ext.filters().len(), 15);
        assert_eq!(ext.functions().len(), 9);
        assert_eq!(ext.tests().len(), 2);
        let tags = ext.token_parsers();
        assert_eq!(tags.len(), 1);
        assert_eq!(tags[0].tag(), "§");
    }

    #[test]
    fn filter_options() {
        let filters = ext_filters();
        let get = |n: &str| filters.iter().find(|f| f.name() == n).cloned().expect(n);
        let escape_and_nl2br = get("escape_and_nl2br");
        assert!(escape_and_nl2br.requires_environment());
        assert_eq!(
            escape_and_nl2br.options().is_safe.as_deref(),
            Some(&["html".to_owned()][..])
        );
        assert_eq!(get("nl2br").pre_escape_strategy(), Some("html"));
        assert_eq!(get("preserves_safety").preserved_safety(), ["html"]);
        assert_eq!(
            get("escape_something").options().is_safe.as_deref(),
            Some(&["something".to_owned()][..])
        );
    }

    fn ext_filters() -> Vec<Filter> {
        TwigTestExtension.filters()
    }

    #[test]
    fn deprecated_function_carries_its_alternative() {
        let functions = TwigTestExtension.functions();
        let f = functions
            .iter()
            .find(|f| f.name() == "deprecated_function")
            .expect("present");
        let d = f
            .deprecation(Some("index.twig"), Some(3))
            .expect("deprecated");
        assert_eq!(
            d.to_string(),
            "Since foo/bar 1.1: Twig Function \"deprecated_function\" is deprecated; use \"not_deprecated_function\" instead in index.twig at line 3."
        );
        assert!(functions.iter().filter(|f| f.is_deprecated()).count() == 1);
    }
}
