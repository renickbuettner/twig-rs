//! Decimal, percent, scientific, and currency formatting from generated CLDR data.

use crate::locale::Locale;
use crate::locales;
use twig_rs::value::{Array, Value};
mod decimal;
use decimal::{
    CurrencyInfo, Decimal, MAX_FRACTION_DIGITS, NUMBER_STYLES, NUMBER_TYPES, Options, attributes,
    decimal, fixed_at, special_symbol, type_number, write_fixed, write_number, write_pattern,
    write_special, write_special_pattern,
};

/// Formats a template number using the requested Intl-style number style.
pub fn format_number(
    value: &Value,
    attrs: Option<&Array>,
    style: &str,
    number_type: &str,
    locale: Option<&str>,
) -> Result<String, String> {
    if !NUMBER_TYPES.contains(&number_type) {
        return Err(format!(
            "The type \"{number_type}\" does not exist, known types are: \"{}\".",
            NUMBER_TYPES[..4].join("\", \"")
        ));
    }
    if !NUMBER_STYLES.contains(&style) {
        return Err(format!(
            "The style \"{style}\" does not exist, known styles are: \"{}\".",
            NUMBER_STYLES.join("\", \"")
        ));
    }
    if matches!(style, "spellout" | "ordinal" | "duration") {
        return Err(format!(
            "The \"{style}\" number style is not supported by twig-intl."
        ));
    }
    let locale = Locale::parse(locale.unwrap_or("en"));
    let mut options = attributes(attrs)?;
    if style == "percent"
        && !["fraction_digit", "min_fraction_digit", "max_fraction_digit"]
            .iter()
            .any(|key| attrs.and_then(|attrs| attrs.get_str(key)).is_some())
    {
        options.min_fraction = 0;
        options.max_fraction = 0;
    }
    let value = type_number(value, number_type)?;
    if style == "currency" {
        return format_currency_decimal(value, "USD", attrs, &locale, options);
    }
    if value.special.is_some() {
        let percent_pattern = if style == "percent" {
            Some(if value.negative {
                locale.data().number.percent_negative
            } else {
                locale.data().number.percent_positive
            })
        } else {
            None
        };
        let capacity = special_symbol(&value, &locale)
            .len()
            .saturating_add(percent_pattern.map_or(locale.data().number.minus.len(), str::len));
        let mut out = String::with_capacity(capacity);
        if let Some(pattern) = percent_pattern {
            write_special_pattern(&mut out, pattern, &value, &locale, None, "", false);
        } else {
            write_special(&mut out, &value, &locale);
        }
        return Ok(out);
    }
    let mut out;
    match style {
        "percent" => {
            let mut scaled = value;
            scaled.position = scaled.position.saturating_add(2);
            let pattern = if scaled.negative {
                locale.data().number.percent_negative
            } else {
                locale.data().number.percent_positive
            };
            out = String::with_capacity(
                pattern
                    .len()
                    .saturating_add(number_capacity(&scaled, &options, &locale, false)),
            );
            write_pattern(&mut out, pattern, &scaled, &locale, &options, None);
        }
        "scientific" => {
            let mut scientific_options = options;
            if attrs
                .and_then(|attrs| attrs.get_str("fraction_digit"))
                .is_none()
                && attrs
                    .and_then(|attrs| attrs.get_str("max_fraction_digit"))
                    .is_none()
            {
                scientific_options.max_fraction = value
                    .digits
                    .len()
                    .saturating_sub(1)
                    .min(MAX_FRACTION_DIGITS);
            }
            out = String::with_capacity(
                number_capacity(&value, &scientific_options, &locale, false).saturating_add(16),
            );
            write_scientific(&mut out, &value, &locale, &scientific_options);
        }
        _ => {
            out = String::with_capacity(number_capacity(&value, &options, &locale, true));
            write_number(&mut out, &value, &locale, &options, false, true);
        }
    }
    Ok(out)
}

fn number_capacity(value: &Decimal, options: &Options, locale: &Locale, grouping: bool) -> usize {
    let mut whole = if value.position > 0 {
        value.position as usize
    } else {
        1
    };
    if options.max_integer != 0 {
        whole = whole.min(options.max_integer);
    }
    whole = whole.max(options.min_integer);
    let number = &locale.data().number;
    let groups =
        if grouping && options.grouping && whole >= 3 + usize::from(number.min_grouping_digits) {
            whole.saturating_sub(1) / 3
        } else {
            0
        };
    whole
        .saturating_add(options.max_fraction)
        .saturating_add(groups.saturating_mul(number.grouping.len_utf8()))
        .saturating_add(number.minus.len())
        .saturating_add(8)
}

fn write_scientific(out: &mut String, value: &Decimal, locale: &Locale, options: &Options) {
    if value.negative {
        out.push_str(locale.data().number.minus);
    }
    let exponent = if value.digits == "0" {
        0
    } else {
        value.position - 1
    };
    let fixed = fixed_at(value, 1, false, options);
    write_fixed(out, &fixed, locale, options, false, false);
    out.push('E');
    let _ = std::fmt::Write::write_fmt(out, format_args!("{exponent}"));
}

/// Formats an amount with the locale's currency pattern and ISO fraction digits.
pub fn format_currency(
    amount: &Value,
    currency: &str,
    attrs: Option<&Array>,
    locale: Option<&str>,
) -> Result<String, String> {
    let locale = Locale::parse(locale.unwrap_or("en"));
    let options = attributes(attrs)?;
    format_currency_decimal(decimal(amount)?, currency, attrs, &locale, options)
}

fn format_currency_decimal(
    value: Decimal,
    currency: &str,
    attrs: Option<&Array>,
    locale: &Locale,
    mut options: Options,
) -> Result<String, String> {
    let digits = locales::currency_digits(currency);
    let explicit_fraction = ["fraction_digit", "min_fraction_digit", "max_fraction_digit"]
        .iter()
        .any(|key| attrs.and_then(|attrs| attrs.get_str(key)).is_some());
    if !explicit_fraction {
        let digits = digits.unwrap_or(2).into();
        options.min_fraction = digits;
        options.max_fraction = digits;
    }
    let symbol = locales::currency_symbol(locale.data(), currency);
    let unknown = digits.is_none();
    let pattern = if value.negative {
        locale.data().number.currency_negative
    } else {
        locale.data().number.currency_positive
    };
    let mut out = String::with_capacity(if value.special.is_some() {
        pattern
            .len()
            .saturating_add(symbol.map_or(currency.len(), str::len))
            .saturating_add(special_symbol(&value, locale).len())
            .saturating_add(8)
    } else {
        pattern
            .len()
            .saturating_add(number_capacity(&value, &options, locale, true))
            .saturating_add(symbol.map_or(currency.len(), str::len))
    });
    if value.special.is_some() {
        write_special_pattern(&mut out, pattern, &value, locale, symbol, currency, unknown);
        return Ok(out);
    }
    write_pattern(
        &mut out,
        pattern,
        &value,
        locale,
        &options,
        Some(CurrencyInfo {
            symbol,
            code: currency,
            unknown,
        }),
    );
    Ok(out)
}

/// Returns a common symbol for an ISO currency code, or the supplied unknown code.
pub(crate) fn currency_symbol(currency: &str, locale: &str) -> String {
    let locale = Locale::parse(locale);
    locales::currency_symbol(locale.data(), currency)
        .map(str::to_owned)
        .unwrap_or_else(|| {
            if locales::currency_digits(currency).is_some() {
                currency.to_ascii_uppercase()
            } else {
                currency.to_owned()
            }
        })
}
