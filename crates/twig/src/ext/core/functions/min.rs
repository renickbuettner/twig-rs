use super::super::util::pairs;
use crate::error::Error;
use crate::runtime::{Call, Natives, Params};
use crate::value::{Value, php};

/// The candidates of `min()`/`max()`: the elements of a single array argument, else the arguments.
pub(super) fn items(c: &Call<'_, '_>, args: &Value, name: &str) -> Result<Vec<Value>, Error> {
    let all: Vec<Value> = args
        .as_array()
        .map(|a| a.values().cloned().collect())
        .unwrap_or_default();
    let list = if all.len() == 1 {
        match pairs(c, &all[0]) {
            Some(p) => p.into_iter().map(|(_, v)| v).collect(),
            None => {
                return Err(Error::runtime(format!(
                    "An exception has been thrown during the rendering of a template (\"{name}(): Argument #1 ($value) must be of type array, {} given\").",
                    all[0].type_name()
                )));
            }
        }
    } else {
        all
    };
    if list.is_empty() {
        return Err(Error::runtime(format!(
            "An exception has been thrown during the rendering of a template (\"{name}(): Argument #1 ($value) must contain at least one element\")."
        )));
    }
    Ok(list)
}

pub(super) fn register(n: &mut Natives) {
    n.function("min", Params::new().variadic(), |c, a| {
        let list = items(c, &a[0], "min")?;
        let acc = c.interp.environment_access();
        let mut best: Option<Value> = None;
        for v in list {
            best = Some(match best {
                None => v,
                Some(b) => {
                    if php::compare(&acc, &v, &b).map_err(Error::from)? < 0 {
                        v
                    } else {
                        b
                    }
                }
            });
        }
        Ok(best.unwrap_or(Value::Null))
    });
}
