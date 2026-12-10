//! Localized date and time formatting using `twig-rs` date values and generated CLDR data.

use crate::locale::Locale;
use crate::locales;
use std::fmt::Write as FmtWrite;
use twig_rs::ext::core::date::{DateTimeValue, Zone};
use twig_rs::value::Value;

#[derive(Clone, Copy)]
pub(crate) enum Timezone<'a> {
    Default,
    Keep,
    Named(&'a str),
}

enum ResolvedTimezone {
    Default,
    Keep,
    Named(Zone),
}

impl ResolvedTimezone {
    fn zone(self, default_zone: Zone, utc_when_kept: bool) -> Zone {
        match (self, utc_when_kept) {
            (Self::Default, _) | (Self::Keep, false) => default_zone,
            (Self::Keep, true) => Zone::utc(),
            (Self::Named(zone), _) => zone,
        }
    }

    fn date(self, timestamp: i64, micro: i64, default_zone: Zone, utc: bool) -> DateTimeValue {
        DateTimeValue::new(timestamp, micro, self.zone(default_zone, utc), false)
    }
}

pub(crate) struct FormatContext<'a> {
    pub(crate) timezone: Timezone<'a>,
    pub(crate) calendar: &'a str,
    pub(crate) locale: Option<&'a str>,
    pub(crate) default_timezone: &'a str,
    pub(crate) input_timezone: &'a str,
    pub(crate) now: (i64, i64),
}

fn parse_date(
    value: &Value,
    timezone: Timezone<'_>,
    default_timezone: &str,
    input_timezone: &str,
    now: (i64, i64),
) -> Result<DateTimeValue, String> {
    let default_zone = Zone::parse(default_timezone)?;
    let timezone = match timezone {
        Timezone::Default => ResolvedTimezone::Default,
        Timezone::Keep => ResolvedTimezone::Keep,
        Timezone::Named(name) => ResolvedTimezone::Named(Zone::parse(name)?),
    };
    if let Value::Object(object) = value
        && let Some(date) = object.as_any().downcast_ref::<DateTimeValue>()
    {
        return match timezone {
            ResolvedTimezone::Default => Ok(date.with_zone(default_zone)),
            ResolvedTimezone::Keep => Ok(date.clone()),
            ResolvedTimezone::Named(zone) => Ok(date.with_zone(zone)),
        };
    }
    match value {
        Value::Int(timestamp) => return Ok(timezone.date(*timestamp, 0, default_zone, true)),
        Value::Float(timestamp) if timestamp.is_finite() => {
            return Ok(timezone.date(*timestamp as i64, 0, default_zone, true));
        }
        Value::Null => return Ok(timezone.date(now.0, now.1, default_zone, false)),
        Value::Array(_) => return Err(
            "DateTime::__construct(): Argument #1 ($datetime) must be of type string, array given"
                .to_owned(),
        ),
        Value::Str(_) | Value::Markup(_) => {}
        _ => return Err(format!("Cannot format a {} as a date", value.type_name())),
    }
    let text = value.as_str().unwrap_or("");
    if text == "now" {
        return Ok(timezone.date(now.0, now.1, default_zone, false));
    }
    if let Some(timestamp) = timestamp_string(text) {
        return Ok(timezone.date(timestamp, 0, default_zone, true));
    }
    let source_zone = Zone::parse(input_timezone)?;
    let parsed = DateTimeValue::from_input(text, &source_zone, now, false)?;
    match timezone {
        ResolvedTimezone::Default => Ok(parsed.with_zone(default_zone)),
        ResolvedTimezone::Keep => Ok(parsed),
        ResolvedTimezone::Named(zone) => Ok(parsed.with_zone(zone)),
    }
}

fn timestamp_string(value: &str) -> Option<i64> {
    let digits = value.strip_prefix('-').unwrap_or(value);
    (!digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| value.parse::<i64>().ok())
        .flatten()
}

