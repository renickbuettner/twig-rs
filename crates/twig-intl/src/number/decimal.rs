use crate::locale::Locale;
use twig_rs::value::{Array, Key, Value};

const NUMBER_ATTRIBUTES: &[&str] = &[
    "grouping_used",
    "decimal_always_shown",
    "max_integer_digit",
    "min_integer_digit",
    "integer_digit",
    "max_fraction_digit",
    "min_fraction_digit",
    "fraction_digit",
    "multiplier",
    "grouping_size",
    "rounding_mode",
    "rounding_increment",
    "format_width",
    "padding_position",
    "secondary_grouping_size",
    "significant_digits_used",
    "min_significant_digits_used",
    "max_significant_digits_used",
    "lenient_parse",
];
const ROUNDING_MODES: &[&str] = &[
    "ceiling", "floor", "down", "up", "halfeven", "halfdown", "halfup",
];
pub(super) const NUMBER_TYPES: &[&str] = &["default", "int32", "int64", "double", "currency"];
pub(super) const NUMBER_STYLES: &[&str] = &[
    "decimal",
    "currency",
    "percent",
    "scientific",
    "spellout",
    "ordinal",
    "duration",
];
pub(super) const MAX_FRACTION_DIGITS: usize = 100;

#[derive(Clone, Copy)]
pub(super) enum Rounding {
    Ceiling,
    Floor,
    Down,
    Up,
    HalfEven,
    HalfDown,
    HalfUp,
}

#[derive(Clone, Copy)]
pub(super) enum Special {
    Infinity,
    NaN,
}

pub(super) struct Decimal {
    pub(super) digits: String,
    pub(super) position: i32,
    pub(super) negative: bool,
    pub(super) special: Option<Special>,
}

pub(super) struct Options {
    pub(super) min_fraction: usize,
    pub(super) max_fraction: usize,
    pub(super) min_integer: usize,
    pub(super) max_integer: usize,
    pub(super) grouping: bool,
    pub(super) decimal_always: bool,
    pub(super) rounding: Rounding,
}

pub(super) fn attributes(attrs: Option<&Array>) -> Result<Options, String> {
    if let Some(attrs) = attrs {
        for (key, _) in attrs.iter() {
            let Key::Str(key) = key else { continue };
            if !NUMBER_ATTRIBUTES.contains(&key.as_ref()) {
                return Err(format!(
                    "The number formatter attribute \"{key}\" does not exist, known attributes are: \"{}\".",
                    NUMBER_ATTRIBUTES.join("\", \"")
                ));
            }
            if !matches!(
                key.as_ref(),
                "grouping_used"
                    | "decimal_always_shown"
                    | "max_integer_digit"
                    | "min_integer_digit"
                    | "integer_digit"
                    | "max_fraction_digit"
                    | "min_fraction_digit"
                    | "fraction_digit"
                    | "rounding_mode"
            ) {
                return Err(format!(
                    "The number formatter attribute \"{key}\" is not supported by twig-intl."
                ));
            }
        }
    }
    let fixed = integer_attr(attrs, "fraction_digit")?;
    let max_fraction = integer_attr(attrs, "max_fraction_digit")?
        .or(fixed)
        .unwrap_or(3);
    let min_fraction = integer_attr(attrs, "min_fraction_digit")?
        .or(fixed)
        .unwrap_or(0);
    if max_fraction > MAX_FRACTION_DIGITS || min_fraction > MAX_FRACTION_DIGITS {
        return Err(format!(
            "The requested fraction digit precision exceeds the maximum supported value of {MAX_FRACTION_DIGITS}."
        ));
    }
    if min_fraction > max_fraction {
        return Err(
            "The minimum fraction digits cannot exceed the maximum fraction digits.".to_owned(),
        );
    }
    let integer_digits = integer_attr(attrs, "integer_digit")?;
    let min_integer = integer_attr(attrs, "min_integer_digit")?
        .or(integer_digits)
        .unwrap_or(1);
    let max_integer = integer_attr(attrs, "max_integer_digit")?.unwrap_or(0);
    if max_integer != 0 && min_integer > max_integer {
        return Err(
            "The minimum integer digits cannot exceed the maximum integer digits.".to_owned(),
        );
    }
    Ok(Options {
        min_fraction,
        max_fraction,
        min_integer,
        max_integer,
        grouping: bool_attr(attrs, "grouping_used", true),
        decimal_always: bool_attr(attrs, "decimal_always_shown", false),
        rounding: rounding(attrs)?,
    })
}

