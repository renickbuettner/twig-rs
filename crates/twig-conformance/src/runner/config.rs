//! Fixture `--CONFIG--` sections and conditions.

use crate::phpdata;
use twig_rs::Value;
use twig_rs::env::{Autoescape, EnvironmentOptions};

/// The options `IntegrationTestCase` applies: `cache => false`, `strict_variables => true`,
/// the Twig defaults otherwise (autoescape `html`), then the fixture's `--CONFIG--`.
pub fn options_for(config: &str) -> Result<EnvironmentOptions, phpdata::Unsupported> {
    let mut options = EnvironmentOptions {
        strict_variables: true,
        ..EnvironmentOptions::default()
    };
    if config.trim().is_empty() {
        return Ok(options);
    }
    let Value::Array(map) = phpdata::parse(config)? else {
        return Err(phpdata::Unsupported("config is not an array".into()));
    };
    for (key, value) in map.iter() {
        match (key.to_string().as_str(), value) {
            ("strict_variables", Value::Bool(b)) => options.strict_variables = *b,
            ("debug", Value::Bool(b)) => options.debug = *b,
            ("autoescape", Value::Bool(false)) => options.autoescape = Autoescape::Off,
            ("autoescape", Value::Str(s)) if s.as_ref() == "name" => {
                options.autoescape = Autoescape::Name
            }
            ("autoescape", Value::Str(s)) => {
                options.autoescape = Autoescape::Strategy(s.to_string())
            }
            ("cache" | "use_yield" | "optimizations", _) => {}
            (other, _) => return Err(phpdata::Unsupported(format!("config option {other}"))),
        }
    }
    Ok(options)
}

/// Evaluates a `--CONDITION--`. Only version checks against the pinned PHP 8.5 oracle are supported.
pub fn condition_holds(condition: &str) -> Result<bool, phpdata::Unsupported> {
    let c = condition.trim().trim_end_matches(';').replace('\\', "");
    if let Some(rest) = c.strip_prefix("PHP_VERSION_ID") {
        let rest = rest.trim();
        for (op, f) in [
            (">=", (|a: i64, b: i64| a >= b) as fn(i64, i64) -> bool),
            ("<=", |a, b| a <= b),
            (">", |a, b| a > b),
            ("<", |a, b| a < b),
        ] {
            if let Some(n) = rest.strip_prefix(op)
                && let Ok(n) = n.trim().parse::<i64>()
            {
                return Ok(f(80_500, n));
            }
        }
    }
    Err(phpdata::Unsupported(format!("condition {condition}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options() {
        let o = options_for("return ['strict_variables' => false, 'autoescape' => 'js']")
            .map(|o| (o.strict_variables, o.autoescape));
        assert_eq!(o, Ok((false, Autoescape::Strategy("js".into()))));
        assert_eq!(
            options_for("").map(|o| o.autoescape),
            Ok(Autoescape::Strategy("html".into()))
        );
        assert_eq!(
            options_for("return ['autoescape' => false]").map(|o| o.autoescape),
            Ok(Autoescape::Off)
        );
        assert_eq!(
            options_for("return ['autoescape' => 'name']").map(|o| o.autoescape),
            Ok(Autoescape::Name)
        );
        assert!(options_for("return ['weird' => 1]").is_err());
    }

    #[test]
    fn conditions() {
        assert_eq!(condition_holds("\\PHP_VERSION_ID >= 80400"), Ok(true));
        assert_eq!(condition_holds("PHP_VERSION_ID < 80000"), Ok(false));
        assert!(condition_holds("function_exists('x')").is_err());
    }
}
