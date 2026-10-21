//! Conformance harness for twig-rs.
//!
//! Parses the upstream Twig `.test` fixture format (see
//! `vendor/twig/src/Test/IntegrationTestCase.php`), runs fixtures against the
//! Rust engine and ratchets results in `conformance/status.toml`.

pub mod attribute_extensions;
pub mod env;
pub mod fixture;
pub mod golden;
pub mod phpdata;
pub mod runner;
pub mod shims;
pub mod status;
pub mod test_extension;
pub mod test_natives;

pub use env::{default_options, fixture_environment, fixture_environment_with};
pub use fixture::{Case, Fixture, load_all, parse};
