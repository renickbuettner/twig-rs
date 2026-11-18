//! Runtime bodies for the callables of `TwigTestExtension` (`IntegrationTest.php`).

use twig_rs::escaper::escape_html;
use twig_rs::runtime::{Call, Natives, Params};
use twig_rs::value::php;
use twig_rs::{Error, Value};

fn text(c: &Call<'_, '_>, v: &Value) -> Result<String, Error> {
    php::to_php_string(&c.interp.environment_access(), v).map_err(Error::from)
}

fn wildcard(c: &Call<'_, '_>, i: usize) -> String {
    c.wildcards.get(i).cloned().unwrap_or_default()
}

/// `str_replace("\n", "$sep\n", $value ?? '')`.
fn nl2br(value: &str, sep: &str) -> String {
    value.replace('\n', &format!("{sep}\n"))
}

/// Registers the fixture extension's native implementations.
pub fn register(n: &mut Natives) {
    // Class constants the fixtures reference (`Twig\\Tests\\TwigTestFoo::BAR_NAME`).
    n.filter("§", Params::new().req("value"), |c, a| {
        Ok(Value::from(format!("§{}§", text(c, &a[0])?)))
    });
    n.function("§", Params::new().req("value"), |c, a| {
        Ok(Value::from(format!("§{}§", text(c, &a[0])?)))
    });
    n.filter(
        "escape_and_nl2br",
        Params::new().req("value").opt("sep", "<br />"),
        |c, a| {
            let escaped = escape_html(&text(c, &a[0])?);
            Ok(Value::from(nl2br(&escaped, &text(c, &a[1])?)))
        },
    );
    n.filter(
        "nl2br",
        Params::new().req("value").opt("sep", "<br />"),
        |c, a| Ok(Value::from(nl2br(&text(c, &a[0])?, &text(c, &a[1])?))),
    );
    for name in ["escape_something", "preserves_safety"] {
        n.filter(name, Params::new().req("value"), |c, a| {
            Ok(Value::from(text(c, &a[0])?.to_uppercase()))
        });
    }
    for name in ["static_call_string", "static_call_array"] {
        n.filter(name, Params::new().req("value"), |c, a| {
            Ok(Value::from(format!("*{}*", text(c, &a[0])?)))
        });
        n.function(name, Params::new().req("value"), |c, a| {
            Ok(Value::from(format!("*{}*", text(c, &a[0])?)))
        });
    }
    for name in ["magic_call", "magic_call_closure"] {
        n.filter(name, Params::new().req("value"), |c, a| {
            Ok(Value::from(format!("magic_{}", text(c, &a[0])?)))
        });
    }
    for name in ["magic_call_string", "magic_call_array"] {
        n.filter(name, Params::new().req("value"), |c, a| {
            Ok(Value::from(format!("static_magic_{}", text(c, &a[0])?)))
        });
    }
    n.filter("not", Params::new().req("value"), |c, a| {
        Ok(Value::from(format!("not {}", text(c, &a[0])?)))
    });
    n.filter("anon_foo", Params::new().req("name"), |c, a| {
        Ok(Value::from(format!("*{}*", text(c, &a[0])?)))
    });
    n.function("anon_foo", Params::new().req("name"), |c, a| {
        Ok(Value::from(format!("*{}*", text(c, &a[0])?)))
    });
    n.filter("*_path", Params::new().req("item"), |c, a| {
        Ok(Value::from(format!(
            "{}/{}",
            wildcard(c, 0),
            text(c, &a[0])?
        )))
    });
    n.function("*_path", Params::new().req("item"), |c, a| {
        Ok(Value::from(format!(
            "{}/{}",
            wildcard(c, 0),
            text(c, &a[0])?
        )))
    });
    n.filter("*_foo_*_bar", Params::new().req("item"), |c, a| {
        Ok(Value::from(format!(
            "{}/{}/{}",
            wildcard(c, 0),
            wildcard(c, 1),
            text(c, &a[0])?
        )))
    });
    n.function("*_foo_*_bar", Params::new().req("item"), |c, a| {
        Ok(Value::from(format!(
            "{}/{}/{}",
            wildcard(c, 0),
            wildcard(c, 1),
            text(c, &a[0])?
        )))
    });
    for name in ["safe_br", "unsafe_br"] {
        n.function(name, Params::new(), |_, _| Ok(Value::str("<br />")));
    }
    n.function("deprecated_function", Params::new(), |_, _| {
        Ok(Value::str("foo"))
    });
    n.test("multi word", Params::new().req("value"), |c, a| {
        Ok(Value::Bool(text(c, &a[0])?.contains(' ')))
    });
    n.test("test_*", Params::new().req("item"), |c, a| {
        Ok(Value::Bool(Value::from(wildcard(c, 0)) == a[0]))
    });
}
