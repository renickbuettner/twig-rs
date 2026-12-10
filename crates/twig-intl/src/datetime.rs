//! Localized date and time formatting using `twig-rs` date values and zones.

use crate::locale::Locale;
use std::time::{SystemTime, UNIX_EPOCH};
use twig_rs::ext::core::date::{DateTimeValue, Zone, civil::Local};
use twig_rs::value::Value;

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs() as i64)
}

fn parse_date(
    value: &Value,
    timezone: Option<&str>,
    default_timezone: &str,
) -> Result<DateTimeValue, String> {
    let zone = Zone::parse(timezone.unwrap_or(default_timezone))?;
    if let Value::Object(object) = value
        && let Some(date) = object.as_any().downcast_ref::<DateTimeValue>()
    {
        return Ok(date.with_zone(zone));
    }
    let text = match value {
        Value::Int(timestamp) => return Ok(DateTimeValue::new(*timestamp, 0, zone, false)),
        Value::Float(timestamp) if timestamp.is_finite() => {
            return Ok(DateTimeValue::new(*timestamp as i64, 0, zone, false));
        }
        Value::Null => return Ok(DateTimeValue::new(now(), 0, zone, false)),
        Value::Str(text) => text.as_ref(),
        Value::Markup(text) => text.content(),
        _ => return Err(format!("Cannot format a {} as a date", value.type_name())),
    };
    if text == "now" {
        return Ok(DateTimeValue::new(now(), 0, zone, false));
    }
    let numeric = text
        .strip_prefix('-')
        .unwrap_or(text)
        .bytes()
        .all(|byte| byte.is_ascii_digit())
        && !text.is_empty();
    if numeric && let Ok(timestamp) = text.parse::<i64>() {
        return Ok(DateTimeValue::new(timestamp, 0, zone, false));
    }
    let parsed = DateTimeValue::from_input(text, &zone, (now(), 0), false)?;
    Ok(parsed.with_zone(zone))
}

fn style_pattern(style: &str, locale: &Locale, date: bool) -> &'static str {
    if date {
        match (locale.language(), style) {
            (_, "none") => "",
            ("de", "short") => "dd.MM.yy",
            ("de", "long") => "d. MMMM yyyy",
            ("de", "full") => "EEEE, d. MMMM yyyy",
            ("de", _) => "dd.MM.yyyy",
            ("fr", "short") => "dd/MM/yyyy",
            ("fr", "long") => "d MMMM yyyy",
            ("fr", "full") => "EEEE d MMMM yyyy",
            ("fr", _) => "d MMM yyyy",
            ("es", "short") => "d/M/yy",
            ("es", "long") => "d 'de' MMMM 'de' yyyy",
            ("es", "full") => "EEEE, d 'de' MMMM 'de' yyyy",
            ("es", _) => "d MMM yyyy",
            (_, "short") => "M/d/yy",
            (_, "long") => "MMMM d, yyyy",
            (_, "full") => "EEEE, MMMM d, yyyy",
            (_, _) => "MMM d, yyyy",
        }
    } else {
        match (locale.language(), style) {
            (_, "none") => "",
            ("en", "short") => "h:mm a",
            ("en", "long" | "full") => "h:mm:ss a",
            ("en", _) => "h:mm:ss a",
            (_, "short") => "HH:mm",
            (_, "long" | "full") => "HH:mm:ss",
            (_, _) => "HH:mm:ss",
        }
    }
}

