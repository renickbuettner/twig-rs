#![no_main]

use libfuzzer_sys::fuzz_target;
use twig_rs::env::Limits;
use twig_rs::{Array, Environment, Sandbox, SecurityPolicy, Value};

fuzz_target!(|data: &[u8]| {
    if let Ok(source) = std::str::from_utf8(data) {
        let mut env = Environment::new();
        env.set_limits(Limits {
            max_nesting: 32,
            max_steps: 2_000,
            max_output_bytes: 16_384,
            max_range_elements: 256,
            ..Limits::default()
        });
        let policy = SecurityPolicy::new().with_strict(true).with_filters(&[
            "escape",
            "upper",
            "lower",
            "format",
            "number_format",
            "replace",
            "slug",
        ]);
        if let Ok(sandbox) = Sandbox::new(env, policy) {
            let mut context = Array::new();
            context.insert_str("name", Value::str("Twig"));
            context.insert_str("count", Value::Int(3));
            if let Ok(template) = sandbox.create_template(source, Some("fuzz.twig")) {
                let _ = template.render(&context);
            }
        }
    }
});
