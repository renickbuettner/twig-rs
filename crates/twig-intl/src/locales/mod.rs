mod codes;
include!("generated_modules.rs");

use std::cmp::Ordering;

#[derive(Clone, Copy)]
pub(super) struct Names<const N: usize> {
    text: &'static str,
    starts: [u16; N],
}

impl<const N: usize> Names<N> {
    pub(super) const fn new(text: &'static str) -> Self {
        let bytes = text.as_bytes();
        assert!(
            bytes.len() <= u16::MAX as usize,
            "name table exceeds u16 offsets"
        );
        let mut starts = [0; N];
        let mut count = 1;
        let mut cursor = 0;
        while cursor < bytes.len() {
            if bytes[cursor] == b'|' {
                assert!(count < N, "name table has too many entries");
                let next = cursor + 1;
                assert!(next <= u16::MAX as usize, "name table exceeds u16 offsets");
                starts[count] = next as u16;
                count += 1;
            }
            cursor += 1;
        }
        assert!(count == N, "name table entry count mismatch");
        Self { text, starts }
    }

    pub(super) fn get(&self, index: usize) -> Option<&'static str> {
        let start = usize::from(*self.starts.get(index)?);
        let end = if index + 1 < N {
            usize::from(self.starts[index + 1]) - 1
        } else {
            self.text.len()
        };
        let value = self.text.get(start..end)?;
        (!value.is_empty()).then_some(value)
    }

    pub(super) fn binary_search_by<F>(&self, mut compare: F) -> Result<usize, usize>
    where
        F: FnMut(&str) -> Ordering,
    {
        let mut left = 0;
        let mut right = N;
        while left < right {
            let middle = left + (right - left) / 2;
            let Some(value) = self.get(middle) else {
                return Err(middle);
            };
            match compare(value) {
                Ordering::Less => left = middle + 1,
                Ordering::Greater => right = middle,
                Ordering::Equal => return Ok(middle),
            }
        }
        Err(left)
    }
}

#[derive(Clone, Copy)]
pub(super) struct SmallNames<const N: usize>([&'static str; N]);

impl<const N: usize> SmallNames<N> {
    pub(super) const fn new(values: [&'static str; N]) -> Self {
        Self(values)
    }

    pub(super) fn get(&self, index: usize) -> Option<&'static str> {
        self.0.get(index).copied()
    }
}

#[derive(Clone, Copy)]
pub(super) struct CurrencySymbols(&'static [(u16, &'static str)]);

impl CurrencySymbols {
    pub(super) const fn new(values: &'static [(u16, &'static str)]) -> Self {
        Self(values)
    }

    pub(super) fn get(&self, index: usize) -> Option<&'static str> {
        let index = u16::try_from(index).ok()?;
        self.0
            .binary_search_by_key(&index, |(currency_index, _)| *currency_index)
            .ok()
            .map(|position| self.0[position].1)
    }
}

#[derive(Clone, Copy)]
pub(super) struct FixedCodes<const N: usize, const WIDTH: usize> {
    joined: &'static str,
}

impl<const N: usize, const WIDTH: usize> FixedCodes<N, WIDTH> {
    pub(super) const fn new(joined: &'static str) -> Self {
        assert!(joined.len() == N * WIDTH, "fixed code list length mismatch");
        Self { joined }
    }

    pub(super) fn get(&self, index: usize) -> Option<&'static str> {
        if index >= N {
            return None;
        }
        let start = index * WIDTH;
        self.joined.get(start..start + WIDTH)
    }

    pub(super) fn binary_search_by<F>(&self, mut compare: F) -> Result<usize, usize>
    where
        F: FnMut(&str) -> Ordering,
    {
        let mut left = 0;
        let mut right = N;
        while left < right {
            let middle = left + (right - left) / 2;
            let Some(code) = self.get(middle) else {
                return Err(middle);
            };
            match compare(code) {
                Ordering::Less => left = middle + 1,
                Ordering::Greater => right = middle,
                Ordering::Equal => return Ok(middle),
            }
        }
        Err(left)
    }
}

