//! Host-supplied timezone data for builds without the bundled tz database.
//!
//! With the `tzdb-bundled` feature `jiff` resolves every IANA name itself. Without it (the
//! default `twig-wasm` artifact) the host registers a provider that returns the raw TZif bytes
//! for a name; zones are parsed on first use and cached for the life of the thread.

use jiff::tz::TimeZone;
use std::cell::RefCell;
use std::collections::HashMap;

/// Returns the TZif data of a timezone, or `None` when the name is unknown.
pub type TzProvider = Box<dyn Fn(&str) -> Option<Vec<u8>>>;

thread_local! {
    static PROVIDER: RefCell<Option<TzProvider>> = const { RefCell::new(None) };
    static CACHE: RefCell<HashMap<String, TimeZone>> = RefCell::new(HashMap::new());
}

/// Installs (or, with `None`, removes) the timezone data provider of this thread.
///
/// The provider is consulted when `jiff`'s own database does not know a name: always with
/// `tzdb-bundled` off, never successfully-resolved names otherwise. Names are passed as
/// written in the template (`europe/paris` stays lower-case); matching them case-insensitively
/// is the provider's job.
pub fn set_tz_provider(provider: Option<TzProvider>) {
    PROVIDER.with(|p| *p.borrow_mut() = provider);
    CACHE.with(|c| c.borrow_mut().clear());
}

/// Whether a provider is installed.
pub(super) fn has_provider() -> bool {
    PROVIDER.with(|p| p.borrow().is_some())
}

/// The zone for `name` from the provider, parsing and caching it.
pub(super) fn lookup(name: &str) -> Option<TimeZone> {
    if let Some(tz) = CACHE.with(|c| c.borrow().get(name).cloned()) {
        return Some(tz);
    }
    let bytes = PROVIDER.with(|p| p.borrow().as_ref().and_then(|f| f(name)))?;
    let tz = TimeZone::tzif(name, &bytes).ok()?;
    CACHE.with(|c| c.borrow_mut().insert(name.to_owned(), tz.clone()));
    Some(tz)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ext::core::date::Zone;

    #[test]
    fn provider_resolves_names_the_database_does_not_know() {
        let paris = jiff_tzdb::get("Europe/Paris").map(|(_, bytes)| bytes.to_vec());
        assert!(paris.is_some());
        set_tz_provider(Some(Box::new(move |name| {
            (name == "Test/Zone").then(|| paris.clone()).flatten()
        })));
        assert!(has_provider());
        let zone = Zone::parse("Test/Zone");
        assert!(zone.is_ok(), "{zone:?}");
        // 2024-07-01T00:00:00Z is CEST in Paris.
        let info = zone.map(|z| z.info_at(1_719_792_000));
        assert_eq!(info.map(|i| (i.offset, i.dst)), Ok((7200, true)));
        assert!(Zone::parse("Nope/Zone").is_err());
        set_tz_provider(None);
        assert!(!has_provider());
        assert!(Zone::parse("Test/Zone").is_err());
    }

    #[cfg(not(feature = "tzdb-bundled"))]
    #[test]
    fn unbundled_builds_explain_the_missing_database() {
        set_tz_provider(None);
        let e = Zone::parse("Europe/Paris").err().unwrap_or_default();
        assert!(e.contains("Unknown or bad timezone (Europe/Paris)"), "{e}");
        assert!(e.contains("no timezone database"), "{e}");
        assert!(Zone::parse("UTC").is_ok() && Zone::parse("+02:00").is_ok());
    }
}
