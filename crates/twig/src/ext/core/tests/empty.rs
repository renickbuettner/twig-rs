use crate::runtime::{Call, Natives, Params};
use crate::value::Value;

/// `CoreExtension::testEmpty()`.
pub(crate) fn is_empty(c: &Call<'_, '_>, v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::Bool(b) => !b,
        Value::Str(s) => s.is_empty(),
        Value::Array(a) => a.is_empty(),
        Value::Markup(m) => m.is_empty(),
        Value::Object(o) => {
            let acc = c.interp.environment_access();
            if let Some(n) = acc.count(&**o) {
                return n == 0;
            }
            if let Some(p) = acc.iterate(&**o) {
                return p.is_empty();
            }
            matches!(acc.object_to_string(&**o), Ok(s) if s.is_empty())
        }
        _ => false,
    }
}

pub(super) fn register(n: &mut Natives) {
    n.test("empty", Params::new().req("value"), |c, a| {
        Ok(Value::Bool(is_empty(c, &a[0])))
    });
}
