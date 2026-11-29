//! Errors with a span: they become `compile_error!` pointing at the offending token.

use proc_macro::{Group, Span, TokenStream, TokenTree};

/// A message and the span of the token that caused it.
pub struct Error {
    pub span: Span,
    pub message: String,
}

impl Error {
    pub fn new(span: Span, message: impl Into<String>) -> Self {
        Error {
            span,
            message: message.into(),
        }
    }

    /// `::core::compile_error!("message")` with every token placed at the span.
    pub fn into_stream(self) -> TokenStream {
        let code = format!("::core::compile_error!({:?});", self.message);
        respan(code.parse().unwrap_or_default(), self.span)
    }
}

fn respan(stream: TokenStream, span: Span) -> TokenStream {
    stream
        .into_iter()
        .map(|mut tree| {
            if let TokenTree::Group(group) = &tree {
                let mut inner = Group::new(group.delimiter(), respan(group.stream(), span));
                inner.set_span(span);
                tree = TokenTree::Group(inner);
            } else {
                tree.set_span(span);
            }
            tree
        })
        .collect()
}
