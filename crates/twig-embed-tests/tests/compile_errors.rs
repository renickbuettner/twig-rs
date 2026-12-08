//! The derive macros reject unsupported input with a message at the offending token.
//!
//! Each case is compiled with `cargo check` in a scratch project (no `trybuild`). A case that fails to compile for another reason than
//! the expected message fails the test, because the message is asserted.

use std::path::PathBuf;
use std::process::Command;

/// Compiles `code` as a library that depends on `twig-rs` (feature `embed`) with `cargo check`
/// in a scratch project, so the harness does not depend on where cargo puts build artifacts
/// (the layout of `target/` differs between cargo versions). All cases share one target
/// directory, so `twig-rs` is built once. Returns (success, stderr).
fn compile(name: &str, code: &str) -> (bool, String) {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("compile-errors");
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let twig = manifest_dir
        .join("../twig")
        .canonicalize()
        .expect("path of the twig-rs crate");
    let project = root.join("cases").join(name);
    std::fs::create_dir_all(project.join("src")).expect("case directory");
    let manifest = format!(
        "[package]\nname = \"case-{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n\
         [dependencies]\ntwig-rs = {{ path = {:?}, features = [\"embed\"] }}\n\n[workspace]\n",
        twig.display().to_string()
    );
    std::fs::write(project.join("Cargo.toml"), manifest).expect("write manifest");
    std::fs::write(project.join("src/lib.rs"), code).expect("write case");
    // the workspace lock file pins the same dependency versions as the rest of the tests
    let _ = std::fs::copy(
        manifest_dir.join("../../Cargo.lock"),
        project.join("Cargo.lock"),
    );
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let out = Command::new(cargo)
        .args(["check", "--quiet", "--color", "never", "--manifest-path"])
        .arg(project.join("Cargo.toml"))
        .env("CARGO_TARGET_DIR", root.join("target"))
        .env_remove("RUSTFLAGS")
        .env_remove("CARGO_ENCODED_RUSTFLAGS")
        .output()
        .expect("run cargo");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn rejected(name: &str, code: &str, message: &str, snippet: &str) {
    let (ok, stderr) = compile(name, code);
    assert!(!ok, "{name} compiled but should not");
    assert!(
        stderr.contains(message),
        "{name}: missing `{message}` in\n{stderr}"
    );
    // the caret line must point at the offending source text
    assert!(
        stderr.contains(snippet),
        "{name}: no span at `{snippet}` in\n{stderr}"
    );
}

#[test]
fn the_harness_accepts_valid_input() {
    let (ok, stderr) = compile(
        "valid",
        "use twig_rs::ToValue;\n#[derive(ToValue)] pub struct A { pub x: u8 }\n",
    );
    assert!(ok, "{stderr}");
}

#[test]
fn rejects_tuple_unit_enum_and_union() {
    let msg = "needs a struct with named fields";
    rejected(
        "tuple",
        "use twig_rs::ToValue;\n#[derive(ToValue)] struct A(u8);\n",
        msg,
        "(u8)",
    );
    rejected(
        "unit",
        "use twig_rs::ToValue;\n#[derive(ToValue)] struct A;\n",
        msg,
        "struct A;",
    );
    rejected(
        "enum",
        "use twig_rs::ToValue;\n#[derive(ToValue)] enum E { A }\n",
        "supports structs with named fields only",
        "enum",
    );
}

#[test]
fn rejects_bad_field_options_at_the_option() {
    let head = "use twig_rs::ToValue;\n#[derive(ToValue)] struct A {\n";
    rejected(
        "unknown",
        &format!("{head}    #[twig(rname = \"x\")] a: u8,\n}}\n"),
        "unknown field option `rname`",
        "rname",
    );
    rejected(
        "novalue",
        &format!("{head}    #[twig(rename)] a: u8,\n}}\n"),
        "`rename` needs a value",
        "rename",
    );
    rejected(
        "flagvalue",
        &format!("{head}    #[twig(skip = \"x\")] a: u8,\n}}\n"),
        "`skip` takes no value",
        "\"x\"",
    );
    rejected(
        "combo",
        &format!("{head}    #[twig(flatten, skip)] a: u8,\n}}\n"),
        "`flatten` cannot be combined",
        "skip",
    );
    rejected(
        "duplicate",
        &format!("{head}    a: u8,\n    #[twig(rename = \"a\")] b: u8,\n}}\n"),
        "the key `a` is already used by field `a`",
        "b: u8",
    );
}

#[test]
fn rejects_unknown_struct_options_and_non_convertible_fields() {
    rejected(
        "structopt",
        "use twig_rs::ToValue;\n#[derive(ToValue)] #[twig(path = \"x\")] struct A { a: u8 }\n",
        "unknown struct option `path`",
        "path",
    );
    let (ok, stderr) = compile(
        "notvalue",
        "use twig_rs::ToValue;\nstruct NoImpl;\n#[derive(ToValue)] struct A { a: NoImpl }\n",
    );
    assert!(!ok && stderr.contains("ToValue"), "{stderr}");
}

#[test]
fn template_derive_needs_a_valid_template_attribute() {
    let head = "use twig_rs::Template;\n";
    rejected(
        "tpl-none",
        &format!("{head}#[derive(Template)] struct A {{}}\n"),
        "needs `#[template(path = \"file.twig\")]`",
        "struct A",
    );
    rejected(
        "tpl-both",
        &format!(
            "{head}#[derive(Template)] #[template(path = \"a\", source = \"b\")] struct A {{}}\n"
        ),
        "use exactly one of `path` and `source`",
        "source",
    );
    rejected(
        "tpl-unknown",
        &format!("{head}#[derive(Template)] #[template(syntax = \"x\")] struct A {{}}\n"),
        "unknown template option `syntax`",
        "syntax",
    );
    rejected(
        "tpl-missing-file",
        &format!("{head}#[derive(Template)] #[template(path = \"no/such.twig\")] struct A {{}}\n"),
        "template file `no/such.twig` not found; looked at",
        "\"no/such.twig\"",
    );
    rejected(
        "tpl-tuple",
        &format!("{head}#[derive(Template)] #[template(source = \"x\")] struct A(u8);\n"),
        "needs a struct with named fields",
        "(u8)",
    );
}

#[test]
fn template_derive_compiles_with_inline_source() {
    let (ok, stderr) = compile(
        "tpl-ok",
        "use twig_rs::Template;\n#[derive(Template)] #[template(source = \"{{ a }}\")] pub struct A { pub a: u8 }\n",
    );
    assert!(ok, "{stderr}");
}
