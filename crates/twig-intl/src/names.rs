//! Localized ISO display names and timezone labels backed by generated CLDR data.

use crate::locale::Locale;
use crate::locales;
use crate::number;
use twig_rs::value::Value;

/// Returns a localized ISO 3166-1 alpha-2 country name, echoing unknown codes unchanged.
pub(crate) fn country_name(code: &str, locale: &str) -> String {
    let locale = Locale::parse(locale);
    locales::region_name(locale.data(), code)
        .map(str::to_owned)
        .unwrap_or_else(|| code.to_owned())
}

/// Returns a localized ISO 639 language name, echoing unknown codes unchanged.
pub(crate) fn language_name(code: &str, locale: &str) -> String {
    let locale = Locale::parse(locale);
    locales::language_name(locale.data(), code)
        .or_else(|| locales::language_dialect_name(locale.data(), code))
        .map(str::to_owned)
        .unwrap_or_else(|| code.to_owned())
}

/// Returns a localized ISO 4217 currency name, echoing unknown codes unchanged.
pub(crate) fn currency_name(code: &str, locale: &str) -> String {
    let locale = Locale::parse(locale);
    locales::currency_name(locale.data(), code)
        .map(str::to_owned)
        .unwrap_or_else(|| code.to_owned())
}

/// Returns the common symbol for an ISO currency code, localized for the requested locale.
pub(crate) fn currency_symbol(code: &str, locale: &str) -> String {
    number::currency_symbol(code, locale)
}

/// Returns a localized display name for a locale tag.
pub(crate) fn locale_name(code: &str, locale: &str) -> String {
    let base = code.split(['.', '@']).next().unwrap_or("");
    let language_code = base.split(['-', '_']).next().unwrap_or("");
    if locales::canonical_language(language_code).is_none() {
        return code.to_owned();
    }
    let parsed = Locale::parse(code);
    let display = Locale::parse(locale);
    let language =
        locales::language_name(display.data(), parsed.language()).unwrap_or(parsed.language());
    let Some(region) = parsed.region() else {
        return language.to_owned();
    };
    let region = locales::region_name(display.data(), region).unwrap_or(region);
    let pattern = display.data().names.locale_pattern;
    let mut output = String::with_capacity(language.len() + region.len() + pattern.len());
    let mut rest = pattern;
    while !rest.is_empty() {
        if let Some(tail) = rest.strip_prefix("{0}") {
            output.push_str(language);
            rest = tail;
        } else if let Some(tail) = rest.strip_prefix("{1}") {
            output.push_str(region);
            rest = tail;
        } else {
            let next = rest.find('{').unwrap_or(rest.len());
            output.push_str(&rest[..next]);
            rest = &rest[next..];
        }
    }
    output
}

/// Returns a localized generic timezone label with its location, or the original unknown id.
pub(crate) fn timezone_name(timezone: &str, locale: &str) -> String {
    let locale = Locale::parse(locale);
    let data = locale.data();
    if timezone.eq_ignore_ascii_case("UTC") || timezone.eq_ignore_ascii_case("Etc/UTC") {
        return data.names.utc_name.to_owned();
    }
    let Some(label) = locales::timezone_name(data, timezone) else {
        return timezone.to_owned();
    };
    let Some(location) = timezone.rsplit('/').next() else {
        return label.to_owned();
    };
    if location == timezone || timezone.starts_with("Etc/") {
        return label.to_owned();
    }
    let mut output = String::with_capacity(label.len() + location.len() + 3);
    output.push_str(label);
    output.push_str(" (");
    for character in location.chars() {
        output.push(if character == '_' { ' ' } else { character });
    }
    output.push(')');
    output
}

/// Returns all IANA timezone identifiers assigned to an ISO 3166-1 alpha-2 country.
pub(crate) fn country_timezones(code: &str) -> Value {
    Value::list(
        locales::country_zones(code)
            .iter()
            .copied()
            .map(Value::from),
    )
}

/// Returns the ICU time-zone identifier inventory in stable sorted order.
pub fn timezone_ids() -> &'static [&'static str] {
    locales::zone_ids()
}
