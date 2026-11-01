//! Template loaders (`Twig\Loader\*`).
//!
//! A [`Loader`] turns a template name into a [`Source`]. The built-in loaders mirror
//! Twig's: [`ArrayLoader`] (in memory), [`FilesystemLoader`] (directories with namespaces)
//! and [`ChainLoader`] (first loader that knows the name wins). [`BytesLoader`] additionally
//! decodes non-UTF-8 templates (feature `encoding`).

mod array;
#[cfg(feature = "encoding")]
mod bytes;
mod chain;
mod filesystem;

pub use array::ArrayLoader;
#[cfg(feature = "encoding")]
pub use bytes::BytesLoader;
pub use chain::ChainLoader;
pub use filesystem::{FilesystemLoader, MAIN_NAMESPACE};

use crate::error::Error;
use crate::source::Source;
use crate::sync::MaybeSendSync;
use std::sync::Arc;

/// Finds template sources by name (`Twig\Loader\LoaderInterface`).
pub trait Loader: MaybeSendSync {
    /// The source of `name`; a `LoaderError` when it does not exist.
    fn source(&self, name: &str) -> Result<Source, Error>;

    /// Whether `name` exists.
    fn exists(&self, name: &str) -> bool;

    /// The cache key of `name` (`getCacheKey()`): changes whenever the template might.
    /// The default is `name:code`, which is what [`ArrayLoader`] uses.
    fn cache_key(&self, name: &str) -> Result<String, Error> {
        Ok(format!("{name}:{}", self.source(name)?.code()))
    }

    /// Whether the compiled form of `name` is still current for a cache written at `time`
    /// (seconds since the Unix epoch). The default is `true` for templates that exist.
    fn is_fresh(&self, name: &str, _time: i64) -> Result<bool, Error> {
        self.source(name).map(|_| true)
    }

    /// The PHP class name this loader corresponds to, used in [`ChainLoader`] error messages.
    fn class_name(&self) -> String {
        "Twig\\Loader\\LoaderInterface".to_owned()
    }
}

impl<L: Loader + ?Sized> Loader for Arc<L> {
    fn source(&self, name: &str) -> Result<Source, Error> {
        (**self).source(name)
    }

    fn exists(&self, name: &str) -> bool {
        (**self).exists(name)
    }

    fn cache_key(&self, name: &str) -> Result<String, Error> {
        (**self).cache_key(name)
    }

    fn is_fresh(&self, name: &str, time: i64) -> Result<bool, Error> {
        (**self).is_fresh(name, time)
    }

    fn class_name(&self) -> String {
        (**self).class_name()
    }
}
