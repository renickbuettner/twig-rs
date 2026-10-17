//! Float to string, the way PHP prints it (`precision=14`, `serialize_precision=-1`).

/// Lays out `digits` (no trailing zeros, at least one) with decimal exponent `exp10`
/// (value = `d.ddd * 10^exp10`) like `php_gcvt`.
fn layout(neg: bool, digits: &str, exp10: i32, ndigit: i32, zero_frac: bool) -> String {
    let decpt = exp10 + 1;
    let mut out = String::new();
    if neg {
        out.push('-');
    }
    let n = digits.len() as i32;
    if decpt < -3 || decpt > ndigit {
        // exponential: d.dddE+XX
        out.push_str(&digits[..1]);
        out.push('.');
        if n > 1 {
            out.push_str(&digits[1..]);
        } else {
            out.push('0');
        }
        out.push('E');
        out.push(if exp10 < 0 { '-' } else { '+' });
        out.push_str(&exp10.abs().to_string());
    } else if decpt <= 0 {
        out.push_str("0.");
        for _ in 0..(-decpt) {
            out.push('0');
        }
        out.push_str(digits);
    } else if n <= decpt {
        out.push_str(digits);
        for _ in 0..(decpt - n) {
            out.push('0');
        }
        if zero_frac {
            out.push_str(".0");
        }
    } else {
        out.push_str(&digits[..decpt as usize]);
        out.push('.');
        out.push_str(&digits[decpt as usize..]);
    }
    out
}

fn split_sci(s: &str) -> (String, i32) {
    let (mant, exp) = s.split_once('e').unwrap_or((s, "0"));
    let digits: String = mant.chars().filter(char::is_ascii_digit).collect();
    let digits = digits.trim_end_matches('0');
    let digits = if digits.is_empty() { "0" } else { digits };
    (digits.to_owned(), exp.parse().unwrap_or(0))
}

fn special(f: f64) -> Option<String> {
    if f.is_nan() {
        Some("NAN".into())
    } else if f.is_infinite() {
        Some(if f < 0.0 { "-INF" } else { "INF" }.into())
    } else {
        None
    }
}

/// `(string) $float` with `precision=14`.
pub fn float_to_string(f: f64) -> String {
    if let Some(s) = special(f) {
        return s;
    }
    if f == 0.0 {
        return if f.is_sign_negative() { "-0" } else { "0" }.into();
    }
    let (digits, exp) = split_sci(&format!("{:.13e}", f.abs()));
    layout(f < 0.0, &digits, exp, 14, false)
}

/// `var_export($float)` / `json_encode` with `serialize_precision=-1` (shortest
/// round-trip digits). `zero_frac` keeps `.0` on integral values (`var_export`).
pub fn float_repr(f: f64, zero_frac: bool) -> String {
    if let Some(s) = special(f) {
        return s;
    }
    if f == 0.0 {
        let z = if zero_frac { "0.0" } else { "0" };
        return if f.is_sign_negative() {
            format!("-{z}")
        } else {
            z.into()
        };
    }
    let (digits, exp) = split_sci(&format!("{:e}", f.abs()));
    layout(f < 0.0, &digits, exp, 17, zero_frac)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn precision_14() {
        assert_eq!(float_to_string(1.5), "1.5");
        assert_eq!(float_to_string(1.0), "1");
        assert_eq!(float_to_string(0.1 + 0.2), "0.3");
        assert_eq!(float_to_string(1e14), "1.0E+14");
        assert_eq!(float_to_string(99_999_999_999_999.0), "99999999999999");
        assert_eq!(float_to_string(1e-5), "1.0E-5");
        assert_eq!(float_to_string(0.0001), "0.0001");
        assert_eq!(float_to_string(-0.0), "-0");
        assert_eq!(
            float_to_string(123_456_789_012_345_678.0),
            "1.2345678901235E+17"
        );
        assert_eq!(float_to_string(f64::NAN), "NAN");
        assert_eq!(float_to_string(f64::NEG_INFINITY), "-INF");
        assert_eq!(float_to_string(-2.5), "-2.5");
    }

    #[test]
    fn shortest_repr() {
        assert_eq!(float_repr(0.1 + 0.2, true), "0.30000000000000004");
        assert_eq!(float_repr(1e15, true), "1000000000000000.0");
        assert_eq!(float_repr(1e15, false), "1000000000000000");
        assert_eq!(float_repr(1e17, true), "1.0E+17");
        assert_eq!(float_repr(-0.0, true), "-0.0");
        assert_eq!(float_repr(0.0, false), "0");
        assert_eq!(float_repr(1.5, true), "1.5");
        assert_eq!(float_repr(f64::INFINITY, true), "INF");
        assert_eq!(float_repr(1e100, true), "1.0E+100");
    }
}
