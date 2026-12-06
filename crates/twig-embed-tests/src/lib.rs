//! Call sites of the `embed` macros, used by the integration tests in `tests/`.
//!
//! The doc tests below are the `compile_fail` coverage of the derives; `tests/compile_errors.rs`
//! asserts the messages and spans of the same cases.
//!
//! ```
//! use twig_rs::ToValue;
//! #[derive(ToValue)]
//! struct Fine { a: u8, #[twig(rename = "b")] c: Vec<String> }
//! # let _ = Fine { a: 1, c: vec![] }.to_array();
//! ```
//!
//! ```compile_fail
//! use twig_rs::ToValue;
//! #[derive(ToValue)]
//! struct Tuple(u8);
//! ```
//!
//! ```compile_fail
//! use twig_rs::ToValue;
//! #[derive(ToValue)]
//! enum Choice { A, B }
//! ```
//!
//! ```compile_fail
//! use twig_rs::ToValue;
//! #[derive(ToValue)]
//! struct Unknown { #[twig(nope)] a: u8 }
//! ```
//!
//! ```compile_fail
//! use twig_rs::ToValue;
//! struct NotConvertible;
//! #[derive(ToValue)]
//! struct Holder { a: NotConvertible }
//! ```

use twig_rs::embed::TemplateDir;
use twig_rs::loader::EmbeddedLoader;

pub mod pages;
pub mod sub;

/// The small fixture next to this crate's `src/`: `templates!` as a user writes it.
pub fn app_templates() -> TemplateDir {
    twig_rs::templates!("templates")
}

/// The complex-layout example: disk in debug builds, embedded in release builds.
pub fn complex_templates() -> TemplateDir {
    twig_rs::templates!("../../examples/complex-layout/templates")
}

/// The same directory, always embedded.
pub fn complex_embedded() -> EmbeddedLoader {
    twig_rs::embed_templates!("../../examples/complex-layout/templates")
}

/// Where the complex-layout templates live on disk (for the reference loader).
pub const COMPLEX_DIR: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../examples/complex-layout/templates"
);
