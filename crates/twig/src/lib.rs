//! A from-scratch Rust implementation of the [Twig](https://twig.symfony.com) template
//! language, tracking Twig 3.31.1.
//!
//! The engine lexes, parses and interprets templates directly; there is no PHP code
//! generation. PHP scalar semantics (loose comparison, float printing, array keys) are
//! reproduced and checked against the PHP reference.
//!
//! # Quick start
//!
//! ```
//! use twig_rs::loader::ArrayLoader;
//! use twig_rs::{Array, Environment, Value};
//!
//! let mut env = Environment::new();
//! env.set_loader(ArrayLoader::with_templates([(
//!     "hello.twig",
//!     "Hello {{ name|upper }}!",
//! )]));
//!
//! let mut context = Array::new();
//! context.insert_str("name", Value::str("world"));
//! assert_eq!(env.render("hello.twig", &context)?, "Hello WORLD!");
//! # Ok::<(), twig_rs::Error>(())
//! ```
//!
//! Load templates from disk with [`loader::FilesystemLoader`], combine loaders with
//! [`loader::ChainLoader`], add filters/functions/tests/tags through [`env::Extension`],
//! and restrict untrusted templates with the [`sandbox`] module. Errors are one
//! [`Error`] type with an [`ErrorKind`] that maps to Twig's exception classes.
//!
//! # Features
//!
//! * `unstable-ast` (default): makes the [`ast`] module public. Its shape follows Twig 3.31
//!   and may change until 1.0.
//! * `date` (default): the `date` filter and function, `date_modify` and the
//!   `DateTime`/`DateInterval` host values (uses `jiff`).
//! * `tzdb-bundled` (default): implies `date`; compiles the IANA time zone database in
//!   (otherwise only UTC, offsets and abbreviations resolve unless a provider is set).
//! * `encoding` (opt-in): `convert_encoding`, charset decoding/encoding at the render
//!   boundary and `loader::BytesLoader` (uses `encoding_rs`).
//! * `pcre-fancy` (opt-in): `matches` on `fancy-regex` instead of the in-house matcher;
//!   not additive (it swaps the engine for every crate in the build).
//! * `derive` (opt-in): `#[derive(ToValue)]` and `#[derive(Template)]`; `embed` (opt-in,
//!   implies `derive`): `templates!`, `embed_templates!`, `template!`.
//!
//! The crate compiles for `wasm32-unknown-unknown`; see [`sync::MaybeSendSync`] for the
//! thread-safety bounds there.
#![cfg_attr(
    not(feature = "unstable-ast"),
    allow(private_interfaces, private_bounds)
)]
#![warn(missing_docs)]
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]
// Single-threaded wasm drops the `Send + Sync` bound of host objects (see `sync`), so `Value` is
// legitimately `!Send` there.
#![cfg_attr(
    all(target_arch = "wasm32", not(target_feature = "atomics")),
    allow(clippy::arc_with_non_send_sync)
)]

#[cfg(feature = "unstable-ast")]
pub mod ast;
#[cfg(not(feature = "unstable-ast"))]
#[allow(unreachable_pub)]
pub(crate) mod ast;
#[cfg(feature = "encoding")]
pub mod charset;
pub mod deprecation;
#[cfg(feature = "derive")]
pub mod derive;
#[cfg(feature = "embed")]
pub mod embed;
pub mod env;
pub mod error;
pub mod escaper;
pub mod ext;
pub(crate) mod hash;
pub mod lexer;
pub mod loader;
pub mod parser;
pub mod runtime;
pub mod sandbox;
pub mod source;
pub mod sync;
pub mod testing;
pub mod token;
pub mod util;
pub mod value;

pub use deprecation::Deprecation;
pub use env::{Environment, Module};
pub use error::{Error, ErrorKind};
pub use lexer::{Lexer, LexerOptions, OperatorSet};
pub use runtime::{BlockChain, ChainEntry, RenderOutput, TemplateRef};
pub use sandbox::{Sandbox, SandboxConfig, SandboxRuntime, SecurityPolicy};
pub use source::Source;
pub use token::{Token, TokenStream, TokenType, TokenValue, Values};
pub use value::{Array, InvalidUtf8, Key, Markup, Object, ToValue, Value};

/// `#[derive(ToValue)]` (feature `derive`); the trait of the same name is [`value::ToValue`].
#[cfg(feature = "derive")]
pub use twig_embed::{Template, ToValue};
