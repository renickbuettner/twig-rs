#![no_main]

use libfuzzer_sys::fuzz_target;
use twig_rs::Environment;
use twig_rs::env::Limits;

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
        let _ = env.create_template(source);
    }
});
