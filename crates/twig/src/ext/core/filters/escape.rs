use crate::escaper;
use crate::runtime::{Natives, Params};
use crate::value::Value;

/// `escape` / `e` (`EscaperRuntime::escape()`).
pub(super) fn register(n: &mut Natives) {
    let params = || {
        Params::new()
            .req("value")
            .opt("strategy", "html")
            .opt("charset", Value::Null)
            .opt("auto_escape", false)
    };
    for name in ["escape", "e"] {
        n.filter(name, params(), |c, a| {
            escaper::escape_value(c, &a[0], &a[1], &a[2], &a[3])
        });
    }
}
