//! Optional, dependency-free locale-aware filters and functions for `twig-rs`.
#![warn(missing_docs)]
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

pub mod datetime;
pub mod locale;
pub mod names;
pub mod number;

use twig_rs::env::{Extension, Filter, Function};
use twig_rs::runtime::{Call, Natives, Params};
use twig_rs::value::Value;

/// Registers localized number, date, and display-name operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntlExtension {
    default_locale: String,
}

impl IntlExtension {
    /// Creates an extension using English as its default locale.
    pub fn new() -> Self {
        Self {
            default_locale: "en".to_owned(),
        }
    }

    /// Selects the locale used when a filter's `locale` argument is null or omitted.
    pub fn with_default_locale(mut self, locale: impl Into<String>) -> Self {
        self.default_locale = locale.into();
        self
    }
}

impl Default for IntlExtension {
    fn default() -> Self {
        Self::new()
    }
}

impl Extension for IntlExtension {
    fn name(&self) -> &str {
        "intl"
    }

    fn filters(&self) -> Vec<Filter> {
        [
            "format_number",
            "format_currency",
            "format_datetime",
            "format_date",
            "format_time",
            "country_name",
            "language_name",
            "currency_name",
            "currency_symbol",
            "locale_name",
            "timezone_name",
        ]
        .into_iter()
        .map(Filter::new)
        .collect()
    }

    fn functions(&self) -> Vec<Function> {
        vec![Function::new("country_timezones")]
    }

    fn register_natives(&self, natives: &mut Natives) {
        let default_locale = self.default_locale.clone();
        natives.filter(
            "format_number",
            Params::new()
                .req("number")
                .opt("attrs", Value::Null)
                .opt("style", "decimal")
                .opt("type", "default")
                .opt("locale", Value::Null),
            move |_, a| {
                let locale = locale_arg(&a[4], &default_locale);
                Ok(Value::from(number::format_number(
                    number::numeric(&a[0]),
                    a[1].as_array(),
                    text(&a[2], "decimal"),
                    text(&a[3], "default"),
                    Some(locale),
                )))
            },
        );

        let default_locale = self.default_locale.clone();
        natives.filter(
            "format_currency",
            Params::new()
                .req("amount")
                .req("currency")
                .opt("attrs", Value::Null)
                .opt("locale", Value::Null),
            move |_, a| {
                let locale = locale_arg(&a[3], &default_locale);
                Ok(Value::from(number::format_currency(
                    number::numeric(&a[0]),
                    text(&a[1], "USD"),
                    a[2].as_array(),
                    Some(locale),
                )))
            },
        );

        let default_locale = self.default_locale.clone();
        natives.filter(
            "format_datetime",
            Params::new()
                .req("date")
                .opt("dateFormat", "medium")
                .opt("timeFormat", "medium")
                .opt("pattern", "")
                .opt("timezone", Value::Null)
                .opt("calendar", "gregorian")
                .opt("locale", Value::Null),
            move |call, a| {
                let locale = locale_arg(&a[6], &default_locale);
                let configured_timezone = default_timezone(call);
                datetime::format_datetime(
                    &a[0],
                    text(&a[1], "medium"),
                    text(&a[2], "medium"),
                    text(&a[3], ""),
                    optional_text(&a[4]),
                    Some(locale),
                    &configured_timezone,
                )
                .map(Value::from)
                .map_err(|message| call.error(message))
            },
        );

        let default_locale = self.default_locale.clone();
        natives.filter(
            "format_date",
            Params::new()
                .req("date")
                .opt("dateFormat", "medium")
                .opt("pattern", "")
                .opt("timezone", Value::Null)
                .opt("calendar", "gregorian")
                .opt("locale", Value::Null),
            move |call, a| {
                let locale = locale_arg(&a[5], &default_locale);
                let configured_timezone = default_timezone(call);
                datetime::format_date(
                    &a[0],
                    text(&a[1], "medium"),
                    text(&a[2], ""),
                    optional_text(&a[3]),
                    Some(locale),
                    &configured_timezone,
                )
                .map(Value::from)
                .map_err(|message| call.error(message))
            },
        );

        let default_locale = self.default_locale.clone();
        natives.filter(
            "format_time",
            Params::new()
                .req("date")
                .opt("timeFormat", "medium")
                .opt("pattern", "")
                .opt("timezone", Value::Null)
                .opt("calendar", "gregorian")
                .opt("locale", Value::Null),
            move |call, a| {
                let locale = locale_arg(&a[5], &default_locale);
                let configured_timezone = default_timezone(call);
                datetime::format_time(
                    &a[0],
                    text(&a[1], "medium"),
                    text(&a[2], ""),
                    optional_text(&a[3]),
                    Some(locale),
                    &configured_timezone,
                )
                .map(Value::from)
                .map_err(|message| call.error(message))
            },
        );

        macro_rules! localized_filter {
            ($name:literal, $function:path) => {{
                let default_locale = self.default_locale.clone();
                natives.filter(
                    $name,
                    Params::new().req("code").opt("locale", Value::Null),
                    move |_, a| {
                        let locale = locale_arg(&a[1], &default_locale);
                        Ok(Value::from($function(a[0].as_str().unwrap_or(""), &locale)))
                    },
                );
            }};
        }
        localized_filter!("country_name", names::country_name);
        localized_filter!("language_name", names::language_name);
        localized_filter!("currency_name", names::currency_name);
        localized_filter!("currency_symbol", names::currency_symbol);
        localized_filter!("locale_name", names::locale_name);
        localized_filter!("timezone_name", names::timezone_name);

        natives.function("country_timezones", Params::new().req("country"), |_, a| {
            Ok(names::country_timezones(a[0].as_str().unwrap_or("")))
        });
    }
}

