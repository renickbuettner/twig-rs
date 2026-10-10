//! Conformance harness for twig-rs.
//!
//! Parses the upstream Twig `.test` fixture format (see
//! `vendor/twig/src/Test/IntegrationTestCase.php`) so the fixtures can be run
//! against the Rust engine and ratcheted in `conformance/status.toml`.

pub mod fixture;

pub use fixture::{Case, Fixture, load_all, parse};
