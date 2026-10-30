//! Template loaders (`Twig\Loader\*`).

mod array;
#[cfg(feature = "encoding")]
mod bytes;

pub use array::ArrayLoader;
#[cfg(feature = "encoding")]
pub use bytes::BytesLoader;

use crate::error::Error;
use crate::source::Source;
use crate::sync::MaybeSendSync;

/// Finds template sources by name.
pub trait Loader: MaybeSendSync {
    /// The source of `name`; a `LoaderError` when it does not exist.
    fn source(&self, name: &str) -> Result<Source, Error>;

    /// Whether `name` exists.
    fn exists(&self, name: &str) -> bool;
}