fn token(value: char, count: usize, local: &Local, locale: &Locale, zone: &Zone) -> Option<String> {
    let padded = |number: i64, width: usize| format!("{number:0width$}");
    let result = match value {
        'y' => {
            if count == 2 {
                padded(local.year.rem_euclid(100), 2)
            } else if count >= 4 {
                padded(local.year, count)
            } else {
                local.year.to_string()
            }
        }
        'M' => match count {
            1 => local.month.to_string(),
            2 => padded(local.month, 2),
            3 => locale
                .month_name(local.month as usize)
                .chars()
                .take(3)
                .collect(),
            _ => locale.month_name(local.month as usize).to_owned(),
        },
        'd' => {
            if count == 2 {
                padded(local.day, 2)
            } else {
                local.day.to_string()
            }
        }
        'E' => {
            let name = locale.weekday_name(local.weekday() as usize);
            if count <= 3 {
                name.chars().take(3).collect()
            } else {
                name.to_owned()
            }
        }
        'H' => {
            if count == 2 {
                padded(local.hour, 2)
            } else {
                local.hour.to_string()
            }
        }
        'h' => {
            let hour = (local.hour + 11) % 12 + 1;
            if count == 2 {
                padded(hour, 2)
            } else {
                hour.to_string()
            }
        }
        'm' => {
            if count == 2 {
                padded(local.minute, 2)
            } else {
                local.minute.to_string()
            }
        }
        's' => {
            if count == 2 {
                padded(local.second, 2)
            } else {
                local.second.to_string()
            }
        }
        'a' => if local.hour < 12 { "AM" } else { "PM" }.to_owned(),
        'z' => zone.name().to_owned(),
        _ => return None,
    };
    Some(result)
}

fn render_pattern(pattern: &str, date: &DateTimeValue, locale: &Locale) -> String {
    let zone = date.zone();
    let local = date.local();
    let mut out = String::new();
    let mut chars = pattern.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\'' {
            if chars.peek() == Some(&'\'') {
                chars.next();
                out.push('\'');
            } else {
                for literal in chars.by_ref() {
                    if literal == '\'' {
                        break;
                    }
                    out.push(literal);
                }
            }
        } else if ch.is_ascii_alphabetic() {
            let mut count = 1;
            while chars.peek() == Some(&ch) {
                chars.next();
                count += 1;
            }
            if let Some(value) = token(ch, count, &local, locale, zone) {
                out.push_str(&value);
            } else {
                out.extend(std::iter::repeat_n(ch, count));
            }
        } else {
            out.push(ch);
        }
    }
    out
}

fn join_datetime(date: &str, time: &str, locale: &Locale) -> String {
    if date.is_empty() {
        return time.to_owned();
    }
    if time.is_empty() {
        return date.to_owned();
    }
    match locale.language() {
        "en" => format!("{date} at {time}"),
        "fr" => format!("{date} à {time}"),
        "de" => format!("{date} um {time}"),
        "es" => format!("{date} a las {time}"),
        _ => format!("{date}, {time}"),
    }
}

/// Formats a template date with locale date and time styles, optionally using an ICU-like pattern.
pub(crate) fn format_datetime(
    value: &Value,
    date_format: &str,
    time_format: &str,
    pattern: &str,
    timezone: Option<&str>,
    locale: Option<&str>,
    default_timezone: &str,
) -> Result<String, String> {
    let date = parse_date(value, timezone, default_timezone)?;
    let locale = Locale::parse(locale.unwrap_or("en"));
    if !pattern.is_empty() {
        return Ok(render_pattern(pattern, &date, &locale));
    }
    let date_part = render_pattern(style_pattern(date_format, &locale, true), &date, &locale);
    let time_part = render_pattern(style_pattern(time_format, &locale, false), &date, &locale);
    Ok(join_datetime(&date_part, &time_part, &locale))
}

/// Formats the date component of a template date.
pub(crate) fn format_date(
    value: &Value,
    date_format: &str,
    pattern: &str,
    timezone: Option<&str>,
    locale: Option<&str>,
    default_timezone: &str,
) -> Result<String, String> {
    let date = parse_date(value, timezone, default_timezone)?;
    let locale = Locale::parse(locale.unwrap_or("en"));
    let pattern = if pattern.is_empty() {
        style_pattern(date_format, &locale, true)
    } else {
        pattern
    };
    Ok(render_pattern(pattern, &date, &locale))
}

/// Formats the time component of a template date.
pub(crate) fn format_time(
    value: &Value,
    time_format: &str,
    pattern: &str,
    timezone: Option<&str>,
    locale: Option<&str>,
    default_timezone: &str,
) -> Result<String, String> {
    let date = parse_date(value, timezone, default_timezone)?;
    let locale = Locale::parse(locale.unwrap_or("en"));
    let pattern = if pattern.is_empty() {
        style_pattern(time_format, &locale, false)
    } else {
        pattern
    };
    Ok(render_pattern(pattern, &date, &locale))
}
