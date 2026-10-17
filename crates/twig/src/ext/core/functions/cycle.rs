use crate::runtime::{Natives, Params};
use crate::value::{Value, php};

pub(super) fn register(n: &mut Natives) {
    n.function(
        "cycle",
        Params::new().req("values").req("position"),
        |c, a| {
            let Value::Array(arr) = &a[0] else {
                return Err(c.error(
                    "The \"cycle\" function expects an array or \"ArrayAccess\" as first argument.",
                ));
            };
            if arr.is_empty() {
                return Err(c.error("The \"cycle\" function expects a non-empty sequence."));
            }
            let pos = php::to_int(&a[1]);
            let idx = pos.checked_rem(arr.len() as i64).unwrap_or(0);
            let key = crate::value::Key::Int(idx);
            Ok(arr
                .get(&key)
                .cloned()
                .or_else(|| {
                    arr.get_index(idx.unsigned_abs() as usize)
                        .map(|(_, v)| v.clone())
                })
                .unwrap_or(Value::Null))
        },
    );
}
