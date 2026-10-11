//! Filters `a|f(...)` and function calls `f(...)`.

use super::InfixParser;
use super::PrecedenceChange;
use super::arguments::{parse_callable_arguments, parse_named_arguments};
use crate::ast::calls::{MacroName, filter_expression, function_expression, macro_reference};
use crate::ast::{Attr, Node, expr};
use crate::error::Error;
use crate::parser::Parser;
use crate::token::{Token, TokenType, Values};

/// The filter operator `|`.
pub struct FilterParser;

impl InfixParser for FilterParser {
    fn name(&self) -> &str {
        "|"
    }

    fn precedence(&self) -> i32 {
        512
    }

    fn precedence_change(&self) -> Option<PrecedenceChange> {
        Some(PrecedenceChange::new("twig/twig", "3.21", 300))
    }

    fn description(&self) -> &str {
        "Twig filter call"
    }

    fn parse(&self, parser: &mut Parser<'_>, left: Node, _token: Token) -> Result<Node, Error> {
        let token = parser.expect(TokenType::Name)?;
        let line = token.line();
        let arguments = if parser.test(TokenType::Operator, Values::One("(")) {
            parse_named_arguments(parser, true)?
        } else {
            expr::empty_node(0)
        };
        let filter = parser.get_filter(token.str_value(), line)?;
        filter_expression(filter.node_kind(), left, filter, arguments, line)
    }
}

/// The function call operator `(` after a name.
pub struct FunctionCallParser;

impl InfixParser for FunctionCallParser {
    fn name(&self) -> &str {
        "("
    }

    fn precedence(&self) -> i32 {
        512
    }

    fn description(&self) -> &str {
        "Twig function call"
    }

    fn parse(&self, parser: &mut Parser<'_>, left: Node, token: Token) -> Result<Node, Error> {
        let line = token.line();
        if !left.kind().is_name() {
            return Err(parser.error("Function name must be an identifier.", line));
        }
        let name = left.name_attr().unwrap_or_default().to_owned();
        // A bare call to a macro imported via "from" is syntactically a function call;
        // it is resolved through the "function" imported symbol registered by the
        // `from` tag, which maps the local alias to the macro name and its template.
        if let Some((macro_name, reference)) = parser.imported_symbol("function", &name) {
            let arguments = parse_callable_arguments(parser, line, false, true)?;
            let template = reference
                .as_ref()
                .and_then(|r| r.node("var"))
                .cloned()
                .unwrap_or_default();
            let name = MacroName::Literal(macro_name.unwrap_or_default());
            let mut node = macro_reference(template, name, arguments, line);
            node.set_attr("_has_call_parentheses", true);
            return Ok(node);
        }
        let args = parse_named_arguments(parser, false)?;
        let function = parser.get_function(&name, line)?;
        if let Some(callable) = function.options().parser_callable.clone() {
            let mut node = callable(parser, args, line)?;
            // remember the original function name so the sandbox can enforce
            // the allow-list even though the parser callable returned a specialized node
            node.set_attr("sandboxed_function_name", Attr::Str(name));
            node.set_attr("sandboxed_function", Attr::Function(function));
            return Ok(node);
        }
        Ok(function_expression(
            function.node_kind(),
            function,
            args,
            line,
        ))
    }
}
