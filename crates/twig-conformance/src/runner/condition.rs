//! Evaluation of a fixture's `--CONDITION--` against the pinned oracle: PHP 8.5.12 from the
//! `php:8.5-cli` image, which loads no `xdebug`.

use crate::phpdata;

const PHP_VERSION: &str = "8.5.12";
const PHP_VERSION_ID: i64 = 80_512;

/// Evaluates a `--CONDITION--`: `||`-joined terms (short-circuit) of `PHP_VERSION_ID <op> n`,
/// `[!]extension_loaded('x')` and `version_compare(phpversion(), 'v', 'op')`.
pub fn condition_holds(condition: &str) -> Result<bool, phpdata::Unsupported> {
    let c = condition.trim().trim_end_matches(';').replace('\\', "");
    for term in c.split("||") {
        if term_holds(term.trim())
            .ok_or_else(|| phpdata::Unsupported(format!("condition {condition}")))?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn term_holds(term: &str) -> Option<bool> {
    if let Some(rest) = term.strip_prefix('!') {
        return term_holds(rest.trim()).map(|b| !b);
    }
    if let Some(rest) = term.strip_prefix("PHP_VERSION_ID") {
        let (op, n) = split_operator(rest.trim())?;
        return Some(compare(
            PHP_VERSION_ID.cmp(&n.trim().parse::<i64>().ok()?),
            op,
        )?);
    }
    if let Some(arg) = call_args(term, "extension_loaded") {
        let _ = arg;
        return Some(false);
    }
    let args = call_args(term, "version_compare")?;
    let parts: Vec<&str> = args
        .split(',')
        .map(|p| p.trim().trim_matches('\''))
        .collect();
    let [left, version, op] = parts[..] else {
        return None;
    };
    if left != "phpversion()" {
        return None;
    }
    compare(version_cmp(PHP_VERSION, version), op)
}

fn call_args<'a>(term: &'a str, name: &str) -> Option<&'a str> {
    term.strip_prefix(name)?
        .trim()
        .strip_prefix('(')?
        .strip_suffix(')')
}

fn split_operator(s: &str) -> Option<(&str, &str)> {
    [">=", "<=", "==", "!=", ">", "<"]
        .iter()
        .find_map(|op| s.strip_prefix(op).map(|rest| (*op, rest)))
}

fn compare(ord: std::cmp::Ordering, op: &str) -> Option<bool> {
    use std::cmp::Ordering::{Equal, Greater, Less};
    Some(match op {
        ">=" | "ge" => ord != Less,
        "<=" | "le" => ord != Greater,
        ">" | "gt" => ord == Greater,
        "<" | "lt" => ord == Less,
        "==" | "eq" => ord == Equal,
        "!=" | "ne" => ord != Equal,
        _ => return None,
    })
}

/// A numeric-segment `version_compare()`; `-dev`-style suffixes sort before the release.
fn version_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    let key = |v: &str| -> (Vec<u64>, bool) {
        let (num, pre) = v.split_once('-').map_or((v, false), |(n, _)| (n, true));
        (num.split('.').filter_map(|p| p.parse().ok()).collect(), pre)
    };
    let (ka, pa) = key(a);
    let (kb, pb) = key(b);
    ka.cmp(&kb).then(pb.cmp(&pa))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terms() {
        assert_eq!(condition_holds("\\PHP_VERSION_ID >= 80400"), Ok(true));
        assert_eq!(condition_holds("PHP_VERSION_ID < 80100"), Ok(false));
        assert_eq!(condition_holds("PHP_VERSION_ID != 1"), Ok(true));
        assert_eq!(condition_holds("PHP_VERSION_ID == 80512"), Ok(true));
        assert_eq!(condition_holds("PHP_VERSION_ID <= 80512 || x"), Ok(true));
        assert_eq!(condition_holds("PHP_VERSION_ID > 80512"), Ok(false));
        assert_eq!(condition_holds("!extension_loaded('xdebug')"), Ok(true));
        assert_eq!(condition_holds("extension_loaded('xdebug')"), Ok(false));
        assert_eq!(
            condition_holds("version_compare(phpversion(), '8.0', '<')"),
            Ok(false)
        );
        assert_eq!(
            condition_holds("version_compare(phpversion(), '8.0', '>=');"),
            Ok(true)
        );
        assert_eq!(
            condition_holds("version_compare(phpversion(), '8.5.12-dev', 'gt')"),
            Ok(true)
        );
        assert_eq!(
            condition_holds(
                "!extension_loaded('xdebug') || (($r = new \\ReflectionExtension('xdebug')) && 1)"
            ),
            Ok(true)
        );
    }

    #[test]
    fn unsupported_terms_are_errors() {
        for c in [
            "function_exists('x')",
            "PHP_VERSION_ID ~ 1",
            "PHP_VERSION_ID > x",
            "version_compare(phpversion(), '8', 'zz')",
            "version_compare(x, '8', '<')",
            "version_compare(phpversion(), '8')",
            "extension_loaded('a') || function_exists('x')",
        ] {
            assert!(condition_holds(c).is_err(), "{c}");
        }
    }
}
