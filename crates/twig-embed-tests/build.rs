// The one line `embed_templates!` / release `templates!` need so that added and removed
// templates trigger a rebuild (changed files are tracked by rustc already). See docs/embedding.md.
fn main() {
    println!("cargo:rerun-if-changed=templates");
    println!("cargo:rerun-if-changed=../../examples/complex-layout/templates");
}
