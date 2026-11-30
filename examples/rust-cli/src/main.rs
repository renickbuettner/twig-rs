//! Renders `templates/page.twig` (inheritance + macro + include) with a context built in Rust.
use std::path::Path;
use twig_rs::loader::FilesystemLoader;
use twig_rs::{Array, Environment, Error, Value};

/// An item as a Twig mapping.
fn item(name: &str, qty: i64, cents: i64) -> Value {
    let mut a = Array::new();
    a.insert_str("name", Value::str(name));
    a.insert_str("qty", Value::from(qty));
    a.insert_str("cents", Value::from(cents));
    Value::array(a)
}

fn render() -> Result<String, Error> {
    // Templates live next to the code, whatever the current directory is.
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates");
    let mut env = Environment::new(); // autoescape "html" is the default
    env.set_loader(FilesystemLoader::new([dir.to_string_lossy()], None)?);
    env.add_global("shop_name", Value::str("Tom & Jerry's"));

    let mut customer = Array::new();
    customer.insert_str("name", Value::str("<Ada> Lovelace")); // escaped by the engine
    let mut ctx = Array::new();
    ctx.insert_str("customer", Value::array(customer));
    ctx.insert_str(
        "items",
        Value::list([item("Pen", 3, 250), item("Notebook", 2, 1299)]),
    );
    env.render("page.twig", &ctx)
}

fn main() {
    match render() {
        Ok(html) => print!("{html}"),
        Err(e) => {
            eprintln!("template error: {e}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_inheritance_macro_include_and_escapes() {
        let html = render().expect("render");
        assert!(html.contains("<h1>Tom &amp; Jerry&#039;s</h1>"), "{html}");
        assert!(html.contains("3 x 2,50 EUR"), "{html}");
        assert!(html.contains("Total: 33,48 EUR"), "{html}");
        assert!(html.contains("&lt;Ada&gt; Lovelace"), "{html}");
        assert!(!html.contains("<Ada>"));
    }
}
