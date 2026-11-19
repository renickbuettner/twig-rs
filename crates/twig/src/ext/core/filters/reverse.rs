use super::super::util::{ensure_splittable, s, text, to_array};
use crate::runtime::{Natives, Params};
use crate::value::{Array, Key, Value, php};

/// `array_reverse`: string keys are kept, integer keys renumbered unless `preserve_keys`.
pub(super) fn register(n: &mut Natives) {
    n.filter(
        "reverse",
        Params::new().req("value").opt("preserve_keys", false),
        |c, a| {
            let preserve = php::truthy(&a[1]);
            if let Some(arr) = to_array(c, &a[0]) {
                let mut out = Array::new();
                for (k, v) in arr.iter().rev() {
                    match k {
                        Key::Int(_) if !preserve => out.push(v.clone()),
                        _ => out.insert(k.clone(), v.clone()),
                    }
                }
                return Ok(Value::array(out));
            }
            ensure_splittable(c, &a[0], "reverse")?;
            Ok(s(text(c, &a[0])?.chars().rev().collect()))
        },
    );
}
