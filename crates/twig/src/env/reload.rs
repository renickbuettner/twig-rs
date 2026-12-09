use super::Environment;

/// Seconds since the Unix epoch.
///
/// `SystemTime::now()` panics on `wasm32-unknown-unknown`; epoch is a safe stand-in there
/// (only native loaders compare it with file times).
pub(crate) fn now_secs() -> i64 {
    #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
    {
        0
    }
    #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}

impl Environment {
    /// Whether the cached `name` loaded at `time` is still current (one `Loader::is_fresh` call).
    /// A loader error counts as stale so the reload reports the real error.
    pub(crate) fn reload_is_fresh(&self, name: &str, time: i64) -> bool {
        self.loader
            .as_ref()
            .is_some_and(|l| l.is_fresh(name, time).unwrap_or(false))
    }
}
