//! `Twig\Loader\FilesystemLoader`: templates from directories, grouped in namespaces.
//!
//! Template names look like `index.html` (main namespace) or `@admin/index.html`. Names are
//! normalised (3.31 rules, see [`names`]) and may not climb out of the configured
//! directories. Relative directories are resolved against the root path given to
//! [`FilesystemLoader::new`] (the current directory by default).
//!
//! Not supported: `phar://` archives (PHP-only); other URL schemes are treated as absolute
//! paths but resolved by the OS filesystem.

mod find;
mod names;
#[cfg(test)]
mod tests;

pub use names::MAIN_NAMESPACE;

use super::Loader;
use crate::error::Error;
use crate::source::Source;
use std::collections::HashMap;
use std::path::Path;

/// The path as the `&str` the loader stores (non-UTF-8 parts are replaced).
fn path_str(path: &(impl AsRef<Path> + ?Sized)) -> String {
    path.as_ref().to_string_lossy().into_owned()
}

/// `(mtime in nanoseconds, size)` of `path`: what `is_fresh` compares.
fn stamp(path: &str) -> Option<(u128, u64)> {
    let meta = std::fs::metadata(path).ok()?;
    let nanos = meta
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_nanos();
    Some((nanos, meta.len()))
}
use std::sync::Mutex;

#[derive(Default)]
struct State {
    /// Namespace to directories, in insertion order of the namespaces.
    paths: Vec<(String, Vec<String>)>,
    cache: HashMap<String, String>,
    error_cache: HashMap<String, String>,
    /// `(mtime in nanoseconds, size)` of each file when it was last read (`is_fresh`).
    stamps: HashMap<String, (u128, u64)>,
}

impl State {
    fn dirs(&self, ns: &str) -> Option<&Vec<String>> {
        self.paths.iter().find(|(n, _)| n == ns).map(|(_, d)| d)
    }

    /// Empties `ns`, creating it when it is new.
    fn reset(&mut self, ns: &str) {
        match self.paths.iter_mut().find(|(n, _)| n == ns) {
            Some((_, dirs)) => dirs.clear(),
            None => self.paths.push((ns.to_owned(), Vec::new())),
        }
    }

    fn push(&mut self, ns: &str, path: String, append: bool) {
        if !self.paths.iter().any(|(n, _)| n == ns) {
            self.paths.push((ns.to_owned(), Vec::new()));
        }
        if let Some((_, dirs)) = self.paths.iter_mut().find(|(n, _)| n == ns) {
            if append {
                dirs.push(path);
            } else {
                dirs.insert(0, path);
            }
        }
    }

    fn invalidate(&mut self) {
        self.cache.clear();
        self.error_cache.clear();
    }
}

/// Loads templates from the filesystem.
pub struct FilesystemLoader {
    root: String,
    state: Mutex<State>,
}

impl FilesystemLoader {
    /// A loader for `paths` in the main namespace (`root` defaults to the current directory;
    /// an existing `root` is canonicalised). Fails when a path is not a directory.
    pub fn new<P: AsRef<Path>>(
        paths: impl IntoIterator<Item = P>,
        root: Option<&str>,
    ) -> Result<Self, Error> {
        let loader = Self::empty(root);
        let paths: Vec<P> = paths.into_iter().collect();
        if !paths.is_empty() {
            loader.set_paths(paths, MAIN_NAMESPACE)?;
        }
        Ok(loader)
    }

    /// A loader for one directory in the main namespace, relative paths resolved against the
    /// current directory: `FilesystemLoader::from_dir("templates")?`. Accepts `&str`, `String`,
    /// `&Path` and `PathBuf`.
    pub fn from_dir(dir: impl AsRef<Path>) -> Result<Self, Error> {
        Self::new([dir], None)
    }

    /// A loader without paths whose relative directories resolve against `root`.
    pub fn rooted(root: impl AsRef<Path>) -> Self {
        Self::empty(Some(&path_str(root.as_ref())))
    }

    /// A loader without paths.
    pub fn empty(root: Option<&str>) -> Self {
        let base = match root {
            Some(r) => std::fs::canonicalize(r)
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_else(|_| r.to_owned()),
            None => std::env::current_dir()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default(),
        };
        Self {
            root: format!("{base}{}", std::path::MAIN_SEPARATOR),
            state: Mutex::new(State::default()),
        }
    }

    fn with_state<T>(&self, f: impl FnOnce(&mut State) -> T) -> T {
        let mut guard = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        f(&mut guard)
    }

