//! Callable host objects (`Object::invoke`) work wherever an arrow function does.

use std::any::Any;
use twig_rs::env::EnvironmentOptions;
use twig_rs::loader::ArrayLoader;
use twig_rs::{Array, Environment, Error, Object, Value};

#[derive(Debug)]
struct Doubler;

impl Object for Doubler {
    fn type_name(&self) -> &str {
        "Doubler"
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn invoke(&self, args: &[Value]) -> Option<Result<Value, Error>> {
        Some(match args.first() {
            Some(Value::Int(n)) => Ok(Value::Int(n * 2)),
            _ => Err(Error::runtime("expected an int")),
        })
    }
}

fn render(code: &str, f: Value) -> Result<String, Error> {
    let mut env = Environment::with_options(EnvironmentOptions::default());
    env.set_loader(ArrayLoader::with_templates([("t", code)]));
    let mut ctx = Array::new();
    ctx.insert_str("f", f);
    env.render("t", &ctx)
}

#[test]
fn map_accepts_a_callable_object() {
    let out = render(
        "{{ [1, 2, 3]|map(f)|join(',') }}",
        Value::Object(std::sync::Arc::new(Doubler)),
    );
    assert_eq!(out.unwrap_or_default(), "2,4,6");
}

#[test]
fn errors_from_the_object_get_the_call_line() {
    let out = render(
        "{{ ['a']|map(f)|join(',') }}",
        Value::Object(std::sync::Arc::new(Doubler)),
    );
    let e = out.expect_err("fails");
    assert!(e.to_string().contains("expected an int"), "{e}");
    assert_eq!(e.template_line(), Some(1));
}

#[test]
fn non_callable_objects_still_report_the_old_error() {
    #[derive(Debug)]
    struct Plain;
    impl Object for Plain {
        fn type_name(&self) -> &str {
            "Plain"
        }
        fn as_any(&self) -> &dyn Any {
            self
        }
    }
    let out = render(
        "{{ [1]|map(f)|join(',') }}",
        Value::Object(std::sync::Arc::new(Plain)),
    );
    assert!(
        out.expect_err("fails")
            .to_string()
            .contains("not a closure")
    );
}
