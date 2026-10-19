use crate::error::Error;
use crate::runtime::{Natives, Params};
use crate::value::{Array, Value, php};

fn mapping(c: &crate::runtime::Call<'_, '_>, v: &Value) -> Result<Array, Error> {
    match v {
        Value::Array(a) => Ok((**a).clone()),
        other => Err(c.error(format!(
            "An exception has been thrown during the rendering of a template (\"array_merge(): Argument #2 must be of type array, {} given\").",
            other.type_name()
        ))),
    }
}

/// `include(template, variables = {}, with_context = true, ignore_missing = false, sandboxed = false)`.
pub(super) fn register(n: &mut Natives) {
    n.function(
        "include",
        Params::new()
            .req("template")
            .opt("variables", Value::array(Array::new()))
            .opt("with_context", true)
            .opt("ignore_missing", false)
            .opt("sandboxed", false),
        |c, a| {
            if php::truthy(&a[4]) {
                return Err(Error::not_implemented("sandboxed include"));
            }
            render(c, &a[0], &a[1], php::truthy(&a[2]), php::truthy(&a[3]))
        },
    );
    n.function(
        "include_only",
        Params::new()
            .req("template")
            .opt("variables", Value::array(Array::new()))
            .opt("ignore_missing", false),
        |c, a| render(c, &a[0], &a[1], false, php::truthy(&a[2])),
    );
}

fn render(
    c: &mut crate::runtime::Call<'_, '_>,
    template: &Value,
    variables: &Value,
    with_context: bool,
    ignore_missing: bool,
) -> Result<Value, Error> {
    let vars = mapping(c, variables)?;
    let line = c.line;
    let scope = &mut *c.scope;
    let ((), out) = c.interp.capture(|i| {
        i.include_into_output(
            template,
            Some(vars),
            !with_context,
            ignore_missing,
            scope,
            line,
        )
    })?;
    Ok(if out.is_empty() {
        Value::str("")
    } else {
        Value::Markup(std::sync::Arc::new(crate::value::Markup::new(out)))
    })
}