fn integer_attr(attrs: Option<&Array>, key: &str) -> Result<Option<usize>, String> {
    let Some(value) = attrs.and_then(|attrs| attrs.get_str(key)) else {
        return Ok(None);
    };
    let number = match value {
        Value::Int(value) if *value >= 0 => Some(*value as usize),
        Value::Str(value) => value.parse::<usize>().ok(),
        _ => None,
    };
    number.map(Some).ok_or_else(|| {
        format!("The number formatter attribute \"{key}\" must be a non-negative integer.")
    })
}

fn bool_attr(attrs: Option<&Array>, key: &str, fallback: bool) -> bool {
    attrs
        .and_then(|attrs| attrs.get_str(key))
        .map_or(fallback, |value| match value {
            Value::Bool(value) => *value,
            Value::Int(value) => *value != 0,
            Value::Str(value) => !matches!(value.as_ref(), "" | "0" | "false"),
            _ => fallback,
        })
}

fn rounding(attrs: Option<&Array>) -> Result<Rounding, String> {
    let value = attrs
        .and_then(|attrs| attrs.get_str("rounding_mode"))
        .and_then(Value::as_str)
        .unwrap_or("halfeven");
    match value {
        "ceiling" => Ok(Rounding::Ceiling),
        "floor" => Ok(Rounding::Floor),
        "down" => Ok(Rounding::Down),
        "up" => Ok(Rounding::Up),
        "halfeven" => Ok(Rounding::HalfEven),
        "halfdown" => Ok(Rounding::HalfDown),
        "halfup" => Ok(Rounding::HalfUp),
        _ => Err(format!(
            "The number formatter rounding mode \"{value}\" does not exist, known modes are: \"{}\".",
            ROUNDING_MODES.join("\", \"")
        )),
    }
}

pub(super) fn decimal(value: &Value) -> Result<Decimal, String> {
    match value {
        Value::Int(value) => {
            let digits = value.unsigned_abs().to_string();
            Ok(Decimal {
                position: digits.len() as i32,
                digits,
                negative: *value < 0,
                special: None,
            })
        }
        Value::Float(value) if value.is_infinite() => Ok(Decimal {
            digits: String::new(),
            position: 0,
            negative: value.is_sign_negative(),
            special: Some(Special::Infinity),
        }),
        Value::Float(value) if value.is_nan() => Ok(Decimal {
            digits: String::new(),
            position: 0,
            negative: false,
            special: Some(Special::NaN),
        }),
        Value::Float(value) => parse_decimal_owned(value.to_string()),
        Value::Str(value) => parse_decimal(value),
        Value::Markup(value) => parse_decimal(value.content()),
        Value::Bool(_) | Value::Null | Value::Array(_) | Value::Object(_) => {
            Err("Unable to format the given number.".to_owned())
        }
    }
}

fn parse_decimal(input: &str) -> Result<Decimal, String> {
    parse_decimal_owned(input.to_owned())
}

fn parse_decimal_owned(mut input: String) -> Result<Decimal, String> {
    let leading_space = input.len() - input.trim_start().len();
    let trimmed_len = input.trim_end().len();
    if leading_space >= trimmed_len {
        return Err("Unable to format the given number.".to_owned());
    }
    input.truncate(trimmed_len);
    if leading_space != 0 {
        input.drain(..leading_space);
    }
    let negative = match input.as_bytes().first() {
        Some(b'-') => {
            input.remove(0);
            true
        }
        Some(b'+') => {
            input.remove(0);
            false
        }
        _ => false,
    };
    let exponent = if let Some(index) = input.find(['e', 'E']) {
        let exponent = input[index + 1..]
            .parse::<i32>()
            .map_err(|_| "Unable to format the given number.".to_owned())?;
        input.truncate(index);
        exponent
    } else {
        0
    };
    let integer_len = input.find('.').unwrap_or(input.len());
    if integer_len != input.len() {
        input.remove(integer_len);
    }
    if input.is_empty() || !input.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err("Unable to format the given number.".to_owned());
    }
    let mut position = (integer_len as i32).saturating_add(exponent);
    let leading = input.bytes().take_while(|byte| *byte == b'0').count();
    if leading == input.len() {
        input.clear();
        input.push('0');
        position = 1;
    } else if leading != 0 {
        input.drain(..leading);
        position = position.saturating_sub(leading as i32);
    }
    Ok(Decimal {
        digits: input,
        position,
        negative,
        special: None,
    })
}

mod fixed;
use fixed::fixed;
pub(super) use fixed::{fixed_at, write_fixed, write_number};

