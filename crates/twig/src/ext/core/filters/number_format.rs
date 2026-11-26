use super::super::util::{s, text};
use crate::runtime::{Natives, Params};
use crate::value::Value;
use crate::value::php::{self, Num};

/// `round` half away from zero (`php_round_helper`).
pub(crate) fn php_round(value: f64, places: i64) -> f64 {
    if !value.is_finite() || value == 0.0 {
        return value;
    }
    let places = places.clamp(-308, 308);
    let f = 10f64.powi(places.unsigned_abs() as i32);
    let scaled = if places >= 0 { value * f } else { value / f };
    if !scaled.is_finite() {
        return value;
    }
    let mut r = scaled.round();
    // Compensate representation error such as 1.005 * 100 = 100.49999999999999. Only values
    // within a hair of a `.5` boundary can round differently, so everything else skips the
    // (slow) decimal re-parse.
    let dist = (scaled.fract().abs() - 0.5).abs();
    if dist < 1e-9 * scaled.abs().max(1.0) {
        let pre = format!("{:.15e}", scaled).parse::<f64>().unwrap_or(scaled);
        if (pre - scaled).abs() < f64::EPSILON * scaled.abs() * 4.0 {
            r = pre.round();
        }
    }
    let back = if places >= 0 { r / f } else { r * f };
    if back.is_finite() { back } else { value }
}

fn number_of(v: &Value) -> Option<Num> {
    match v {
        Value::Int(i) => Some(Num::Int(*i)),
        Value::Float(f) => Some(Num::Float(*f)),
        Value::Bool(b) => Some(Num::Int(i64::from(*b))),
        Value::Null => Some(Num::Int(0)),
        Value::Str(s) => php::parse_numeric_prefix(s).map(|(n, _)| n),
        _ => None,
    }
}

/// `number_format()`.
pub(crate) fn number_format(value: f64, decimals: i64, point: &str, thousands: &str) -> String {
    let dec = decimals.max(0) as usize;
    // A negative `decimals` rounds to tens, hundreds, ... and prints no fraction (PHP 8.3).
    let rounded = php_round(value, decimals);
    let body = format!("{:.*}", dec, rounded.abs());
    let neg = rounded < 0.0 && body.bytes().any(|b| b.is_ascii_digit() && b != b'0');
    let (int_part, frac) = match body.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (body.as_str(), None),
    };
    let groups = int_part.len() / 3;
    let mut out = String::with_capacity(
        body.len() + usize::from(neg) + groups * thousands.len() + point.len(),
    );
    if neg {
        out.push('-');
    }
    // The integer part is ASCII digits only.
    let digits = int_part.as_bytes();
    for (i, d) in digits.iter().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push_str(thousands);
        }
        out.push(char::from(*d));
    }
    if let Some(f) = frac {
        out.push_str(point);
        out.push_str(f);
    }
    out
}

pub(super) fn register(n: &mut Natives) {
    n.filter("abs", Params::new().req("value"), |c, a| match number_of(&a[0]) {
        Some(Num::Int(i)) => Ok(i.checked_abs().map_or(Value::Float(-(i as f64)), Value::Int)),
        Some(Num::Float(f)) => Ok(Value::Float(f.abs())),
        None => Err(c.error(format!(
            "An exception has been thrown during the rendering of a template (\"abs(): Argument #1 ($num) must be of type int|float, {} given\").",
            a[0].type_name()
        ))),
    });
    n.filter(
        "round",
        Params::new().req("value").opt("precision", 0).opt("method", "common"),
        |c, a| {
            let v = php::to_float(&a[0]);
            let p = php::to_int(&a[1]);
            match text(c, &a[2])?.as_str() {
                "common" => Ok(Value::Float(php_round(v, p))),
                m @ ("ceil" | "floor") => {
                    let scale = 10f64.powi(p as i32);
                    let x = v * scale;
                    Ok(Value::Float(if m == "ceil" { x.ceil() } else { x.floor() } / scale))
                }
                _ => Err(c.error("The \"round\" filter only supports the \"common\", \"ceil\", and \"floor\" methods.")),
            }
        },
    );
    n.filter(
        "number_format",
        Params::new()
            .req("value")
            .opt("decimal", Value::Null)
            .opt("decimal_point", Value::Null)
            .opt("thousand_sep", Value::Null),
        |c, a| {
            let (dd, dp, ts) = c.interp.environment().number_format_defaults();
            let dec = if a[1].is_null() {
                dd
            } else {
                php::to_int(&a[1])
            };
            let point = if a[2].is_null() { dp } else { text(c, &a[2])? };
            let sep = if a[3].is_null() { ts } else { text(c, &a[3])? };
            Ok(s(number_format(php::to_float(&a[0]), dec, &point, &sep)))
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounding_and_formatting() {
        assert_eq!(php_round(2.5, 0), 3.0);
        assert_eq!(php_round(-2.5, 0), -3.0);
        assert_eq!(php_round(1.005, 2), 1.01);
        assert_eq!(php_round(1234.0, -2), 1200.0);
        assert_eq!(number_format(1234567.891, 2, ".", ","), "1,234,567.89");
        assert_eq!(number_format(-0.4, 0, ".", ","), "0");
        assert_eq!(number_format(-1234.5, 0, ",", " "), "-1 235");
        assert_eq!(number_format(0.5, 0, ".", ","), "1");
    }
}
