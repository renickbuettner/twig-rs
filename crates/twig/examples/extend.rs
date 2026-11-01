//! Add a filter, a function and a test with an extension.
//!
//! Run with `cargo run -p twig-rs --example extend`.

use twig_rs::env::{Extension, Filter, Function, Test};
use twig_rs::loader::ArrayLoader;
use twig_rs::runtime::{Natives, Params};
use twig_rs::{Array, Environment, Value};

/// Numbers arrive as `Int` or `Float` values (or numeric strings).
fn number(v: &Value) -> f64 {
    match v {
        Value::Int(i) => *i as f64,
        Value::Float(f) => *f,
        Value::Str(s) => s.parse().unwrap_or(0.0),
        _ => 0.0,
    }
}

/// An extension declares its callables (names and options) and supplies their bodies.
struct Shop;

impl Extension for Shop {
    fn name(&self) -> &str {
        "shop"
    }

    fn filters(&self) -> Vec<Filter> {
        vec![Filter::new("money")]
    }

    fn functions(&self) -> Vec<Function> {
        vec![Function::new("greet")]
    }

    fn tests(&self) -> Vec<Test> {
        vec![Test::new("free")]
    }

    fn globals(&self) -> Vec<(String, Value)> {
        vec![("shop_name".to_owned(), Value::str("Twig Shop"))]
    }

    fn register_natives(&self, natives: &mut Natives) {
        // Parameter names make `{{ 5|money(currency='USD') }}` work; `opt` gives the default.
        natives.filter(
            "money",
            Params::new().req("value").opt("currency", "EUR"),
            |_, args| {
                let amount = number(&args[0]);
                let currency = args[1].as_str().unwrap_or("EUR");
                Ok(Value::from(format!("{amount:.2} {currency}")))
            },
        );
        natives.function("greet", Params::new().req("name"), |_, args| {
            Ok(Value::from(format!(
                "Hello {}",
                args[0].as_str().unwrap_or("you")
            )))
        });
        natives.test("free", Params::new().req("value"), |_, args| {
            Ok(Value::Bool(number(&args[0]) == 0.0))
        });
    }
}

fn main() -> Result<(), String> {
    let mut env = Environment::new();
    env.add_extension(Shop)?;
    env.set_loader(ArrayLoader::with_templates([(
        "t.twig",
        "{{ shop_name }}: {{ 5|money }} / {{ 5|money(currency='USD') }} / {{ greet('Ada') }} / {{ 0 is free ? 'free' : 'paid' }}",
    )]));
    let out = env
        .render("t.twig", &Array::new())
        .map_err(|e| e.to_string())?;
    println!("{out}");
    // Twig Shop: 5.00 EUR / 5.00 USD / Hello Ada / free
    Ok(())
}