pub(super) type RegionNames = Names<{ codes::REGION_COUNT }>;
pub(super) type LanguageNames = Names<{ codes::LANGUAGE_COUNT }>;
pub(super) type CurrencyNames = Names<{ codes::CURRENCY_COUNT }>;
pub(super) type LocaleNames = Names<{ codes::LOCALE_TAG_COUNT }>;
pub(super) type ZoneNames = Names<{ codes::TIME_ZONE_COUNT }>;
pub(super) type MonthNames = SmallNames<12>;
pub(super) type WeekdayNames = SmallNames<7>;

pub(super) struct LocaleData {
    pub(super) number: NumberData,
    pub(super) date: DateData,
    pub(super) names: NamesData,
}

#[derive(Clone, Copy)]
pub(super) struct NumberData {
    pub(super) decimal: char,
    pub(super) grouping: char,
    pub(super) currency_decimal: char,
    pub(super) currency_grouping: char,
    pub(super) minus: &'static str,
    pub(super) infinity: &'static str,
    pub(super) nan: &'static str,
    pub(super) percent_sign: &'static str,
    pub(super) min_grouping_digits: u8,
    pub(super) percent_positive: &'static str,
    pub(super) percent_negative: &'static str,
    pub(super) currency_positive: &'static str,
    pub(super) currency_negative: &'static str,
    pub(super) currency_symbols: &'static CurrencySymbols,
}

// The generated tables always carry every field; most are read only by the date filters.
#[cfg_attr(not(feature = "datetime"), allow(dead_code))]
#[derive(Clone, Copy)]
pub(super) struct DateData {
    pub(super) months_format_wide: MonthNames,
    pub(super) months_format_abbreviated: MonthNames,
    pub(super) months_standalone_wide: MonthNames,
    pub(super) months_standalone_abbreviated: MonthNames,
    pub(super) weekdays_wide: WeekdayNames,
    pub(super) weekdays_abbreviated: WeekdayNames,
    pub(super) first_weekday: u8,
    pub(super) am: &'static str,
    pub(super) pm: &'static str,
    pub(super) flexible_am: &'static str,
    pub(super) flexible_pm: &'static str,
    pub(super) date_patterns: [&'static str; 4],
    pub(super) time_patterns: [&'static str; 4],
    pub(super) datetime_patterns: [&'static str; 4],
}

// The GMT offset patterns are read only by the date filters.
#[cfg_attr(not(feature = "datetime"), allow(dead_code))]
#[derive(Clone, Copy)]
pub(super) struct NamesData {
    pub(super) regions: &'static RegionNames,
    pub(super) languages: &'static LanguageNames,
    pub(super) language_dialects: &'static LocaleNames,
    pub(super) currencies: &'static CurrencyNames,
    pub(super) locale_pattern: &'static str,
    pub(super) utc_name: &'static str,
    pub(super) gmt_positive: &'static str,
    pub(super) gmt_negative: &'static str,
    pub(super) gmt_zero: &'static str,
    pub(super) zones: &'static ZoneNames,
}

include!("generated_registry.rs");

#[allow(clippy::needless_lifetimes)]
pub(super) fn lookup(
    language: &str,
    script: Option<&str>,
    region: Option<&str>,
) -> &'static LocaleData {
    if let Some(region) = region {
        if let Some((_, _, _, data)) =
            VARIANTS
                .iter()
                .find(|(lang, variant_script, variant_region, _)| {
                    ascii_eq(lang, language)
                        && variant_region.is_some_and(|candidate| ascii_eq(candidate, region))
                        && variant_script.is_some_and(|candidate| {
                            script.is_some_and(|script| ascii_eq(candidate, script))
                        })
                })
        {
            return data;
        }
        if let Some((_, _, _, data)) =
            VARIANTS
                .iter()
                .find(|(lang, variant_script, variant_region, _)| {
                    ascii_eq(lang, language)
                        && variant_script.is_none()
                        && variant_region.is_some_and(|candidate| ascii_eq(candidate, region))
                })
        {
            return data;
        }
    }
    if let Some(script) = script
        && let Some((_, _, _, data)) =
            VARIANTS
                .iter()
                .find(|(lang, variant_script, variant_region, _)| {
                    ascii_eq(lang, language)
                        && variant_region.is_none()
                        && variant_script.is_some_and(|candidate| ascii_eq(candidate, script))
                })
    {
        return data;
    }
    let language = if ascii_eq(language, "no") {
        "nb"
    } else {
        language
    };
    LANGUAGES
        .iter()
        .find(|(candidate, _)| ascii_eq(candidate, language))
        .map_or(&en::EN, |(_, data)| data)
}

pub(super) fn canonical_language(language: &str) -> Option<&'static str> {
    if ascii_eq(language, "no") {
        return Some("nb");
    }
    LANGUAGES
        .iter()
        .find(|(candidate, _)| ascii_eq(candidate, language))
        .map(|(language, _)| *language)
}

/// The language subtags compiled into this build, English included.
pub(super) fn languages() -> impl Iterator<Item = &'static str> {
    LANGUAGES.iter().map(|(language, _)| *language)
}