fn style_pattern(style: &str, locale: &Locale, date: bool) -> Result<&'static str, String> {
    if !matches!(style, "none" | "short" | "medium" | "long" | "full") {
        let kind = if date { "date" } else { "time" };
        if style.starts_with("relative_") {
            return Err(format!(
                "The \"{style}\" {kind} format is not supported by twig-intl."
            ));
        }
        let known = "\"none\", \"short\", \"medium\", \"long\", \"full\"";
        return Err(format!(
            "The {kind} format \"{style}\" does not exist, known formats are: {known}."
        ));
    }
    if style == "none" {
        return Ok("");
    }
    let index = match style {
        "short" => 0,
        "medium" => 1,
        "long" => 2,
        _ => 3,
    };
    Ok(if date {
        locale.data().date.date_patterns[index]
    } else {
        locale.data().date.time_patterns[index]
    })
}

fn append_number(out: &mut String, number: i64, count: usize) {
    if count > 1 {
        let _ = write!(out, "{number:0width$}", width = count);
    } else {
        let _ = write!(out, "{number}");
    }
}

fn month_name(locale: &Locale, month: usize, standalone: bool, width: usize) -> &'static str {
    let date = &locale.data().date;
    let names = match (standalone, width) {
        (false, 3) => date.months_format_abbreviated,
        (false, _) => date.months_format_wide,
        (true, 3) => date.months_standalone_abbreviated,
        (true, _) => date.months_standalone_wide,
    };
    names.get(month.saturating_sub(1)).unwrap_or("")
}

fn weekday_name(locale: &Locale, weekday: usize, _standalone: bool, width: usize) -> &'static str {
    let names = if width <= 3 {
        locale.data().date.weekdays_abbreviated
    } else {
        locale.data().date.weekdays_wide
    };
    names.get(weekday % 7).unwrap_or("")
}

fn write_narrow(out: &mut String, value: &str) {
    out.extend(value.chars().next());
}

fn write_gmt_pattern(out: &mut String, pattern: &str, offset: i64) {
    let absolute = offset.unsigned_abs();
    let hour = absolute / 3600;
    let minute = absolute % 3600 / 60;
    let mut rest = pattern;
    while !rest.is_empty() {
        if let Some(tail) = rest.strip_prefix("{hour}") {
            let _ = write!(out, "{hour:02}");
            rest = tail;
        } else if let Some(tail) = rest.strip_prefix("{minute}") {
            let _ = write!(out, "{minute:02}");
            rest = tail;
        } else {
            let next = rest.find('{').unwrap_or(rest.len());
            out.push_str(&rest[..next]);
            rest = &rest[next..];
        }
    }
}

fn write_gmt_offset(out: &mut String, offset: i64, locale: &Locale) {
    if offset == 0 {
        out.push_str(locale.data().names.gmt_zero);
    } else {
        let pattern = if offset < 0 {
            locale.data().names.gmt_negative
        } else {
            locale.data().names.gmt_positive
        };
        write_gmt_pattern(out, pattern, offset);
    }
}

fn write_zone_name(out: &mut String, count: usize, date: &DateTimeValue, locale: &Locale) {
    let zone = date.zone();
    let info = zone.info_at(date.timestamp());
    if count < 4 {
        out.push_str(&info.abbreviation);
        return;
    }
    if zone.name().eq_ignore_ascii_case("UTC") || zone.name().eq_ignore_ascii_case("Etc/UTC") {
        out.push_str(locale.data().names.utc_name);
        return;
    }
    if let Some(label) = locales::timezone_name(locale.data(), zone.name()) {
        out.push_str(label);
        if let Some(location) = zone.name().rsplit('/').next()
            && location != zone.name()
            && !zone.name().starts_with("Etc/")
        {
            out.push_str(" (");
            for character in location.chars() {
                out.push(if character == '_' { ' ' } else { character });
            }
            out.push(')');
        }
    } else {
        if info.offset == 0 {
            out.push_str(locale.data().names.utc_name);
        } else {
            write_gmt_offset(out, info.offset, locale);
        }
    }
}

