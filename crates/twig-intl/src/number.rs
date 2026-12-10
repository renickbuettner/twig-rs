//! Decimal, percent, scientific, and currency formatting.

use crate::locale::Locale;
use twig_rs::value::{Array, Value};

fn integer_attr(attrs: Option<&Array>, key: &str) -> Option<usize> {
    attrs?.get_str(key).and_then(|value| match value {
        Value::Int(value) if *value >= 0 => Some(*value as usize),
        Value::Str(value) => value.parse::<usize>().ok(),
        _ => None,
    })
}

fn bool_attr(attrs: Option<&Array>, key: &str, fallback: bool) -> bool {
    attrs
        .and_then(|map| map.get_str(key))
        .map_or(fallback, |value| match value {
            Value::Bool(value) => *value,
            Value::Int(value) => *value != 0,
            Value::Str(value) => !matches!(value.as_ref(), "" | "0" | "false"),
            _ => fallback,
        })
}

fn string_attr<'a>(attrs: Option<&'a Array>, key: &str) -> Option<&'a str> {
    attrs?.get_str(key)?.as_str()
}

fn precision(attrs: Option<&Array>, default_min: usize, default_max: usize) -> (usize, usize) {
    let fixed = integer_attr(attrs, "fraction_digit");
    let max = integer_attr(attrs, "max_fraction_digit")
        .or(fixed)
        .unwrap_or(default_max)
        .min(12);
    let min = integer_attr(attrs, "min_fraction_digit")
        .or(fixed)
        .unwrap_or(default_min)
        .min(max);
    (min, max)
}

fn localized_decimal(
    value: f64,
    attrs: Option<&Array>,
    locale: &Locale,
    defaults: (usize, usize),
) -> String {
    let (min, max) = precision(attrs, defaults.0, defaults.1);
    let raw = format!("{:.*}", max, value.abs());
    let (whole, fraction) = raw.split_once('.').unwrap_or((&raw, ""));
    let mut fraction = fraction.to_owned();
    while fraction.len() > min && fraction.ends_with('0') {
        fraction.pop();
    }
    let grouped = if bool_attr(attrs, "grouping_used", true) {
        group_digits(whole, locale.number_symbols().grouping)
    } else {
        whole.to_owned()
    };
    let mut result = String::new();
    if value.is_sign_negative() {
        result.push('-');
    }
    result.push_str(&grouped);
    if !fraction.is_empty() {
        result.push(locale.number_symbols().decimal);
        result.push_str(&fraction);
    }
    result
}

fn group_digits(digits: &str, separator: char) -> String {
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, ch) in digits.chars().rev().enumerate() {
        if index != 0 && index % 3 == 0 {
            out.push(separator);
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

/// Formats a number using the requested Intl-style number style.
pub fn format_number(
    number: f64,
    attrs: Option<&Array>,
    style: &str,
    number_type: &str,
    locale: Option<&str>,
) -> String {
    let locale = Locale::parse(locale.unwrap_or("en"));
    match style {
        "percent" => {
            let formatted = localized_decimal(number * 100.0, attrs, &locale, (0, 0));
            let space = matches!(locale.language(), "fr" | "de" | "ru");
            format!("{formatted}{}%", if space { " " } else { "" })
        }
        "scientific" => {
            let (_, max) = precision(attrs, 0, 3);
            let raw = format!("{:.*e}", max, number);
            raw.replace('.', &locale.number_symbols().decimal.to_string())
        }
        "currency" => {
            let currency = string_attr(attrs, "currency").unwrap_or("USD");
            format_currency(number, currency, attrs, Some(&locale.tag()))
        }
        _ => {
            let defaults = if number_type == "integer" {
                (0, 0)
            } else {
                (0, 3)
            };
            localized_decimal(number, attrs, &locale, defaults)
        }
    }
}

/// Formats an amount with a small built-in ISO 4217 symbol table.
pub fn format_currency(
    amount: f64,
    currency: &str,
    attrs: Option<&Array>,
    locale: Option<&str>,
) -> String {
    let locale = Locale::parse(locale.unwrap_or("en"));
    let code = currency.to_ascii_uppercase();
    let digits = if matches!(code.as_str(), "JPY" | "KRW") {
        0
    } else {
        2
    };
    let amount = localized_decimal(amount, attrs, &locale, (digits, digits));
    let symbol = currency_symbol(&code);
    let symbols = locale.number_symbols();
    let spacer = if symbols.currency_space { " " } else { "" };
    if symbols.currency_suffix {
        format!("{amount}{spacer}{symbol}")
    } else {
        format!("{symbol}{spacer}{amount}")
    }
}

/// Returns the common symbol for an ISO currency code, or its uppercase code.
pub(crate) fn currency_symbol(currency: &str) -> String {
    match currency.to_ascii_uppercase().as_str() {
        "EUR" => "€".to_owned(),
        "USD" => "$".to_owned(),
        "GBP" => "£".to_owned(),
        "CHF" => "CHF".to_owned(),
        "JPY" | "CNY" => "¥".to_owned(),
        "CAD" => "CA$".to_owned(),
        "AUD" => "A$".to_owned(),
        "SEK" | "NOK" | "DKK" => "kr".to_owned(),
        "PLN" => "zł".to_owned(),
        "CZK" => "Kč".to_owned(),
        "BRL" => "R$".to_owned(),
        "INR" => "₹".to_owned(),
        "KRW" => "₩".to_owned(),
        "TRY" => "₺".to_owned(),
        _ => currency.to_ascii_uppercase(),
    }
}

/// Reads scalar template numbers without allocating for numeric values.
pub(crate) fn numeric(value: &Value) -> f64 {
    match value {
        Value::Int(value) => *value as f64,
        Value::Float(value) => *value,
        Value::Str(value) => value.parse().unwrap_or(0.0),
        Value::Bool(true) => 1.0,
        Value::Bool(false) => 0.0,
        _ => 0.0,
    }
}
