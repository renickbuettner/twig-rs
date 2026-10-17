use super::super::util::to_array;
use crate::runtime::{Natives, Params};
use crate::value::{Array, Key, Value};

/// `array_merge`: integer keys are appended, string keys overwritten.
pub(super) fn register(n: &mut Natives) {
    n.filter("merge", Params::new().req("value").variadic(), |c, a| {
        let mut all = vec![a[0].clone()];
        if let Value::Array(rest) = &a[1] {
            all.extend(rest.values().cloned());
        }
        let mut out = Array::new();
        for (i, v) in all.iter().enumerate() {
            let Some(arr) = to_array(c, v) else {
                return Err(c.error(format!(
                    "The \"merge\" filter expects a sequence or a mapping, got \"{}\" for argument {}.",
                    v.type_name(),
                    i + 1
                )));
            };
            for (k, val) in arr.iter() {
                match k {
                    Key::Int(_) => out.push(val.clone()),
                    _ => out.insert(k.clone(), val.clone()),
                }
            }
        }
        Ok(Value::array(out))
    });
}
