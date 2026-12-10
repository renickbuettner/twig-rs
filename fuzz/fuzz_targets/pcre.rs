#![no_main]

use libfuzzer_sys::fuzz_target;
use twig_rs::env::Limits;
use twig_rs::{Array, Environment, Value};

fuzz_target!(|data: &[u8]| {
    if let Ok(input) = std::str::from_utf8(data) {
        let (pattern, subject) = match input.find(['\0', '\n']) {
            Some(index) => (&input[..index], &input[index + 1..]),
            None => (input, ""),
        };
        let mut env = Environment::new();
        env.set_limits(Limits {
            max_nesting: 32,
            max_steps: 2_000,
            max_output_bytes: 16_384,
            max_range_elements: 256,
            ..Limits::default()
        });
        if let Ok(template) = env.create_template("{{ s matches p }}") {
            let mut context = Array::new();
            context.insert_str("s", Value::str(subject));
            context.insert_str("p", Value::str(pattern));
            let _ = template.render(&context);
        }
    }
});
