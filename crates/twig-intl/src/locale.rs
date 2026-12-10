//! BCP 47 and POSIX locale parsing backed by generated CLDR locale data.

use crate::locales::{self, LocaleData};

/// The normalized locale used by the built-in formatters.
#[derive(Clone, Copy)]
pub struct Locale {
    language: &'static str,
    script: Option<&'static str>,
    region: Option<&'static str>,
    data: &'static LocaleData,
}

impl std::fmt::Debug for Locale {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Locale")
            .field("language", &self.language)
            .field("script", &self.script)
            .field("region", &self.region)
            .finish()
    }
}

impl PartialEq for Locale {
    fn eq(&self, other: &Self) -> bool {
        (self.language, self.script, self.region) == (other.language, other.script, other.region)
    }
}

impl Eq for Locale {}

/// Locale-specific numeric and currency punctuation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NumberSymbols {
    /// Decimal separator.
    pub decimal: char,
    /// Grouping separator.
    pub grouping: char,
    /// Locale's minus sign.
    pub minus_sign: &'static str,
    /// Locale's percent sign.
    pub percent_sign: &'static str,
    /// Minimum number of digits in the final group before grouping is used.
    pub min_grouping_digits: usize,
    /// Whether a currency symbol follows its amount.
    pub currency_suffix: bool,
    /// Whether a whitespace literal separates a currency symbol and amount.
    pub currency_space: bool,
}

impl Locale {
    /// Parses common BCP 47 tags and POSIX locale names (`de_DE.UTF-8` included).
    ///
    /// Supported subtags are matched case-insensitively without allocating. Unsupported
    /// languages use English data; `no` aliases Norwegian Bokmål (`nb`).
    pub fn parse(input: &str) -> Self {
        let base = input.split(['.', '@']).next().unwrap_or("");
        let mut parts = base.split(['-', '_']).filter(|part| !part.is_empty());
        let language = parts
            .next()
            .and_then(locales::canonical_language)
            .unwrap_or("en");
        let mut script = None;
        let mut region = None;
        for part in parts {
            if part.len() == 1 && part.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
                break;
            }
            if script.is_none()
                && part.len() == 4
                && part.bytes().all(|byte| byte.is_ascii_alphabetic())
            {
                script = locales::canonical_script(part);
            } else if region.is_none()
                && (part.len() == 2 && part.bytes().all(|byte| byte.is_ascii_alphabetic())
                    || part.len() == 3 && part.bytes().all(|byte| byte.is_ascii_digit()))
            {
                region = locales::canonical_region(part);
            }
        }
        let data = locales::lookup(language, script, region);
        Self {
            language,
            script,
            region,
            data,
        }
    }

    /// The English locale.
    pub fn english() -> Self {
        Self::parse("en")
    }

    /// The normalized language subtag.
    pub fn language(&self) -> &str {
        self.language
    }

    /// The normalized script subtag, when supported.
    pub fn script(&self) -> Option<&str> {
        self.script
    }

    /// The normalized region subtag, when supported.
    pub fn region(&self) -> Option<&str> {
        self.region
    }

    /// Returns the normalized BCP 47 spelling.
    pub fn tag(&self) -> String {
        let mut tag = String::with_capacity(
            2 + self.script.map_or(0, str::len) + self.region.map_or(0, str::len) + 2,
        );
        tag.push_str(self.language);
        if let Some(script) = self.script {
            tag.push('-');
            tag.push_str(script);
        }
        if let Some(region) = self.region {
            tag.push('-');
            tag.push_str(region);
        }
        tag
    }

    /// Selects number punctuation and currency placement.
    pub fn number_symbols(&self) -> NumberSymbols {
        let data = self.data.number;
        let pattern = data.currency_positive;
        let mut number_at = None;
        let mut currency_at = None;
        for (index, _) in pattern.match_indices('{') {
            let rest = &pattern[index..];
            if number_at.is_none() && rest.starts_with("{number}") {
                number_at = Some(index);
            } else if currency_at.is_none() && rest.starts_with("{currency}") {
                currency_at = Some(index);
            }
        }
        let number_at = number_at.unwrap_or(0);
        let currency_at = currency_at.unwrap_or(pattern.len());
        let suffix = number_at < currency_at;
        let number_end = number_at + "{number}".len();
        let currency_end = currency_at + "{currency}".len();
        let (between_start, between_end) = if suffix {
            (number_end, currency_at)
        } else {
            (currency_end, number_at)
        };
        let currency_space = pattern
            .get(between_start..between_end)
            .is_some_and(|between| between.chars().any(char::is_whitespace));
        NumberSymbols {
            decimal: data.decimal,
            grouping: data.grouping,
            minus_sign: data.minus,
            percent_sign: data.percent_sign,
            min_grouping_digits: data.min_grouping_digits.into(),
            currency_suffix: suffix,
            currency_space,
        }
    }

    /// Localized full month name (month is 1-based); unknown indices return an empty string.
    pub fn month_name(&self, month: usize) -> &'static str {
        month
            .checked_sub(1)
            .and_then(|index| self.data.date.months_format_wide.get(index))
            .unwrap_or("")
    }

    /// Localized full weekday name; index 0 is Sunday.
    pub fn weekday_name(&self, weekday: usize) -> &'static str {
        self.data.date.weekdays_wide.get(weekday).unwrap_or("")
    }

    pub(crate) fn data(&self) -> &'static LocaleData {
        self.data
    }
}

impl Default for Locale {
    fn default() -> Self {
        Self::english()
    }
}

/// The languages compiled into this build (cargo features `lang-*`). English is always present;
/// a locale of any other language falls back to English data.
pub fn compiled_languages() -> impl Iterator<Item = &'static str> {
    crate::locales::languages()
}
