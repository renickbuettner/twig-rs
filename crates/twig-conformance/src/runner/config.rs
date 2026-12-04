//! Fixture `--CONFIG--` sections and conditions.

use crate::phpdata;
use twig_rs::Value;
use twig_rs::env::{Autoescape, EnvironmentOptions};

/// The options `IntegrationTestCase` applies: `cache => false`, `strict_variables => true`,
/// the Twig defaults otherwise (autoescape `html`), then the fixture's `--CONFIG--`.
pub fn options_for(config: &str) -> Result<EnvironmentOptions, phpdata::Unsupported> {
    let mut options = EnvironmentOptions {
        strict_variables: true,
        // Opt-in engine options: `TWIG_CONFORMANCE_RELATIVE_NAMES=1` / `..._AUTO_RELOAD=1`
        // rerun the whole suite with them on (results must not change).
        relative_template_names: std::env::var_os("TWIG_CONFORMANCE_RELATIVE_NAMES").is_some(),
        auto_reload: std::env::var_os("TWIG_CONFORMANCE_AUTO_RELOAD").is_some(),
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
}