fn write_rfc_offset(out: &mut String, offset: i64, count: usize) {
    let sign = if offset < 0 { '-' } else { '+' };
    let absolute = offset.unsigned_abs();
    let hours = absolute / 3600;
    let minutes = absolute % 3600 / 60;
    if count == 5 {
        let _ = write!(out, "{sign}{hours:02}:{minutes:02}");
    } else {
        let _ = write!(out, "{sign}{hours:02}{minutes:02}");
    }
}

fn write_token(
    value: char,
    count: usize,
    date: &DateTimeValue,
    locale: &Locale,
    out: &mut String,
) -> Result<(), String> {
    let local = date.local();
    let weekday = local.weekday() as usize;
    match value {
        'y' => {
            if count == 2 {
                let _ = write!(out, "{:02}", local.year.rem_euclid(100));
            } else if count > 2 {
                let _ = write!(out, "{:0width$}", local.year, width = count);
            } else {
                let _ = write!(out, "{}", local.year);
            }
        }
        'M' | 'L' => match count {
            1 => append_number(out, local.month, 1),
            2 => append_number(out, local.month, 2),
            3 | 4 => out.push_str(month_name(
                locale,
                local.month as usize,
                value == 'L',
                count,
            )),
            _ => write_narrow(
                out,
                month_name(locale, local.month as usize, value == 'L', 4),
            ),
        },
        'd' => append_number(out, local.day, count),
        'E' => {
            if count >= 5 {
                write_narrow(out, weekday_name(locale, weekday, false, 4));
            } else {
                out.push_str(weekday_name(locale, weekday, false, count));
            }
        }
        'c' => match count {
            1 | 2 => {
                let first = usize::from(locale.data().date.first_weekday);
                let local_weekday = (weekday + 7 - first) % 7 + 1;
                append_number(out, local_weekday as i64, count);
            }
            3 | 4 => out.push_str(weekday_name(locale, weekday, true, count)),
            _ => write_narrow(out, weekday_name(locale, weekday, true, 4)),
        },
        'H' => append_number(out, local.hour, count),
        'h' => append_number(out, (local.hour + 11) % 12 + 1, count),
        'K' => append_number(out, local.hour % 12, count),
        'k' => append_number(out, local.hour % 24 + 1, count),
        'm' => append_number(out, local.minute, count),
        's' => append_number(out, local.second, count),
        'a' => out.push_str(if local.hour < 12 {
            locale.data().date.am
        } else {
            locale.data().date.pm
        }),
        'B' => out.push_str(if local.hour < 12 {
            locale.data().date.flexible_am
        } else {
            locale.data().date.flexible_pm
        }),
        'z' => write_zone_name(out, count, date, locale),
        'Z' => {
            let offset = date.zone().info_at(date.timestamp()).offset;
            if count == 4 {
                write_gmt_offset(out, offset, locale);
            } else {
                write_rfc_offset(out, offset, count);
            }
        }
        _ => return Err(format!("Unsupported date pattern letter \"{value}\".")),
    }
    Ok(())
}

fn render_pattern(
    pattern: &str,
    date: &DateTimeValue,
    locale: &Locale,
    out: &mut String,
) -> Result<(), String> {
    let mut chars = pattern.chars().peekable();
    let mut quoted = false;
    while let Some(character) = chars.next() {
        if character == '\'' {
            if chars.peek() == Some(&'\'') {
                chars.next();
                out.push('\'');
            } else {
                quoted = !quoted;
            }
        } else if !quoted && character.is_ascii_alphabetic() {
            let mut count = 1;
            while chars.peek() == Some(&character) {
                chars.next();
                count += 1;
            }
            write_token(character, count, date, locale, out)?;
        } else {
            out.push(character);
        }
    }
    Ok(())
}