    /// The directories of `namespace`, in lookup order.
    pub fn paths(&self, namespace: &str) -> Vec<String> {
        self.with_state(|s| s.dirs(namespace).cloned().unwrap_or_default())
    }

    /// The namespaces that have paths, in the order they were first used.
    pub fn namespaces(&self) -> Vec<String> {
        self.with_state(|s| s.paths.iter().map(|(n, _)| n.clone()).collect())
    }

    /// Replaces the directories of `namespace`.
    pub fn set_paths<P: AsRef<Path>>(
        &self,
        paths: impl IntoIterator<Item = P>,
        namespace: &str,
    ) -> Result<(), Error> {
        self.with_state(|s| s.reset(namespace));
        for p in paths {
            self.add_path(p, namespace)?;
        }
        Ok(())
    }

    /// Appends a directory; it must exist.
    pub fn add_path(&self, path: impl AsRef<Path>, namespace: &str) -> Result<(), Error> {
        self.insert_path(path, namespace, true, true)
    }

    /// Appends a directory without checking that it exists.
    pub fn add_path_unchecked(&self, path: impl AsRef<Path>, namespace: &str) {
        let _ = self.insert_path(path, namespace, true, false);
    }

    /// Prepends a directory; it must exist.
    pub fn prepend_path(&self, path: impl AsRef<Path>, namespace: &str) -> Result<(), Error> {
        self.insert_path(path, namespace, false, true)
    }

    /// Prepends a directory without checking that it exists.
    pub fn prepend_path_unchecked(&self, path: impl AsRef<Path>, namespace: &str) {
        let _ = self.insert_path(path, namespace, false, false);
    }

    fn insert_path(
        &self,
        path: impl AsRef<Path>,
        namespace: &str,
        append: bool,
        check: bool,
    ) -> Result<(), Error> {
        let path = path_str(path.as_ref());
        let path = path.as_str();
        self.with_state(State::invalidate);
        if check {
            let full = if names::is_absolute(path) {
                path.to_owned()
            } else {
                format!("{}{path}", self.root)
            };
            if !Path::new(&full).is_dir() {
                return Err(Error::loader(format!(
                    "The \"{path}\" directory does not exist (\"{full}\")."
                )));
            }
        }
        let path = path.trim_end_matches(['/', '\\']).to_owned();
        self.with_state(|s| s.push(namespace, path, append));
        Ok(())
    }

    fn template_path(&self, name: &str) -> Result<String, Error> {
        self.find_template(name, true)?
            .ok_or_else(|| Error::loader(format!("Unable to find template \"{name}\".")))
    }

    fn read(path: &str, name: &str) -> Result<String, Error> {
        let bytes = std::fs::read(path).map_err(|e| {
            Error::loader(format!("Unable to read template \"{name}\" ({path}): {e}."))
        })?;
        String::from_utf8(bytes).map_err(|_| {
            Error::loader(format!(
                "Template \"{name}\" ({path}) is not valid UTF-8; use a BytesLoader for other charsets."
            ))
        })
    }
}

impl Loader for FilesystemLoader {
    fn source(&self, name: &str) -> Result<Source, Error> {
        let path = self.template_path(name)?;
        // stat before reading: a change in between only causes a spurious reload
        let stamp = stamp(&path);
        let code = Self::read(&path, name)?;
        if let Some(stamp) = stamp {
            self.with_state(|s| s.stamps.insert(path.clone(), stamp));
        }
        Ok(Source::with_path(code, names::normalize(name), path))
    }

    fn exists(&self, name: &str) -> bool {
        let name = names::normalize(name);
        if self.with_state(|s| s.cache.contains_key(&name)) {
            return true;
        }
        matches!(self.find_template(&name, false), Ok(Some(_)))
    }

    fn cache_key(&self, name: &str) -> Result<String, Error> {
        let path = self.template_path(name)?;
        Ok(path
            .strip_prefix(self.root.as_str())
            .map_or(path.clone(), str::to_owned))
    }

    /// One `stat`: the template is fresh when its modification time and size are those seen
    /// when it was read; for a file never read through this loader, when it was not modified
    /// before `time`.
    fn is_fresh(&self, name: &str, time: i64) -> Result<bool, Error> {
        let path = self.template_path(name)?;
        let Some(current) = stamp(&path) else {
            return Ok(false);
        };
        Ok(match self.with_state(|s| s.stamps.get(&path).copied()) {
            Some(seen) => seen == current,
            None => i64::try_from(current.0 / 1_000_000_000).is_ok_and(|secs| secs < time),
        })
    }

    fn class_name(&self) -> String {
        "Twig\\Loader\\FilesystemLoader".to_owned()
    }
}
