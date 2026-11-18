use super::super::util::text;
use crate::error::ErrorKind;
use crate::runtime::{Natives, Params};
use crate::value::{Value, php};

/// `source(name, ignore_missing = false)`: the raw template code.
pub(super) fn register(n: &mut Natives) {
    n.function(
        "source",
        Params::new().req("name").opt("ignore_missing", false),
        |c, a| {
            let name = text(c, &a[0])?;
            match c.interp.environment().template_source(&name) {
                Ok(code) => Ok(Value::from(code)),
                Err(e) if e.kind() == ErrorKind::Loader && php::truthy(&a[1]) => Ok(Value::str("")),
                Err(e) => Err(e),
            }
        },
    );
}
