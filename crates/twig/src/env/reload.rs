//! `auto_reload`: asks the loader whether a cached template is still fresh on a cache hit. Nothing here runs when the option is off.

use super::Environment;

/// Seconds since the Unix epoch.
pub(crate) fn now_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}

impl Environment {
    /// Whether the cached `name`, loaded at `time`, is still current: one `Loader::is_fresh`
    /// call (for the file loader a single `stat`). A loader error counts as stale, so the
    /// reload reports the real error. The load time is kept by the template cache, so it goes
    /// away with the entry.
    pub(crate) fn reload_is_fresh(&self, name: &str, time: i64) -> bool {
        self.loader
            .as_ref()
            .is_some_and(|l| l.is_fresh(name, time).unwrap_or(false))
    }
}
