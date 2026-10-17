//! Template loaders (`Twig\Loader\*`).

mod array;

pub use array::ArrayLoader;

use crate::error::Error;
use crate::source::Source;

/// Finds template sources by name.
pub trait Loader: Send + Sync {
    /// The source of `name`; a `LoaderError` when it does not exist.
    fn source(&self, name: &str) -> Result<Source, Error>;

    /// Whether `name` exists.
    fn exists(&self, name: &str) -> bool;
}
