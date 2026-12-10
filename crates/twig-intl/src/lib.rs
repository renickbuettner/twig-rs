//! Optional, dependency-free locale-aware filters and functions for `twig-rs`.
#![warn(missing_docs)]
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

pub mod datetime;
pub mod locale;
mod locales;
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
            move |call, args| {
                let locale = locale_arg(&args[6], &default_locale);
                let timezone = timezone_arg(&args[4]).map_err(|message| call.error(message))?;
                let calendar = calendar_arg(&args[5]).map_err(|message| call.error(message))?;
                let configured_timezone = default_timezone(call);
                let input_timezone = source_timezone(call);
                let now = date_now(call);
                let context = datetime::FormatContext {
                    timezone,
                    calendar,
                    locale: Some(locale),
                    default_timezone: configured_timezone,
                    input_timezone,
                    now,
                };
                datetime::format_datetime(
                    &args[0],
                    text(&args[1], "medium"),
                    text(&args[2], "medium"),
                    text(&args[3], ""),
                    context,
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
            move |call, args| {
                let locale = locale_arg(&args[5], &default_locale);
                let timezone = timezone_arg(&args[3]).map_err(|message| call.error(message))?;
                let calendar = calendar_arg(&args[4]).map_err(|message| call.error(message))?;
                let configured_timezone = default_timezone(call);
                let input_timezone = source_timezone(call);
                let now = date_now(call);
                let context = datetime::FormatContext {
                    timezone,
                    calendar,
                    locale: Some(locale),
                    default_timezone: configured_timezone,
                    input_timezone,
                    now,
                };
                datetime::format_date(
                    &args[0],
                    text(&args[1], "medium"),
                    text(&args[2], ""),
                    context,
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
            move |call, args| {
                let locale = locale_arg(&args[5], &default_locale);
                let timezone = timezone_arg(&args[3]).map_err(|message| call.error(message))?;
                let calendar = calendar_arg(&args[4]).map_err(|message| call.error(message))?;
                let configured_timezone = default_timezone(call);
                let input_timezone = source_timezone(call);
                let now = date_now(call);
                let context = datetime::FormatContext {
                    timezone,
                    calendar,
                    locale: Some(locale),
                    default_timezone: configured_timezone,
                    input_timezone,
                    now,
                };
                datetime::format_time(
                    &args[0],
                    text(&args[1], "medium"),
                    text(&args[2], ""),
                    context,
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

fn timezone_arg(value: &Value) -> Result<datetime::Timezone<'_>, String> {
    match value {
        Value::Null => Ok(datetime::Timezone::Default),
        Value::Bool(false) => Ok(datetime::Timezone::Keep),
        Value::Str(name) => Ok(datetime::Timezone::Named(name)),
        Value::Markup(name) => Ok(datetime::Timezone::Named(name.content())),
        _ => Err("The timezone must be null, false, or a time zone name.".to_owned()),
    }
}

fn calendar_arg(value: &Value) -> Result<&str, String> {
    match value {
        Value::Null => Ok("gregorian"),
        Value::Str(value) => Ok(value),
        Value::Markup(value) => Ok(value.content()),
        _ => Err("The calendar must be a string or null.".to_owned()),
    }
}

fn default_timezone<'a>(call: &'a Call<'_, '_>) -> &'a str {
    let config = call.interp.environment().core_config();
    config
        .timezone
        .as_deref()
        .unwrap_or(&config.default_timezone)
}

fn source_timezone<'a>(call: &'a Call<'_, '_>) -> &'a str {
    &call.interp.environment().core_config().default_timezone
}

fn date_now(call: &Call<'_, '_>) -> (i64, i64) {
    let clock = &call.interp.environment().core_config().clock;
    clock()
}
