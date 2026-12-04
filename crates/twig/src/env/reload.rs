//! `auto_reload`: notes when a template was loaded and asks the loader whether it is still
//! fresh on a cache hit. Nothing here runs when the option is off.

use super::Environment;

/// Seconds since the Unix epoch.
pub(crate) fn now_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}

impl Environment {
    /// Records that `name` was (re)loaded at `time`.
    pub(crate) fn reload_note(&self, name: &str, time: i64) {
        if let Ok(mut m) = self.loaded_at.lock() {
            m.insert(name.to_owned(), time);
        }
    }

    /// Whether the cached `name` is still current: one `Loader::is_fresh` call (for the file
    /// loader a single `stat`). A template with no recorded load time or a loader error counts
    /// as stale, so the reload reports the real error.
    pub(crate) fn reload_is_fresh(&self, name: &str) -> bool {
        let Some(time) = self
            .loaded_at
            .lock()
            .ok()
            .and_then(|m| m.get(name).copied())
        else {
            return false;
        };
        self.loader
            .as_ref()
            .is_some_and(|l| l.is_fresh(name, time).unwrap_or(false))
    }
}
