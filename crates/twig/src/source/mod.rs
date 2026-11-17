//! Template source: code, name, path and offset-to-column mapping.
//!
//! Port of `Twig\Source`.

use std::fmt;
use std::sync::{Arc, OnceLock};

struct Inner {
    code: String,
    name: String,
    path: String,
    /// Byte offsets at which a line starts, computed on first use.
    line_starts: OnceLock<Vec<usize>>,
}

/// The source of a template. Cloning is cheap (shared, immutable data).
#[derive(Clone)]
pub struct Source {
    inner: Arc<Inner>,
}

impl Source {
    /// A source without a file path.
    pub fn new(code: impl Into<String>, name: impl Into<String>) -> Self {
        Self::with_path(code, name, "")
    }

    /// A source loaded from the file at `path`.
    pub fn with_path(
        code: impl Into<String>,
        name: impl Into<String>,
        path: impl Into<String>,
    ) -> Self {
        Self {
            inner: Arc::new(Inner {
                code: code.into(),
                name: name.into(),
                path: path.into(),
                line_starts: OnceLock::new(),
            }),
        }
    }

    /// Estimated heap bytes of the shared source data (code, name, path, line table).
    pub(crate) fn heap_bytes(&self) -> usize {
        let i = &self.inner;
        let lines = i
            .line_starts
            .get()
            .map_or(0, |v| v.capacity() * std::mem::size_of::<usize>());
        std::mem::size_of::<Inner>()
            + 16
            + i.code.capacity()
            + i.name.capacity()
            + i.path.capacity()
            + lines
    }

    /// The template code.
    pub fn code(&self) -> &str {
        &self.inner.code
    }

    /// The template name, as shown in error messages.
    pub fn name(&self) -> &str {
        &self.inner.name
    }

    /// The file path, or an empty string when the template is not file-backed.
    pub fn path(&self) -> &str {
        &self.inner.path
    }

    /// Returns the 1-based column (in bytes) of a byte offset.
    ///
    /// `"\r\n"` and a lone `"\r"` count as a single line terminator, exactly
    /// like `Source::getColumn()`. Offsets past the end are clamped.
    pub fn column(&self, offset: usize) -> usize {
        let starts = self.line_starts();
        let offset = offset.min(self.inner.code.len());
        let idx = starts.partition_point(|&s| s <= offset).saturating_sub(1);
        offset - starts.get(idx).copied().unwrap_or(0) + 1
    }

    /// Like [`Source::column`] for an optional offset (`None` yields `None`).
    pub fn column_at(&self, offset: Option<usize>) -> Option<usize> {
        offset.map(|o| self.column(o))
    }

    fn line_starts(&self) -> &[usize] {
        self.inner.line_starts.get_or_init(|| {
            let mut starts = vec![0];
            for (i, b) in self.inner.code.bytes().enumerate() {
                // After "\r" a new line starts even when "\n" follows: an offset
                // pointing at that "\n" reports column 1 in PHP as well.
                if b == b'\n' || b == b'\r' {
                    starts.push(i + 1);
                }
            }
            starts
        })
    }
}

impl PartialEq for Source {
    fn eq(&self, other: &Self) -> bool {
        self.code() == other.code() && self.name() == other.name() && self.path() == other.path()
    }
}

impl Eq for Source {}

impl fmt::Debug for Source {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Source")
            .field("name", &self.name())
            .field("path", &self.path())
            .field("len", &self.code().len())
            .finish()
    }
}

#[cfg(test)]
mod tests;
