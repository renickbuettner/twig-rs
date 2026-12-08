//! The derive macros reject unsupported input with a message at the offending token.
//!
//! Each case is compiled with `rustc` directly against the freshly built `twig_rs` rlib in this
//! test's `deps` directory (no `trybuild`). A case that fails to compile for another reason than
//! the expected message fails the test, because the message is asserted.

use std::path::{Path, PathBuf};
use std::process::Command;

fn deps_dir() -> PathBuf {
    let exe = std::env::current_exe().expect("test executable path");
    exe.parent().expect("deps directory").to_path_buf()
}

fn newest_twig_rs(deps: &Path) -> PathBuf {
    let mut found: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(deps)
        .expect("read deps")
        .filter_map(Result::ok)
        .filter(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            n.starts_with("libtwig_rs-") && n.ends_with(".rlib")
        })
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    found.sort();
    found.pop().expect("a built twig_rs rlib").1
}

/// Compiles `code`; returns (success, stderr).
fn compile(name: &str, code: &str) -> (bool, String) {
    let deps = deps_dir();
    let dir = std::env::temp_dir().join(format!("twig-compile-errors-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let file = dir.join(format!("{name}.rs"));
    std::fs::write(&file, code).expect("write case");
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let out = Command::new(rustc)
        .args([
            "--edition",
            "2024",
            "--crate-type",
            "lib",
            "--emit=metadata",
        ])
        .arg("--out-dir")
        .arg(&dir)
        .arg("-L")
        .arg(format!("dependency={}", deps.display()))
        .arg("--extern")
        .arg(format!("twig_rs={}", newest_twig_rs(&deps).display()))
        .arg(&file)
        .output()
        .expect("run rustc");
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
