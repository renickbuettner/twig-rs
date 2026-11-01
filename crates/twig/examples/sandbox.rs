//! Render untrusted templates under an allow-list policy.
//!
//! Run with `cargo run -p twig-rs --example sandbox`.

use twig_rs::env::{Autoescape, EnvironmentOptions};
use twig_rs::loader::ArrayLoader;
use twig_rs::{Array, Environment, Sandbox, SecurityPolicy};

fn main() -> Result<(), String> {
    // Automatic escaping adds the `escape` filter, which the policy would have to allow too.
    let mut env = Environment::with_options(EnvironmentOptions {
        autoescape: Autoescape::Off,
        ..EnvironmentOptions::default()
    });
    env.set_loader(ArrayLoader::with_templates([
        ("ok.twig", "{% if true %}{{ 'user'|upper }}{% endif %}"),
        ("bad.twig", "{{ 'user'|lower }}"),
    ]));
    // Only `if` and the `upper` filter are allowed; everything else is a SecurityError.
    let policy = SecurityPolicy::new()
        .with_strict(true)
        .with_tags(&["if"])
        .with_filters(&["upper"]);
    let sandbox = Sandbox::new(env, policy)?;

    println!(
        "{}",
        sandbox
            .render("ok.twig", &Array::new())
            .map_err(|e| e.to_string())?
    );
    // USER
    let err = sandbox.render("bad.twig", &Array::new()).err();
    println!("{}", err.map(|e| e.to_string()).unwrap_or_default());
    // Filter "lower" is not allowed in "bad.twig" at line 1.
    Ok(())
}