#[derive(Clone, Copy)]
pub(super) struct CurrencyInfo<'a> {
    pub(super) symbol: Option<&'a str>,
    pub(super) code: &'a str,
    pub(super) unknown: bool,
}

const PATTERN_TOKENS: [&str; 4] = ["{number}", "{currency}", "{minus}", "{percent}"];

fn next_pattern_token(rest: &str) -> Option<(usize, &'static str)> {
    let mut offset = 0;
    while let Some(index) = rest[offset..].find('{') {
        let index = offset + index;
        let candidate = &rest[index..];
        if let Some(token) = PATTERN_TOKENS
            .iter()
            .copied()
            .find(|token| candidate.starts_with(token))
        {
            return Some((index, token));
        }
        offset = index + 1;
    }
    None
}

pub(super) fn write_pattern(
    out: &mut String,
    pattern: &str,
    value: &Decimal,
    locale: &Locale,
    options: &Options,
    currency: Option<CurrencyInfo<'_>>,
) {
    let mut rest = pattern;
    while !rest.is_empty() {
        let Some((index, token)) = next_pattern_token(rest) else {
            out.push_str(rest);
            break;
        };
        out.push_str(&rest[..index]);
        match token {
            "{number}" => write_number(out, value, locale, options, currency.is_some(), false),
            "{currency}" => {
                if let Some(currency) = currency {
                    if let Some(symbol) = currency.symbol {
                        out.push_str(symbol);
                    } else {
                        out.extend(currency.code.chars().map(|ch| ch.to_ascii_uppercase()));
                    }
                    if rest[index + token.len()..].starts_with("{number}")
                        && (currency.unknown
                            || currency.symbol.is_none()
                                && currency.code.chars().all(char::is_alphabetic))
                    {
                        out.push('\u{00a0}');
                    }
                }
            }
            "{minus}" => out.push_str(locale.data().number.minus),
            "{percent}" => out.push_str(locale.data().number.percent_sign),
            _ => {}
        }
        rest = &rest[index + token.len()..];
    }
}

pub(super) fn type_number(value: &Value, number_type: &str) -> Result<Decimal, String> {
    let mut value = decimal(value)?;
    if matches!(number_type, "int32" | "int64") && value.special.is_none() {
        let options = Options {
            min_fraction: 0,
            max_fraction: 0,
            min_integer: 1,
            max_integer: 0,
            grouping: false,
            decimal_always: false,
            rounding: Rounding::Down,
        };
        let fixed = fixed(&value, &options);
        let parsed =
            fixed.digits.parse::<i128>().unwrap_or(0) * if value.negative { -1 } else { 1 };
        let integer = if number_type == "int32" {
            i64::from(parsed as i32)
        } else {
            parsed as i64
        };
        value = parse_decimal_owned(integer.to_string())?;
    }
    Ok(value)
}

pub(super) fn special_symbol(value: &Decimal, locale: &Locale) -> &'static str {
    match value.special.unwrap_or(Special::NaN) {
        Special::Infinity => locale.data().number.infinity,
        Special::NaN => locale.data().number.nan,
    }
}

pub(super) fn write_special(out: &mut String, value: &Decimal, locale: &Locale) {
    if value.negative {
        out.push_str(locale.data().number.minus);
    }
    out.push_str(special_symbol(value, locale));
}

pub(super) fn write_special_pattern(
    out: &mut String,
    pattern: &str,
    value: &Decimal,
    locale: &Locale,
    currency: Option<&str>,
    currency_code: &str,
    unknown_currency: bool,
) {
    let mut rest = pattern;
    while !rest.is_empty() {
        let Some((index, token)) = next_pattern_token(rest) else {
            out.push_str(rest);
            break;
        };
        out.push_str(&rest[..index]);
        match token {
            "{number}" => out.push_str(special_symbol(value, locale)),
            "{currency}" => {
                if let Some(symbol) = currency {
                    out.push_str(symbol);
                } else {
                    out.extend(currency_code.chars().map(|ch| ch.to_ascii_uppercase()));
                }
                if rest[index + token.len()..].starts_with("{number}")
                    && (unknown_currency
                        || currency.is_none() && currency_code.chars().all(char::is_alphabetic))
                {
                    out.push('\u{00a0}');
                }
            }
            "{minus}" => out.push_str(locale.data().number.minus),
            "{percent}" => out.push_str(locale.data().number.percent_sign),
            _ => {}
        }
        rest = &rest[index + token.len()..];
    }
}
