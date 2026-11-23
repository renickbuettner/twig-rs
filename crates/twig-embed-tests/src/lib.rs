//! Call sites of the `embed` macros, used by the integration tests in `tests/`.

use twig_rs::embed::TemplateDir;
use twig_rs::loader::EmbeddedLoader;

pub mod sub;

/// The small fixture next to this crate's `src/`: `templates!` as a user writes it.
pub fn app_templates() -> TemplateDir {
    twig_rs::templates!("templates")
}

/// The complex-layout example: disk in debug builds, embedded in release builds.
pub fn complex_templates() -> TemplateDir {
    twig_rs::templates!("../../examples/complex-layout/templates")
}

/// The same directory, always embedded.
pub fn complex_embedded() -> EmbeddedLoader {
    twig_rs::embed_templates!("../../examples/complex-layout/templates")
}

/// Where the complex-layout templates live on disk (for the reference loader).
pub const COMPLEX_DIR: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../examples/complex-layout/templates"
);
