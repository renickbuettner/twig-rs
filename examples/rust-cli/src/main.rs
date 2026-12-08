//! Renders `templates/page.twig` (inheritance + macro + include) from a struct: the struct is
//! the context (`#[derive(ToValue)]`) and knows its template (`#[derive(Template)]`).
use std::path::Path;
use twig_rs::{Environment, Error, Template, ToValue, Value};

#[derive(ToValue)]
struct Customer {
    name: String,
}

#[derive(ToValue)]
struct Item {
    name: &'static str,
    qty: u32,
    cents: u32,
}

/// `path` is looked up next to this file, then in `<crate>/templates/`: here the latter.
/// `extends`, `import` and `include` inside the template go through the environment's loader.
#[derive(Template)]
#[template(path = "page.twig")]
struct OrderPage {
    customer: Customer,
    items: Vec<Item>,
}

fn order() -> OrderPage {
    OrderPage {
        // `<Ada>` is escaped by the engine.
        customer: Customer {
            name: "<Ada> Lovelace".into(),
        },
        items: vec![
            Item {
                name: "Pen",
                qty: 3,
                cents: 250,
            },
            Item {
                name: "Notebook",
                qty: 2,
                cents: 1299,
            },
        ],
    }
}

fn environment() -> Result<Environment, Error> {
    // Templates live next to the code, whatever the current directory is.
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates");
    // Options, loader and directories in one chain (autoescape "html" is the default).
    // `strict_variables` turns a typo such as `{{ custmer.name }}` into an error.
    let mut env = Environment::builder()
        .templates_dir(dir)
        .strict_variables(true)
        .build()?;
    // Registration needs `&mut`: do it before the environment is shared.
    env.add_global("shop_name", Value::str("Tom & Jerry's"));
    Ok(env)
}

fn render() -> Result<String, Error> {
    order().render(&environment()?)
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
    use twig_rs::{context, testing};

    /// The same page without the derives: a context written by hand, template chosen by name.
    fn render_with_context() -> Result<String, Error> {
        let OrderPage { customer, items } = order();
        environment()?.render("page.twig", context! { customer, items })
    }

    #[test]
    fn renders_inheritance_macro_include_and_escapes() {
        let html = render().expect("render");
        assert!(html.contains("<h1>Tom &amp; Jerry&#039;s</h1>"), "{html}");
        assert!(html.contains("3 x 2,50 EUR"), "{html}");
        assert!(html.contains("Total: 33,48 EUR"), "{html}");
        assert!(html.contains("&lt;Ada&gt; Lovelace"), "{html}");
        assert!(!html.contains("<Ada>"));
    }

    #[test]
    fn derive_and_context_macro_render_the_same_page() {
        assert_eq!(
            render().expect("derive"),
            render_with_context().expect("context!")
        );
    }

    /// Syntax errors in any template of the project fail here, not at the first request.
    #[test]
    fn every_template_parses() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates");
        let checked = testing::check_templates(&environment().expect("env"), &dir)
            .unwrap_or_else(|e| panic!("{e}"));
        assert!(checked >= 4);
        testing::check_derived::<OrderPage>(&environment().expect("env")).expect("page.twig");
    }
}