fn text<'a>(value: &'a Value, fallback: &'a str) -> &'a str {
    value
        .as_str()
        .filter(|value| !value.is_empty())
        .unwrap_or(fallback)
}

fn optional_text(value: &Value) -> Option<&str> {
    if value.is_null() {
        None
    } else {
        value.as_str()
    }
}

fn locale_arg<'a>(value: &'a Value, default: &'a str) -> &'a str {
    if value.is_null() {
        default
    } else {
        text(value, default)
    }
}
fn default_timezone(call: &Call<'_, '_>) -> String {
    let config = call.interp.environment().core_config();
    config
        .timezone
        .clone()
        .unwrap_or_else(|| config.default_timezone.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use twig_rs::loader::ArrayLoader;
    use twig_rs::{Array, Environment};

    fn render(locale: &str, template: &str) -> String {
        let mut env = Environment::new();
        env.set_loader(ArrayLoader::with_templates([("test.twig", template)]));
        env.add_extension(IntlExtension::new().with_default_locale(locale))
            .unwrap();
        env.render("test.twig", Array::new()).unwrap()
    }

    #[test]
    fn renders_all_intl_operations_in_english_german_and_french() {
        let template = "{{ 1234.5|format_number }}|{{ 1234.5|format_currency('EUR') }}|{{ '2024-03-05 15:06:07'|format_datetime('long', 'medium') }}|{{ '2024-03-05 15:06:07'|format_date('long') }}|{{ '2024-03-05 15:06:07'|format_time('medium') }}|{{ 'DE'|country_name }}|{{ 'de'|language_name }}|{{ 'EUR'|currency_name }}|{{ 'USD'|currency_symbol }}|{{ 'en-US'|locale_name }}|{{ 'Europe/Paris'|timezone_name }}|{{ country_timezones('US')|length }}";
        for (
            locale,
            number,
            currency,
            country,
            datetime,
            date,
            time,
            language,
            currency_name,
            locale_name,
            timezone,
        ) in [
            (
                "en",
                "1,234.5",
                "€1,234.50",
                "Germany",
                "March 5, 2024 at 3:06:07 PM",
                "March 5, 2024",
                "3:06:07 PM",
                "German",
                "Euro",
                "English (United States)",
                "Central European Time",
            ),
            (
                "de-DE",
                "1.234,5",
                "1.234,50 €",
                "Deutschland",
                "5. März 2024 um 15:06:07",
                "5. März 2024",
                "15:06:07",
                "Deutsch",
                "Euro",
                "Englisch (Vereinigte Staaten)",
                "Mitteleuropäische Zeit",
            ),
            (
                "fr-FR",
                "1 234,5",
                "1 234,50 €",
                "Allemagne",
                "5 mars 2024 à 15:06:07",
                "5 mars 2024",
                "15:06:07",
                "allemand",
                "euro",
                "anglais (États-Unis)",
                "heure d’Europe centrale",
            ),
        ] {
            let result = render(locale, template);
            for expected in [
                number,
                currency,
                country,
                datetime,
                date,
                time,
                language,
                currency_name,
                "$",
                locale_name,
                timezone,
                "5",
            ] {
                assert!(
                    result.contains(expected),
                    "{locale}: missing {expected:?} in {result:?}"
                );
            }
        }
    }

    #[test]
    fn supports_custom_number_attributes_and_date_patterns() {
        assert_eq!(
            render("en", "{{ 12.5|format_number({'fraction_digit': 2}) }}"),
            "12.50"
        );
        assert_eq!(
            render(
                "en",
                "{{ '2024-03-05 15:06:07'|format_date('none', 'yyyy-MM-dd') }}"
            ),
            "2024-03-05"
        );
    }
    #[test]
    fn supports_percent_scientific_grouping_and_fraction_bounds() {
        assert_eq!(
            render("en", "{{ 0.254|format_number({}, 'percent') }}"),
            "25%"
        );
        assert_eq!(
            render("de", "{{ 1234|format_number({}, 'scientific') }}"),
            "1,234e3"
        );
        assert_eq!(
            render("de", "{{ 1234.5|format_number({'grouping_used': false}) }}"),
            "1234,5"
        );
        assert_eq!(
            render("en", "{{ 1.2|format_number({'min_fraction_digit': 2}) }}"),
            "1.20"
        );
        assert_eq!(
            render("en", "{{ 1.234|format_number({'max_fraction_digit': 1}) }}"),
            "1.2"
        );
    }
}
