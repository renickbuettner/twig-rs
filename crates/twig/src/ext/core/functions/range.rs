use crate::error::Error;
use crate::runtime::{Natives, Params};
use crate::value::Value;
use crate::value::php::{self, Num};

/// Largest number of elements `range()` will build.
const MAX_ELEMENTS: f64 = 10_000_000.0;

fn as_number(v: &Value) -> Option<Num> {
    match v {
        Value::Int(i) => Some(Num::Int(*i)),
        Value::Float(f) => Some(Num::Float(*f)),
        Value::Bool(b) => Some(Num::Int(i64::from(*b))),
        Value::Null => Some(Num::Int(0)),
        Value::Str(s) => match php::parse_numeric_prefix(s) {
            Some((n, true)) => Some(n),
            _ => None,
        },
        _ => None,
    }
}

fn value_error(message: &str) -> Error {
    Error::runtime(format!(
        "An exception has been thrown during the rendering of a template (\"{message}\")."
    ))
}

/// PHP's `range($low, $high, $step)` with the default element limit.
pub fn range(low: &Value, high: &Value, step: &Value) -> Result<Value, Error> {
    range_limited(low, high, step, MAX_ELEMENTS as usize)
}

/// `range()` that refuses to build more than `max_elements` elements.
pub fn range_limited(
    low: &Value,
    high: &Value,
    step: &Value,
    max_elements: usize,
) -> Result<Value, Error> {
    let step_n = as_number(step).ok_or_else(|| {
        value_error("range(): Argument #3 ($step) must be of type int|float, string given")
    })?;
    let is_char =
        |v: &Value| matches!(v, Value::Str(s) if s.chars().count() >= 1 && as_number(v).is_none());
    if is_char(low) && is_char(high) {
        let (Some(a), Some(b)) = (
            low.as_str().and_then(|s| s.bytes().next()),
            high.as_str().and_then(|s| s.bytes().next()),
        ) else {
            return Ok(Value::list([]));
        };
        let st = (step_n.to_f64().abs() as i64).max(1);
        if step_n.to_f64() == 0.0 {
            return Err(value_error("range(): Argument #3 ($step) cannot be 0"));
        }
        let mut out = Vec::new();
        let mut cur = i64::from(a);
        let end = i64::from(b);
        if cur <= end {
            while cur <= end {
                out.push(Value::from(char::from(cur as u8).to_string()));
                cur += st;
            }
        } else {
            while cur >= end {
                out.push(Value::from(char::from(cur as u8).to_string()));
                cur -= st;
            }
        }
        return Ok(Value::list(out));
    }
    let (Some(lo), Some(hi)) = (as_number(low), as_number(high)) else {
        return Ok(Value::list([Value::Int(0)]));
    };
    let float_mode = matches!(lo, Num::Float(_))
        || matches!(hi, Num::Float(_))
        || matches!(step_n, Num::Float(f) if f.fract() != 0.0);
    let (l, h, s) = (lo.to_f64(), hi.to_f64(), step_n.to_f64().abs());
    if step_n.to_f64() < 0.0 && l < h {
        return Err(value_error(
            "range(): Argument #3 ($step) must be greater than 0 for increasing ranges",
        ));
    }
    if s == 0.0 {
        return Err(value_error("range(): Argument #3 ($step) cannot be 0"));
    }
    if (h - l).abs() < s && l != h {
        return Err(value_error(
            "range(): Argument #3 ($step) must be less than the range spanned by argument #1 ($start) and argument #2 ($end)",
        ));
    }
    if (h - l).abs() / s > max_elements as f64 {
        return Err(value_error(
            "The supplied range exceeds the maximum array size",
        ));
    }
    if float_mode {
        let n = ((h - l).abs() / s + 1e-9).floor() as i64;
        let out = (0..=n)
            .map(|i| {
                Value::Float(if l <= h {
                    l + i as f64 * s
                } else {
                    l - i as f64 * s
                })
            })
            .collect::<Vec<_>>();
        return Ok(Value::list(out));
    }
    let (li, hi_i, si) = (l as i64, h as i64, s as i64);
    let mut out = Vec::new();
    let mut cur = li;
    if li <= hi_i {
        while cur <= hi_i {
            out.push(Value::Int(cur));
            match cur.checked_add(si) {
                Some(n) => cur = n,
                None => break,
            }
        }
    } else {
        while cur >= hi_i {
            out.push(Value::Int(cur));
            match cur.checked_sub(si) {
                Some(n) => cur = n,
                None => break,
            }
        }
    }
    Ok(Value::list(out))
}

pub(super) fn register(n: &mut Natives) {
    n.function(
        "range",
        Params::new()
            .req("low")
            .reflect_as("start")
            .req("high")
            .reflect_as("end")
            .opt("step", 1),
        |c, a| {
            let max = c.interp.environment().limits().max_range_elements;
            range_limited(&a[0], &a[1], &a[2], max)
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(a: Value, b: Value, s: i64) -> Vec<String> {
        match range(&a, &b, &Value::Int(s)) {
            Ok(Value::Array(arr)) => arr
                .values()
                .map(|v| php::to_php_string(&crate::value::Access::open(), v).unwrap_or_default())
                .collect(),
            _ => vec!["ERR".into()],
        }
    }

    #[test]
    fn ranges() {
        assert_eq!(r(Value::Int(1), Value::Int(4), 1), ["1", "2", "3", "4"]);
        assert_eq!(r(Value::Int(4), Value::Int(1), 2), ["4", "2"]);
        assert_eq!(r(Value::str("a"), Value::str("c"), 1), ["a", "b", "c"]);
        assert_eq!(r(Value::str("1"), Value::str("3"), 1), ["1", "2", "3"]);
        assert_eq!(r(Value::Int(1), Value::Int(1), 1), ["1"]);
        assert_eq!(r(Value::Int(0), Value::Int(1), 5), ["ERR"]);
        assert_eq!(r(Value::Int(0), Value::Int(3), 0), ["ERR"]);
        assert_eq!(
            range(&Value::Float(0.5), &Value::Int(2), &Value::Int(1))
                .map(|v| v.as_array().map(|a| a.len()))
                .unwrap_or(None),
            Some(2)
        );
    }
}
