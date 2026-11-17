//! The template cache of an `Environment`: unbounded by default, optionally byte-bounded.

mod bounded;
mod counters;
mod limit;
#[cfg(test)]
mod tests;

pub use limit::{CacheLimit, CacheStats};

use crate::error::Error;
use crate::runtime::Template;
use bounded::Bounded;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Compiled templates by name. `Unbounded` is the original `Mutex<HashMap>` and costs nothing
/// extra; `Bounded` enforces a byte budget (see `docs/template-cache.md`).
pub(crate) enum TemplateCache {
    Unbounded(Mutex<HashMap<String, Arc<Template>>>),
    Bounded(Box<Bounded>),
}

impl TemplateCache {
    pub(crate) fn new(limit: Option<CacheLimit>) -> Self {
        match limit {
            None => TemplateCache::Unbounded(Mutex::new(HashMap::new())),
            Some(l) => TemplateCache::Bounded(Box::new(Bounded::new(l))),
        }
    }

    /// The cached template `name`, or the result of `load` (cached unless it fails).
    pub(crate) fn get_or_load(
        &self,
        name: &str,
        load: impl FnOnce() -> Result<Arc<Template>, Error>,
    ) -> Result<Arc<Template>, Error> {
        match self {
            TemplateCache::Unbounded(map) => {
                if let Some(t) = map.lock().ok().and_then(|c| c.get(name).cloned()) {
                    return Ok(t);
                }
                let tpl = load()?;
                if let Ok(mut c) = map.lock() {
                    c.insert(name.to_owned(), tpl.clone());
                }
                Ok(tpl)
            }
            TemplateCache::Bounded(b) => b.get_or_load(name, load),
        }
    }

    pub(crate) fn clear(&self) {
        match self {
            TemplateCache::Unbounded(map) => {
                if let Ok(mut c) = map.lock() {
                    c.clear();
                }
            }
            TemplateCache::Bounded(b) => b.clear(),
        }
    }

    /// Whether a template was compiled since the last `clear`.
    pub(crate) fn has_loaded(&self) -> bool {
        match self {
            TemplateCache::Unbounded(map) => map.lock().map(|c| !c.is_empty()).unwrap_or(true),
            TemplateCache::Bounded(b) => b.has_loaded(),
        }
    }

    pub(crate) fn stats(&self) -> CacheStats {
        match self {
            TemplateCache::Unbounded(map) => {
                let Ok(c) = map.lock() else {
                    return CacheStats::default();
                };
                CacheStats {
                    entries: c.len(),
                    approx_bytes: c.values().map(|t| t.heap_bytes()).sum(),
                    ..CacheStats::default()
                }
            }
            TemplateCache::Bounded(b) => b.stats(),
        }
    }
}
