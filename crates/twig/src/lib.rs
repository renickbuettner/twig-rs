//! A Rust implementation of the [Twig](https://twig.symfony.com) template language.
//!
//! Work in progress: see `docs/` and the repository README.
#![cfg_attr(
    not(feature = "unstable-ast"),
    allow(private_interfaces, private_bounds)
)]
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

#[cfg(feature = "unstable-ast")]
pub mod ast;
#[cfg(not(feature = "unstable-ast"))]
#[allow(unreachable_pub)]
pub(crate) mod ast;
#[cfg(feature = "encoding")]
pub mod charset;
pub mod deprecation;
pub mod env;
pub mod error;
pub mod escaper;
pub mod ext;
pub mod lexer;
pub mod loader;
pub mod parser;
pub mod runtime;
pub mod sandbox;
pub mod source;
pub mod sync;
pub mod token;
pub mod value;

pub use deprecation::Deprecation;
pub use env::{Environment, Module};
pub use error::{Error, ErrorKind};
pub use lexer::{Lexer, LexerOptions, OperatorSet};
pub use runtime::{BlockChain, ChainEntry, RenderOutput, TemplateRef};
pub use sandbox::{Sandbox, SandboxConfig, SandboxRuntime, SecurityPolicy};
pub use source::Source;
pub use token::{Token, TokenStream, TokenType, TokenValue, Values};
pub use value::{Array, InvalidUtf8, Key, Markup, Object, Value};
