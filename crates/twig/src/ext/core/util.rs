//! Helpers shared by the native filters, functions and tests.

use crate::error::Error;
use crate::runtime::Call;
use crate::value::{Array, Key, Value, php};

/// `(string) $v` through the access chokepoint.
pub(crate) fn text(c: &Call<'_, '_>, v: &Value) -> Result<String, Error> {
    php::to_php_string(&c.interp.environment_access(), v).map_err(Error::from)
}

/// `is_iterable`: arrays and iterable objects.
pub(crate) fn is_iterable(c: &Call<'_, '_>, v: &Value) -> bool {
    match v {
        Value::Array(_) => true,
        Value::Object(o) => c.interp.environment_access().iterate(&**o).is_some(),
        _ => false,
    }
}

/// `iterator_to_array($v, true)` for iterables (keys normalised like PHP array keys).
pub(crate) fn to_array(c: &Call<'_, '_>, v: &Value) -> Option<Array> {
    match v {
        Value::Array(a) => Some((**a).clone()),
        Value::Object(o) => {
            let pairs = c.interp.environment_access().iterate(&**o)?;
            let mut a = Array::new();
            for (k, v) in pairs {
                if let Some(k) = Key::from_value(&k) {
                    a.insert(k, v);
                }
            }
            Some(a)
        }
        _ => None,
    }
}

/// Key/value pairs of an iterable, keys kept as values.
pub(crate) fn pairs(c: &Call<'_, '_>, v: &Value) -> Option<Vec<(Value, Value)>> {
    match v {
        Value::Array(a) => Some(a.iter().map(|(k, v)| (k.to_value(), v.clone())).collect()),
        Value::Object(o) => c.interp.environment_access().iterate(&**o),
        _ => None,
    }
}

/// `(int)` of an optional argument.
pub(crate) fn int_arg(v: &Value) -> i64 {
    php::to_int(v)
}

/// A string-returning filter result from `String`.
pub(crate) fn s(v: String) -> Value {
    Value::from(v)
}

/// `splitIntoCharacters()` on a string that is not valid UTF-8: PHP's `/./us` match fails.
pub(crate) fn ensure_splittable(c: &Call<'_, '_>, v: &Value, name: &str) -> Result<(), Error> {
    if v.is_invalid_utf8() {
        return Err(c.error(format!(
            "Unable to split the string passed to \"{name}\" into characters: Malformed UTF-8 characters, possibly incorrectly encoded."
        )));
    }
    Ok(())
}
