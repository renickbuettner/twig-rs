//! Host-supplied and host-installed TZif timezone data.

use super::tzif::Tzif;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

/// Returns the TZif data of a timezone, or `None` when the name is unknown.
pub type TzProvider = Box<dyn Fn(&str) -> Option<Vec<u8>>>;

thread_local! {
    static PROVIDER: RefCell<Option<TzProvider>> = const { RefCell::new(None) };
    static CACHE: RefCell<HashMap<String, Arc<Tzif>>> = RefCell::new(HashMap::new());
}

/// Installs (or, with `None`, removes) this thread's timezone data provider.
pub fn set_tz_provider(provider: Option<TzProvider>) {
    PROVIDER.with(|p| *p.borrow_mut() = provider);
    CACHE.with(|c| c.borrow_mut().clear());
}

pub(super) fn has_provider() -> bool {
    PROVIDER.with(|p| p.borrow().is_some())
}

pub(super) fn has_system_tzdb() -> bool {
    #[cfg(unix)]
    {
        std::path::Path::new("/usr/share/zoneinfo").is_dir()
    }
    #[cfg(not(unix))]
    {
        false
    }
}

pub(super) fn lookup(name: &str) -> Option<Arc<Tzif>> {
    if let Some(tz) = CACHE.with(|c| c.borrow().get(name).cloned()) {
        return Some(tz);
    }
    if let Some(tz) = PROVIDER
        .with(|p| p.borrow().as_ref().and_then(|f| f(name)))
        .and_then(|bytes| Tzif::parse(&bytes).ok())
        .map(Arc::new)
    {
        CACHE.with(|c| c.borrow_mut().insert(name.to_owned(), tz.clone()));
        return Some(tz);
    }
    #[cfg(unix)]
    if let Some(tz) = lookup_system(name) {
        CACHE.with(|c| c.borrow_mut().insert(name.to_owned(), tz.clone()));
        return Some(tz);
    }
    None
}

#[cfg(unix)]
fn lookup_system(name: &str) -> Option<Arc<Tzif>> {
    use std::path::{Path, PathBuf};
    if name.is_empty()
        || name.starts_with('/')
        || name.contains("..")
        || name.contains('\\')
        || name.contains('\0')
    {
        return None;
    }
    let root = Path::new("/usr/share/zoneinfo");
    let path = root.join(name);
    if path.is_file()
        && let Some(tz) = std::fs::read(path)
            .ok()
            .and_then(|bytes| Tzif::parse(&bytes).ok())
    {
        return Some(Arc::new(tz));
    }
    let components: Vec<&str> = name.split('/').collect();
    if components
        .iter()
        .any(|part| part.is_empty() || *part == ".")
    {
        return None;
    }
    fn find(root: &Path, components: &[&str]) -> Option<PathBuf> {
        let wanted = *components.first()?;
        for entry in std::fs::read_dir(root).ok()? {
            let Ok(entry) = entry else {
                continue;
            };
            if !entry
                .file_name()
                .to_string_lossy()
                .eq_ignore_ascii_case(wanted)
            {
                continue;
            }
            let path = entry.path();
            if components.len() == 1 {
                if path.is_file() {
                    return Some(path);
                }
            } else if entry.file_type().is_ok_and(|kind| kind.is_dir())
                && let Some(found) = find(&path, &components[1..])
            {
                return Some(found);
            }
        }
        None
    }
    let path = find(root, &components)?;
    std::fs::read(path)
        .ok()
        .and_then(|bytes| Tzif::parse(&bytes).ok())
        .map(Arc::new)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ext::core::date::Zone;

    fn header(version: u8, kinds: u32, chars: u32) -> Vec<u8> {
        let mut bytes = b"TZif".to_vec();
        bytes.push(version);
        bytes.extend([0; 15]);
        for count in [0u32, 0, 0, 0, kinds, chars] {
            bytes.extend(count.to_be_bytes());
        }
        bytes
    }

    fn block(types: &[(i32, u8, u8)], chars: &[u8]) -> Vec<u8> {
        let mut bytes = Vec::new();
        for (offset, dst, abbr) in types {
            bytes.extend(offset.to_be_bytes());
            bytes.push(*dst);
            bytes.push(*abbr);
        }
        bytes.extend(chars);
        bytes
    }

    fn cet_tzif() -> Vec<u8> {
        let mut bytes = header(b'2', 1, 4);
        bytes.extend(block(&[(0, 0, 0)], b"UTC\0"));
        bytes.extend(header(b'2', 2, 9));
        bytes.extend(block(&[(3600, 0, 0), (7200, 1, 4)], b"CET\0CEST\0"));
        bytes.extend(b"\nCET-1CEST,M3.5.0,M10.5.0/3\n");
        bytes
    }

    #[test]
    fn provider_resolves_names_and_parses_tzif_v2() {
        let bytes = cet_tzif();
        set_tz_provider(Some(Box::new(move |name| {
            (name == "Test/Zone").then(|| bytes.clone())
        })));
        assert!(has_provider());
        let zone = Zone::parse("Test/Zone");
        assert!(zone.is_ok(), "{zone:?}");
        let info = zone.map(|z| z.info_at(1_719_792_000));
        assert_eq!(info.map(|i| (i.offset, i.dst)), Ok((7200, true)));
        assert!(Zone::parse("Nope/Zone").is_err());
        set_tz_provider(None);
        assert!(!has_provider());
        assert!(Zone::parse("Test/Zone").is_err());
    }

    #[test]
    fn missing_timezone_error_reflects_available_databases() {
        set_tz_provider(None);
        let error = Zone::parse("Unknown/Timezone").err().unwrap_or_default();
        assert!(
            error.contains("Unknown or bad timezone (Unknown/Timezone)"),
            "{error}"
        );
        if has_system_tzdb() {
            assert!(!error.contains("no timezone database"), "{error}");
        } else {
            assert!(error.contains("no timezone database"), "{error}");
        }
        assert!(Zone::parse("UTC").is_ok() && Zone::parse("+02:00").is_ok());
    }
    #[cfg(unix)]
    #[test]
    fn system_lookup_is_case_insensitive_and_rejects_unsafe_names() {
        for name in [
            "",
            "/etc/passwd",
            "../etc/passwd",
            "Europe/../Paris",
            "Europe\\Paris",
            "Europe/\0Paris",
        ] {
            assert!(lookup_system(name).is_none(), "{name:?}");
        }
        if lookup_system("Europe/Paris").is_some() {
            assert!(lookup_system("europe/paris").is_some());
        }
    }
}
