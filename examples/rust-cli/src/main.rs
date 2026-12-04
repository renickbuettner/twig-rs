//! Renders `templates/page.twig` (inheritance + macro + include) with a context built in Rust.
use std::path::Path;
use twig_rs::{Environment, Error, Value, context};

fn render() -> Result<String, Error> {
    // Templates live next to the code, whatever the current directory is.
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates");
    // Options, loader and directories in one chain (autoescape "html" is the default).
    let mut env = Environment::builder().templates_dir(dir).build()?;
    // Registration needs `&mut`: do it before the environment is shared.
    env.add_global("shop_name", Value::str("Tom & Jerry's"));

    // `<Ada>` is escaped by the engine.
    let ctx = context! {
        "customer" => { "name" => "<Ada> Lovelace" },
        "items" => [
            { "name" => "Pen", "qty" => 3, "cents" => 250 },
            { "name" => "Notebook", "qty" => 2, "cents" => 1299 },
        ],
    };
    env.render("page.twig", ctx) // `&ctx` works too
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
