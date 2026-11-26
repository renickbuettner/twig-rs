//! Debug and release produce identical output for examples/complex-layout/templates.
//!
//! The templates are rendered through the disk loader, the embedded loader and `templates!`
//! (disk under `cargo test`, embedded under `cargo test --release`). Running the suite in both
//! profiles therefore shows that both builds print the same bytes.

mod support;

use twig_embed_tests::{COMPLEX_DIR, complex_embedded, complex_templates};
use twig_rs::loader::{FilesystemLoader, Loader};
use twig_rs::{Array, Environment};

fn render(loader: impl Loader + 'static, data: &Array) -> String {
    let mut env = Environment::new();
    env.set_loader(loader);
    env.render("pages/articles.twig", data).expect("render")
}

fn disk() -> FilesystemLoader {
    FilesystemLoader::new([COMPLEX_DIR], None).expect("fixture directory")
}

fn data(size: &str) -> Array {
    support::json::load(&format!(
        "{}/../../examples/complex-layout/data/{size}.json",
        env!("CARGO_MANIFEST_DIR")
    ))
}

#[test]
fn disk_embedded_and_macro_render_the_same_bytes() {
    for size in ["small", "medium"] {
        let ctx = data(size);
        let reference = render(disk(), &ctx);
        assert!(reference.len() > 1000, "{size}: suspiciously short output");
        assert_eq!(
            render(complex_embedded(), &ctx),
            reference,
            "{size}: embedded"
        );
        assert_eq!(
            render(complex_templates(), &ctx),
            reference,
            "{size}: templates!"
        );
    }
}

#[test]
fn templates_macro_follows_the_build_profile() {
    assert_eq!(complex_templates().is_embedded(), !cfg!(debug_assertions));
}

#[test]
fn embedded_table_matches_the_directory() {
    let mut on_disk = Vec::new();
    collect(std::path::Path::new(COMPLEX_DIR), "", &mut on_disk);
    on_disk.sort();
    let embedded: Vec<&str> = complex_embedded().names().collect();
    assert_eq!(embedded, on_disk);
    assert!(embedded.contains(&"layouts/listing.twig"));
    assert!(embedded.iter().all(|n| !n.contains('\\')));
    assert!(
        embedded.windows(2).all(|w| w[0] < w[1]),
        "sorted for binary search"
    );
}

fn collect(dir: &std::path::Path, prefix: &str, out: &mut Vec<String>) {
    for entry in std::fs::read_dir(dir).expect("dir") {
        let entry = entry.expect("entry");
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        if entry.path().is_dir() {
            collect(&entry.path(), &format!("{name}/"), out);
        } else if name.ends_with(".twig") {
            out.push(name);
        }
    }
}
