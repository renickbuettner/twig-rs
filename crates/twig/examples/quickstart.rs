//! Render templates from memory and from a directory.
//!
//! Run with `cargo run -p twig-rs --example quickstart`.

use twig_rs::loader::{ArrayLoader, ChainLoader, FilesystemLoader};
use twig_rs::{Array, Environment, Value};

fn main() -> Result<(), twig_rs::Error> {
    // Templates held in memory (tests, small tools)
    let mut env = Environment::new();
    env.set_loader(ArrayLoader::with_templates([
        ("base.twig", "<h1>{% block title %}{% endblock %}</h1>"),
        (
            "hello.twig",
            "{% extends 'base.twig' %}{% block title %}Hello {{ name|title }}!{% endblock %}",
        ),
    ]));

    let mut context = Array::new();
    context.insert_str("name", Value::str("fabien"));
    println!("{}", env.render("hello.twig", &context)?);
    // <h1>Hello Fabien!</h1>

    // Directories, with an `@admin` namespace, chained behind the in-memory templates
    let dir = std::env::temp_dir().join("twig-rs-quickstart");
    std::fs::create_dir_all(dir.join("admin"))
        .map_err(|e| twig_rs::Error::loader(e.to_string()))?;
    std::fs::write(dir.join("admin/index.twig"), "admin: {{ 1 + 2 }}")
        .map_err(|e| twig_rs::Error::loader(e.to_string()))?;
    let files = FilesystemLoader::empty(None);
    files.add_path(&dir.join("admin").to_string_lossy(), "admin")?;

    let chain = ChainLoader::new();
    chain.add_loader(ArrayLoader::with_templates([("greeting.twig", "hi")]));
    chain.add_loader(files);
    env.set_loader(chain);
    println!("{}", env.render("@admin/index.twig", &Array::new())?);
    // admin: 3
    let _ = std::fs::remove_dir_all(dir);
    Ok(())
}