pub(super) fn canonical_script(script: &str) -> Option<&'static str> {
    ["Hans", "Hant", "Latn", "Cyrl"]
        .into_iter()
        .find(|candidate| ascii_eq(candidate, script))
}

pub(super) fn canonical_region(region: &str) -> Option<&'static str> {
    region_index(region).and_then(|index| codes::REGION_CODES.get(index))
}

pub(super) fn region_index(code: &str) -> Option<usize> {
    codes::REGION_CODES
        .binary_search_by(|candidate| ascii_cmp(candidate, code))
        .ok()
}

pub(super) fn language_index(code: &str) -> Option<usize> {
    codes::LANGUAGE_CODES
        .binary_search_by(|candidate| ascii_cmp(candidate, code))
        .ok()
}

pub(super) fn currency_index(code: &str) -> Option<usize> {
    codes::CURRENCY_CODES
        .binary_search_by(|candidate| ascii_cmp(candidate, code))
        .ok()
}

pub(super) fn currency_digits(code: &str) -> Option<u8> {
    currency_index(code).and_then(|index| codes::CURRENCY_FRACTION_DIGITS.get(index).copied())
}

pub(super) fn currency_symbol(data: &LocaleData, code: &str) -> Option<&'static str> {
    currency_index(code).and_then(|index| data.number.currency_symbols.get(index))
}

pub(super) fn region_name(data: &LocaleData, code: &str) -> Option<&'static str> {
    region_index(code).and_then(|index| data.names.regions.get(index))
}

pub(super) fn language_name(data: &LocaleData, code: &str) -> Option<&'static str> {
    language_index(code).and_then(|index| data.names.languages.get(index))
}

pub(super) fn language_dialect_name(data: &LocaleData, code: &str) -> Option<&'static str> {
    let code = code.split(['.', '@']).next().unwrap_or(code);
    codes::LOCALE_TAGS
        .binary_search_by(|candidate| locale_code_cmp(candidate, code))
        .ok()
        .and_then(|index| data.names.language_dialects.get(index))
}

pub(super) fn currency_name(data: &LocaleData, code: &str) -> Option<&'static str> {
    currency_index(code).and_then(|index| data.names.currencies.get(index))
}

pub(super) fn timezone_name(data: &LocaleData, zone: &str) -> Option<&'static str> {
    codes::TIME_ZONE_IDS
        .binary_search_by(|candidate| ascii_cmp(candidate, zone))
        .ok()
        .and_then(|index| data.names.zones.get(index))
}

pub(super) fn country_zones(code: &str) -> &'static [&'static str] {
    let Ok(index) =
        codes::COUNTRY_TIME_ZONES.binary_search_by(|(candidate, _)| ascii_cmp(candidate, code))
    else {
        return &[];
    };
    codes::COUNTRY_TIME_ZONES[index].1
}

pub(super) fn zone_ids() -> &'static [&'static str] {
    codes::TIME_ZONE_ID_LIST
}

fn ascii_eq(a: &str, b: &str) -> bool {
    ascii_cmp(a, b) == Ordering::Equal
}

fn ascii_cmp(a: &str, b: &str) -> Ordering {
    a.bytes()
        .map(|byte| byte.to_ascii_uppercase())
        .cmp(b.bytes().map(|byte| byte.to_ascii_uppercase()))
}

fn locale_code_cmp(a: &str, b: &str) -> Ordering {
    let normalize = |byte: u8| {
        if byte == b'_' {
            b'-'
        } else {
            byte.to_ascii_uppercase()
        }
    };
    a.bytes().map(normalize).cmp(b.bytes().map(normalize))
}
