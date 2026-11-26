//! The lexer: a hand-written port of `Twig\Lexer`.
//!
//! The lexer is a state machine over the states `DATA`, `BLOCK`, `VAR`, `STRING`
//! and `INTERPOLATION`. It works on bytes (like PHP) so offsets and columns are
//! byte based. Deprecations (e.g. superfluous escapes in strings) are collected
//! on the returned [`TokenStream`] instead of being triggered.
//!
//! Known deviations from PHP: `whitespace_line_chars` holds literal characters
//! (not a regex class); string escapes producing bytes that are not valid UTF-8
//! are converted lossily; `Token::ARROW_TYPE`/`SPREAD_TYPE` deprecations are not
//! emitted by `Token::test`.

mod comments;
mod data;
mod escapes;
mod expression;
mod numbers;
mod operators;
mod options;
mod starts;
mod states;
mod string;
mod verbatim;
mod whitespace;

pub use operators::{DEFAULT_OPERATOR_TOKENS, OperatorSet};
pub use options::LexerOptions;

use crate::error::Error;
use crate::source::Source;
use crate::token::{TokenStream, TokenType};
use states::{Run, State};

/// A configured lexer. Create it once and reuse it for many templates.
#[derive(Debug, Clone)]
pub struct Lexer {
    options: LexerOptions,
    operators: OperatorSet,
    start_bytes: [bool; 256],
}

impl Default for Lexer {
    fn default() -> Self {
        Self::new(LexerOptions::default())
    }
}

impl Lexer {
    /// A lexer with Twig's core operators.
    pub fn new(options: LexerOptions) -> Self {
        Self::with_operators(options, OperatorSet::default())
    }

    /// A lexer with a custom operator set (extensions can register more operators).
    pub fn with_operators(options: LexerOptions, operators: OperatorSet) -> Self {
        let start_bytes = Self::start_bytes(&options);
        Self {
            options,
            operators,
            start_bytes,
        }
    }

    /// The delimiter configuration.
    pub fn options(&self) -> &LexerOptions {
        &self.options
    }

    /// The operators the lexer recognises.
    pub fn operators(&self) -> &OperatorSet {
        &self.operators
    }

    /// Tokenizes a template. Port of `Lexer::tokenize()`.
    pub fn tokenize(&self, source: &Source) -> Result<TokenStream, Error> {
        let mut run = Run::new(self, source);
        run.starts = self.find_starts(run.bytes);
        while run.cursor < run.end {
            match run.state {
                State::Data => run.lex_data()?,
                State::Block => run.lex_block()?,
                State::Var => run.lex_var()?,
                State::String => run.lex_string()?,
                State::Interpolation => run.lex_interpolation()?,
            }
        }
        run.push_empty(TokenType::Eof);
        if let Some((bracket, line)) = run.brackets.pop() {
            let text = run.bracket_text(bracket);
            return Err(run.syntax_error(format!("Unclosed \"{text}\"."), line, None));
        }
        Ok(TokenStream::new(run.tokens, source.clone()).with_deprecations(run.deprecations))
    }
}

#[cfg(test)]
mod tests;
