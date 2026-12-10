//! `FilesystemLoader::findTemplate()` with its two caches.

use super::{FilesystemLoader, names};
use crate::error::Error;
use std::path::Path;

const MAX_CACHE_ENTRIES: usize = 4_096;

impl FilesystemLoader {
    /// The file of `name`. With `throw == false` a missing template is `Ok(None)` (invalid
    /// names too), like `findTemplate($name, false)` returning `null`.
    pub(super) fn find_template(&self, name: &str, throw: bool) -> Result<Option<String>, Error> {
        let original = name;
        let name = names::normalize(name);
        let fail = |e: Error| if throw { Err(e) } else { Ok(None) };
        let cached = self.with_state(|s| {
            s.cache
                .get(&name)
                .map(|p| Ok(p.clone()))
                .or_else(|| s.error_cache.get(original).map(|m| Err(m.clone())))
        });
        match cached {
            Some(Ok(path)) => return Ok(Some(path)),
            Some(Err(message)) => return fail(Error::loader(message)),
            None => {}
        }
        let parsed = names::parse(&name).and_then(|(ns, short)| {
            names::validate(short, original)?;
            Ok((ns.to_owned(), short.to_owned()))
        });
        let (namespace, short) = match parsed {
            Ok(p) => p,
            Err(e) => return fail(e),
        };
        let Some(dirs) = self.with_state(|s| s.dirs(&namespace).cloned()) else {
            let message = format!("There are no registered paths for namespace \"{namespace}\".");
            self.with_state(|s| {
                if s.error_cache.contains_key(original) || s.error_cache.len() < MAX_CACHE_ENTRIES {
                    s.error_cache.insert(original.to_owned(), message.clone());
                }
            });
            return fail(Error::loader(message));
        };
        for dir in &dirs {
            let dir = if names::is_absolute(dir) {
                dir.clone()
            } else {
                format!("{}{dir}", self.root)
            };
            let candidate = format!("{dir}/{short}");
            if Path::new(&candidate).is_file() {
                let found = std::fs::canonicalize(&candidate)
                    .map_or(candidate, |p| p.to_string_lossy().into_owned());
                self.with_state(|s| s.cache.insert(name, found.clone()));
                return Ok(Some(found));
            }
        }
        let message = format!(
            "Unable to find template \"{original}\" (looked into: {}).",
            dirs.join(", ")
        );
        self.with_state(|s| {
            if s.error_cache.contains_key(original) || s.error_cache.len() < MAX_CACHE_ENTRIES {
                s.error_cache.insert(original.to_owned(), message.clone());
            }
        });
        fail(Error::loader(message))
    }
}

#[cfg(test)]
mod tests {
    use super::{FilesystemLoader, MAX_CACHE_ENTRIES};

    #[test]
    fn error_cache_stays_bounded_for_distinct_missing_names() {
        let loader = FilesystemLoader::empty(None);
        for index in 0..MAX_CACHE_ENTRIES + 1_000 {
            let name = format!("missing-{index}");
            assert!(loader.find_template(&name, false).is_ok());
        }

        let entries = loader.state.lock().expect("state lock").error_cache.len();
        assert!(entries <= MAX_CACHE_ENTRIES, "cached {entries} errors");
    }
}