fn render_datetime_pattern(
    pattern: &str,
    date_pattern: &str,
    time_pattern: &str,
    date: &DateTimeValue,
    locale: &Locale,
    out: &mut String,
) -> Result<(), String> {
    if date_pattern.is_empty() {
        return render_pattern(time_pattern, date, locale, out);
    }
    if time_pattern.is_empty() {
        return render_pattern(date_pattern, date, locale, out);
    }
    let mut rest = pattern;
    while !rest.is_empty() {
        if let Some(tail) = rest.strip_prefix("{date}") {
            render_pattern(date_pattern, date, locale, out)?;
            rest = tail;
        } else if let Some(tail) = rest.strip_prefix("{time}") {
            render_pattern(time_pattern, date, locale, out)?;
            rest = tail;
        } else {
            let next = rest.find('{').unwrap_or(rest.len());
            if next == 0 {
                out.push(rest.chars().next().unwrap_or('{'));
                rest = &rest[1..];
            } else {
                out.push_str(&rest[..next]);
                rest = &rest[next..];
            }
        }
    }
    Ok(())
}

fn validate_calendar(calendar: &str) -> Result<(), String> {
    if calendar == "gregorian" {
        Ok(())
    } else {
        Err(format!(
            "The calendar \"{calendar}\" is not supported by twig-intl; only \"gregorian\" is supported."
        ))
    }
}

/// Formats a template date with locale date and time styles, optionally using an ICU pattern.
pub(crate) fn format_datetime(
    value: &Value,
    date_format: &str,
    time_format: &str,
    pattern: &str,
    context: FormatContext<'_>,
) -> Result<String, String> {
    let FormatContext {
        timezone,
        calendar,
        locale,
        default_timezone,
        input_timezone,
        now,
    } = context;
    validate_calendar(calendar)?;
    let locale = Locale::parse(locale.unwrap_or("en"));
    let date_pattern = style_pattern(date_format, &locale, true)?;
    let time_pattern = style_pattern(time_format, &locale, false)?;
    let date = parse_date(value, timezone, default_timezone, input_timezone, now)?;
    let out = if pattern.is_empty() {
        let index = match date_format {
            "short" => 0,
            "medium" => 1,
            "long" => 2,
            "full" => 3,
            _ => 1,
        };
        let datetime_pattern = locale.data().date.datetime_patterns[index];
        let capacity = datetime_pattern
            .len()
            .saturating_add(date_pattern.len())
            .saturating_add(time_pattern.len())
            .saturating_add(64);
        let mut out = String::with_capacity(capacity);
        render_datetime_pattern(
            datetime_pattern,
            date_pattern,
            time_pattern,
            &date,
            &locale,
            &mut out,
        )?;
        out
    } else {
        let mut out = String::with_capacity(pattern.len().saturating_add(64));
        render_pattern(pattern, &date, &locale, &mut out)?;
        out
    };
    Ok(out)
}

/// Formats the date component of a template date.
pub(crate) fn format_date(
    value: &Value,
    date_format: &str,
    pattern: &str,
    context: FormatContext<'_>,
) -> Result<String, String> {
    let FormatContext {
        timezone,
        calendar,
        locale,
        default_timezone,
        input_timezone,
        now,
    } = context;
    validate_calendar(calendar)?;
    let locale = Locale::parse(locale.unwrap_or("en"));
    let style = style_pattern(date_format, &locale, true)?;
    let date = parse_date(value, timezone, default_timezone, input_timezone, now)?;
    let pattern = if pattern.is_empty() { style } else { pattern };
    let mut out = String::with_capacity(pattern.len().saturating_add(64));
    render_pattern(pattern, &date, &locale, &mut out)?;
    Ok(out)
}

/// Formats the time component of a template date.
pub(crate) fn format_time(
    value: &Value,
    time_format: &str,
    pattern: &str,
    context: FormatContext<'_>,
) -> Result<String, String> {
    let FormatContext {
        timezone,
        calendar,
        locale,
        default_timezone,
        input_timezone,
        now,
    } = context;
    validate_calendar(calendar)?;
    let locale = Locale::parse(locale.unwrap_or("en"));
    let style = style_pattern(time_format, &locale, false)?;
    let date = parse_date(value, timezone, default_timezone, input_timezone, now)?;
    let pattern = if pattern.is_empty() { style } else { pattern };
    let mut out = String::with_capacity(pattern.len().saturating_add(64));
    render_pattern(pattern, &date, &locale, &mut out)?;
    Ok(out)
}
