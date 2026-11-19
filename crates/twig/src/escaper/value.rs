//! `EscaperRuntime::escape($string, $strategy, $charset, $autoescape)` on template values.

use super::BUILTIN_STRATEGIES;
use crate::error::Error;
use crate::runtime::Call;
use crate::value::{Value, php};

pub(crate) fn escape_value(
    c: &Call<'_, '_>,
    value: &Value,
    strategy: &Value,
    charset: &Value,
    autoescape: &Value,
) -> Result<Value, Error> {
    let acc = c.interp.environment_access();
    let strategy = php::to_php_string(&acc, strategy).map_err(Error::from)?;
    let auto = php::truthy(autoescape);
    let runtime = c.interp.environment().escaper_runtime();
    let plain: String = match value {
        Value::Markup(m) => {
            if auto && m.is_safe_for(&strategy) {
                return Ok(value.clone());
            }
            m.content().to_owned()
        }
        Value::Str(s) => s.to_string(),
        Value::Object(o) if o.is_stringable() => {
            if auto && runtime.is_safe_class(o.type_name(), &o.parent_types(), &strategy) {
                return Ok(Value::from(
                    acc.object_to_string(&**o).map_err(Error::from)?,
                ));
            }
            acc.object_to_string(&**o).map_err(Error::from)?
        }
        other => {
            if BUILTIN_STRATEGIES.contains(&strategy.as_str()) {
                return Ok(other.clone());
            }
            php::to_php_string(&acc, other).map_err(Error::from)?
        }
    };
    if plain.is_empty() {
        return Ok(Value::str(""));
    }
    let charset = match charset {
        Value::Null => c.charset().to_owned(),
        v => match php::to_php_string(&acc, v).map_err(Error::from)? {
            s if s.is_empty() => c.charset().to_owned(),
            s => s,
        },
    };
    runtime
        .escape_str(&plain, &strategy, &charset)
        .map(Value::from)
        .map_err(|e| e.at_line(c.line))
}
