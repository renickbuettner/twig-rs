//! A Rust implementation of the [Twig](https://twig.symfony.com) template language.
//!
//! Work in progress: see `docs/` and the repository README.
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

pub mod deprecation;
pub mod error;
pub mod lexer;
pub mod source;
pub mod token;

pub use deprecation::Deprecation;
pub use error::{Error, ErrorKind};
pub use lexer::{Lexer, LexerOptions, OperatorSet};
pub use source::Source;
pub use token::{Token, TokenStream, TokenType, TokenValue, Values};
