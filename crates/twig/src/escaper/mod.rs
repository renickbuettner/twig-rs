//! `EscaperRuntime`: the escaping strategies.
//!
//! Only `html` is implemented so far; the other strategies are the next milestone and
//! report an unimplemented feature instead of guessing.

mod html;

pub use html::escape_html;

use crate::error::Error;
use crate::runtime::Call;
use crate::value::{Markup, Value, php};
use std::sync::Arc;

/// `EscaperRuntime::escape($string, $strategy, $charset, $autoescape)`.
pub(crate) fn escape_value(
    c: &Call<'_, '_>,
    value: &Value,
    strategy: &Value,
    autoescape: &Value,
) -> Result<Value, Error> {
    let acc = c.interp.environment_access();
    let strategy = php::to_php_string(&acc, strategy).map_err(Error::from)?;
    let auto = php::truthy(autoescape);
    let plain: String = match value {
        Value::Markup(m) => {
            if auto && m.is_safe_for(&strategy) {
                return Ok(value.clone());
            }
            m.content().to_owned()
        }
        Value::Str(s) => s.to_string(),
        Value::Object(o) => match acc.object_to_string(&**o) {
            Ok(s) => s,
            Err(_) => return Ok(value.clone()),
        },
        other => {
            if matches!(
                strategy.as_str(),
                "html" | "js" | "css" | "html_attr" | "html_attr_relaxed" | "url"
            ) {
                return Ok(other.clone());
            }
            php::to_php_string(&acc, other).map_err(Error::from)?
        }
    };
    if plain.is_empty() {
        return Ok(Value::str(""));
    }
    match strategy.as_str() {
        "html" => Ok(Value::from(escape_html(&plain))),
        "js" | "css" | "url" | "html_attr" | "html_attr_relaxed" => Err(Error::not_implemented(
            format!("escape strategy {strategy}"),
        )),
        other => Err(c.error(format!(
            "Invalid escaping strategy \"{other}\" (valid ones: \"html\", \"js\", \"url\", \"css\", \"html_attr\", \"html_attr_relaxed\")."
        ))),
    }
}

/// A `Markup` value from a string safe for every strategy.
pub fn markup(s: impl Into<String>) -> Value {
    Value::Markup(Arc::new(Markup::new(s)))
}
