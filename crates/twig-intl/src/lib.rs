//! Optional, dependency-free locale-aware filters and functions for `twig-rs`.
#![warn(missing_docs)]
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

#[cfg(feature = "datetime")]
pub mod datetime;
#[cfg(feature = "datetime")]
mod datetime_filters;
pub mod locale;
mod locales;
pub mod names;
pub mod number;

use twig_rs::env::{Extension, Filter, Function};
use twig_rs::runtime::{Natives, Params};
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
            move |call, args| {
                let locale = locale_arg(&args[4], &default_locale);
                number::format_number(
                    &args[0],
                    args[1].as_array(),
                    text(&args[2], "decimal"),
                    text(&args[3], "default"),
                    Some(locale),
                )
                .map(Value::from)
                .map_err(|message| call.error(message))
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
            move |call, args| {
                let locale = locale_arg(&args[3], &default_locale);
                number::format_currency(
                    &args[0],
                    text(&args[1], "USD"),
                    args[2].as_array(),
                    Some(locale),
                )
                .map(Value::from)
                .map_err(|message| call.error(message))
            },
        );

        #[cfg(feature = "datetime")]
        datetime_filters::register(natives, &self.default_locale);
        #[cfg(not(feature = "datetime"))]
        register_datetime_hints(natives);

        macro_rules! localized_filter {
            ($name:literal, $function:path) => {{
                let default_locale = self.default_locale.clone();
                natives.filter(
                    $name,
                    Params::new().req("code").opt("locale", Value::Null),
                    move |_, args| {
                        let locale = locale_arg(&args[1], &default_locale);
                        Ok(Value::from($function(
                            args[0].as_str().unwrap_or(""),
                            locale,
                        )))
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

        natives.function(
            "country_timezones",
            Params::new().req("country"),
            |_, args| Ok(names::country_timezones(args[0].as_str().unwrap_or(""))),
        );
    }
}

fn text<'a>(value: &'a Value, fallback: &'a str) -> &'a str {
    value
        .as_str()
        .filter(|value| !value.is_empty())
        .unwrap_or(fallback)
}

fn locale_arg<'a>(value: &'a Value, default: &'a str) -> &'a str {
    if value.is_null() {
        default
    } else {
        text(value, default)
    }
}

/// The parameters of `format_datetime`, `format_date` and `format_time`: the same list whether
/// the filter is compiled in or only declared.
fn date_filter_params(name: &str) -> Params {
    let mut params = Params::new().req("date");
    if name != "format_time" {
        params = params.opt("dateFormat", "medium");
    }
    if name != "format_date" {
        params = params.opt("timeFormat", "medium");
    }
    params
        .opt("pattern", "")
        .opt("timezone", Value::Null)
        .opt("calendar", "gregorian")
        .opt("locale", Value::Null)
}

/// Without the `datetime` feature the date filters stay declared, so a template that uses one
/// is told which feature it needs instead of meeting an unknown filter.
#[cfg(not(feature = "datetime"))]
fn register_datetime_hints(natives: &mut Natives) {
    for name in ["format_datetime", "format_date", "format_time"] {
        natives.filter(name, date_filter_params(name), move |call, _| {
            Err(call.error(format!(
                "filter \"{name}\" requires the \"datetime\" Cargo feature of twig-intl"
            )))
        });
    }
}
