//! Conformance harness for twig-rs.
//!
//! Parses the upstream Twig `.test` fixture format (see
//! `vendor/twig/src/Test/IntegrationTestCase.php`), runs fixtures against the
//! Rust engine and ratchets results in `conformance/status.toml`.

pub mod fixture;
pub mod runner;
pub mod status;

pub use fixture::{Case, Fixture, load_all, parse};
