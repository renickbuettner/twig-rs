//! The `format_datetime`, `format_date` and `format_time` filters (feature `datetime`).

use crate::datetime::{self, FormatContext, Timezone};
use crate::{date_filter_params, locale_arg, text};
use twig_rs::Error;
use twig_rs::runtime::{Call, Natives};
use twig_rs::value::Value;

/// Registers the three date filters with `default_locale` as their fallback locale.
pub(crate) fn register(natives: &mut Natives, default_locale: &str) {
    let locale = default_locale.to_owned();
    natives.filter(
        "format_datetime",
        date_filter_params("format_datetime"),
        move |call, args| {
            let context = format_context(call, &args[4], &args[5], &args[6], &locale)?;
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

    let locale = default_locale.to_owned();
    natives.filter(
        "format_date",
        date_filter_params("format_date"),
        move |call, args| {
            let context = format_context(call, &args[3], &args[4], &args[5], &locale)?;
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

    let locale = default_locale.to_owned();
    natives.filter(
        "format_time",
        date_filter_params("format_time"),
        move |call, args| {
            let context = format_context(call, &args[3], &args[4], &args[5], &locale)?;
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
}

/// What the three filters share: the requested zone and calendar, the locale, and the
/// environment's zones and clock.
fn format_context<'a>(
    call: &'a Call<'_, '_>,
    timezone: &'a Value,
    calendar: &'a Value,
    locale: &'a Value,
    default_locale: &'a str,
) -> Result<FormatContext<'a>, Error> {
    let config = call.interp.environment().core_config();
    Ok(FormatContext {
        timezone: timezone_arg(timezone).map_err(|message| call.error(message))?,
        calendar: calendar_arg(calendar).map_err(|message| call.error(message))?,
        locale: Some(locale_arg(locale, default_locale)),
        default_timezone: config
            .timezone
            .as_deref()
            .unwrap_or(&config.default_timezone),
        input_timezone: &config.default_timezone,
        now: (config.clock)(),
    })
}

fn timezone_arg(value: &Value) -> Result<Timezone<'_>, String> {
    match value {
        Value::Null => Ok(Timezone::Default),
        Value::Bool(false) => Ok(Timezone::Keep),
        Value::Str(name) => Ok(Timezone::Named(name)),
        Value::Markup(name) => Ok(Timezone::Named(name.content())),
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
