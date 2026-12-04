# Templates next to the code (feature `embed`)

Rust has no decorators, so "this file belongs to this code" is spelled with macros. `twig-rs` has an optional feature
`embed` (off by default; the wasm builds never enable it) that adds three call-site macros and a loader. Without the
feature you only get the plain [`EmbeddedLoader`](#embeddedloader-without-macros) type (a few hundred bytes of code, no
dependency, no proc macro).

```toml
[dependencies]
twig-rs = { path = "...", features = ["embed"] }   # one line; twig-embed comes with it
```

## Call sites (copy and paste)

### 1. A directory of templates: `templates!`

```rust
use twig_rs::Environment;

let mut env = Environment::new();
env.set_loader(twig_rs::templates!("templates"));   // <crate root>/templates
let html = env.render("pages/home.twig", &context)?;
```

- The path is relative to the crate that contains the call (its `CARGO_MANIFEST_DIR`, the directory of `Cargo.toml`),
  so `templates/` next to `src/` is the usual place. `"../../examples/x"` also works.
- **Debug builds** (`debug_assertions` on, plain `cargo run` / `cargo test`): read from disk through
  `FilesystemLoader`; a changed file is read again on the next load, no rebuild.
- **Release builds**: every `*.twig` file below the directory is compiled into the binary (`EmbeddedLoader`, binary
  search, no file access at run time).
- Both give a `twig_rs::embed::TemplateDir` (one concrete type, so it fits in a struct field) and the **same names**:
  the path relative to the directory with `/` separators, so `{% extends "layouts/base.twig" %}` and
  `{% include "partials/note.twig" %}` behave identically in both modes.
- The literal must be a plain string literal (the proc macro sees unexpanded tokens, so `concat!`/`env!` do not work).

### 2. Always embedded: `embed_templates!`

```rust
let loader: twig_rs::loader::EmbeddedLoader = twig_rs::embed_templates!("templates");
```

Same table as release `templates!`, in every profile. Use it for tests that must not depend on the working copy, or for
binaries that are always built in debug.

### 3. One file next to the Rust file: `template!`

```rust
// src/mail/mod.rs, with src/mail/welcome.twig next to it
use twig_rs::loader::ArrayLoader;

pub fn loader() -> ArrayLoader {
    ArrayLoader::with_templates([
        twig_rs::template!("welcome.twig"),                          // registered as "welcome.twig"
        twig_rs::template!("signature.twig" as "partials/sig.twig"), // registered as "partials/sig.twig"
    ])
}
```

`template!("file")` expands to the pair `("file", include_str!("file"))`; the path is resolved like `include_str!`,
relative to the **calling source file**. The registered name is the literal as written, or what follows `as`. It is
plain `include_str!`, so editing the file rebuilds the crate (also in debug builds) and a removed file is a compile
error. Combine freely: `ChainLoader` over `templates!(..)` and an `ArrayLoader` of `template!` pairs.

### `EmbeddedLoader` without macros

```rust
use twig_rs::loader::EmbeddedLoader;

static TEMPLATES: &[(&str, &str)] = &[
    ("base.twig", include_str!("base.twig")),
    ("page.twig", include_str!("page.twig")),
]; // sorted by name: binary search; unsorted tables still work (linear scan)
env.set_loader(EmbeddedLoader::new(TEMPLATES));
```

Lookup is a binary search on the name (no allocation for a canonical name; `\`, `./`, `//` and `..` are normalised on a
miss, like `FilesystemLoader` does). `Loader::source` borrows the static text (`Source::from_static`): it allocates the
shared `Source` handle but copies neither code nor name. `cache_key` is `name:<xxh3 of the code>`.

## Verified facts

Everything below was run in a scratch two-crate workspace (`lib` exporting `macro_rules!` and using `twig-embed`; `app`
with `src/main.rs`, `src/sub/mod.rs`, `templates/`), rustc 1.99 stable, on Linux. Nothing here needs nightly.

### (a) Which file does `include_str!` resolve against inside a `macro_rules!` of another crate?

```rust
// lib: #[macro_export] macro_rules! inc { ($p:literal) => { include_str!($p) }; }
// app/src/sub/mod.rs:  lib::inc!("page.txt")   and   include_str!("page.txt")
```

`cargo run`: both resolve to **`app/src/sub/page.txt`**. The path is relative to the source file of the *call site of
the macro* (`src/sub/mod.rs`), not to the file that defines the macro (`lib/src/lib.rs`), and a `src/page.txt` next to
`main.rs` is not used. This is what makes `template!("page.twig")` read like `include_str!`.

### (b) `env!("CARGO_MANIFEST_DIR")` and `cfg!(debug_assertions)` inside an exported macro

`lib` is built with `debug-assertions = false` through a `[profile.dev.package.lib]` override in the *workspace root*
(a profile section in a member's `Cargo.toml` is ignored by cargo), `app` keeps the dev default:

| expression | where it expands | `cargo run` | `cargo run --release` |
|---|---|---|---|
| `lib::manifest!()` = `env!("CARGO_MANIFEST_DIR")` | in the macro | `.../app` (the caller) | - |
| `lib::lib_manifest()` (same `env!` in a function of `lib`) | in `lib` | `.../lib` | - |
| `lib::dbg_on!()` = `cfg!(debug_assertions)` | in the macro | **true** (caller) | false |
| `lib::lib_dbg()` (function of `lib`) | in `lib` | false (lib override) | false |

So both are evaluated for the **caller's** crate when they sit in a `macro_rules!` body (the expansion is compiled in the
caller), and for the defining crate when they sit in a plain function. That is why the macros are `macro_rules!` and the
profile decision is made at the call site. A function in `twig-rs` that tested `cfg!(debug_assertions)` would see the
profile of `twig-rs`, which can differ through profile overrides.

`templates!` uses `#[cfg(debug_assertions)] let dir = ...; #[cfg(not(debug_assertions))] let dir = ...;` instead of
`if cfg!(..)`, because `cfg!` still compiles both branches: the disk branch costs nothing in release, and in debug the
proc macro does not even run, so it does not walk the directory or record dependencies.

### (c) Enumerating a directory needs a proc macro: `crates/twig-embed`

`macro_rules!` cannot list a directory. `twig-embed` is a proc-macro crate with **no dependencies** (`cargo tree -p
twig-embed` shows only itself; only `proc_macro` from std, no `syn`, `quote`, `proc-macro2`). `embed_dir!("templates")`:

1. takes the single string literal from the `TokenStream` by hand (`"..."` or `r"..."`; `\\` and `\"` escapes);
2. joins it to `CARGO_MANIFEST_DIR` of the crate being compiled (the proc macro runs inside the caller's rustc
   invocation, so the variable is the caller's);
3. walks the directory (symlinks followed, non-UTF-8 names skipped), keeps `*.twig`, names them relative with `/`;
4. sorts by name (byte order, the order the binary search needs; sorting the full names, not per directory);
5. emits `&[("a.twig", include_str!("/abs/a.twig")), ("sub/b.twig", include_str!("/abs/sub/b.twig")), ...]`, so rustc
   records every file as a dependency of the crate (`include_str!` of an absolute path).

An existing directory that is missing yields `compile_error!("template directory ... does not exist")`.

**Rebuild behaviour** (`cargo build` after each change, `app` calling `lib::dir!("templates")` which forwards to
`embed_dir!`, driven by a small shell script; "rebuild" = `Compiling app` printed and the new content visible when
running the binary):

| change under `templates/` | proc macro only | proc macro + `build.rs` with `cargo:rerun-if-changed=templates` |
|---|---|---|
| no change | no rebuild | no rebuild |
| modify a listed file | **rebuilds** (file is tracked) | rebuilds |
| **add** a file (top level or in a subdirectory) | **no rebuild; the new template is missing** | rebuilds, picked up |
| modify the file added earlier | no rebuild until the next real rebuild; after that tracked | rebuilds |
| **remove** a file | rebuilds (tracked file vanished), template gone | rebuilds |
| `touch templates/` without changes | no rebuild | rebuilds once (harmless) |

Single-file `template!` / `include_str!`: modify rebuilds; remove fails the build with
``couldn't read `app/src/sub/page.txt`: No such file or directory``; there is nothing to "add".

What the user must add for correct release builds is one file, `build.rs` next to `Cargo.toml`:

```rust
fn main() {
    println!("cargo:rerun-if-changed=templates"); // cargo scans a directory recursively
}
```

and `build = "build.rs"` is picked up automatically. Without it, a newly created template is silently absent until
something else rebuilds the crate (`touch src/main.rs`, `cargo clean -p your-crate`). No stable alternative was found:
registering a directory dependency from a proc macro needs `proc_macro::tracked_path` (nightly); `include_str!` and
`include_bytes!` only accept files; and a file written by the proc macro cannot notice a file that is not there yet.
A `twig_embed::track!` trick was reasoned about, not built, for these reasons. The debug path avoids the problem: there nothing is
embedded and new files are read from disk immediately (`TemplateDir::Disk`).

### (d) Windows path separators

Names are built segment by segment and joined with `/` (`scan.rs`), never from `Path::display`, so a `\` cannot reach a
name. Absolute paths inside `include_str!` are written with Rust's `{:?}` escaping, which doubles backslashes and
survives a `C:\...` path. `EmbeddedLoader` additionally accepts `\` in the *requested* name (`layouts\base.twig`,
unit-tested on Linux). **Verified:** `cargo check --target x86_64-pc-windows-msvc -p twig-embed` compiles; the name
and sorting logic is covered by tests on Linux. **Not verified:** an actual run on Windows (no Windows machine in this
session); the CI matrix is Linux only.

## Debug reload

In debug builds `TemplateDir::Disk` reads the file on every `Loader::source` and answers `is_fresh(name, time)` from the
file's modification time, like `FilesystemLoader`. The `Environment` currently keeps compiled templates in its own
cache without asking `is_fresh` (the bounded cache with auto-reload is separate work): until that lands, call
`env.clear_cache()` (or rebuild the `Environment`) per request in development to see edits.

## Adding templates and the rebuild caveat

| mode | edit a template | add / remove a template |
|---|---|---|
| debug `templates!` | read from disk; needs `clear_cache()` or auto-reload | read from disk immediately |
| release `templates!`, `embed_templates!` | rebuild (automatic: rustc tracks the file) | rebuild; **automatic only with the one-line `build.rs`**, otherwise `touch` any source file |
| `template!` | rebuild (automatic) | n/a; a removed file breaks the build |

Rules of thumb: add the `build.rs` once per crate that uses `templates!` or `embed_templates!`; ship release binaries
from `cargo build --release` in CI (clean target dir), where the caveat cannot bite; `cargo test` inside the crate that
uses the macros exercises the disk path, `cargo test --release` the embedded path (this repository's
`crates/twig-embed-tests` runs both in CI).

## Tests in this repository

- `crates/twig/src/loader/embedded.rs`, `crates/twig/src/embed/mod.rs`: loader unit tests (names, normalisation,
  unsorted fallback, borrowing, errors, cache key), disk-reload test, missing directory.
- `crates/twig-embed/src/scan.rs`: sorted `/` names, only `*.twig`.
- `crates/twig-embed-tests`: the macros against a fixture directory (`templates/`), `template!` resolved relative to
  `src/sub/mod.rs`, and `examples/complex-layout/templates` rendered through `FilesystemLoader`, `embed_templates!` and
  `templates!`: all three outputs are byte-identical. `cargo test` runs `templates!` on disk, `cargo test --release`
  embedded; both compare against the disk reference, so debug and release output are identical.

## Comparison

Statements marked (u) are from memory of the projects' documentation and were **not verified** in this session; the
`twig-rs` column was.

| | twig-rs `embed` | Askama | MiniJinja | Tera | Handlebars (+ rust-embed) | Sailfish |
|---|---|---|---|---|---|---|
| Template engine model | runtime, dynamic | compile-time Rust code per struct (u) | runtime, dynamic | runtime, dynamic | runtime, dynamic | compile-time Rust code per struct (u) |
| Call site | `templates!("templates")` | `#[derive(Template)] #[template(path = "x.html")]` (u) | `path_loader("templates")` or `minijinja-embed` (u) | `Tera::new("templates/**/*")` (u) | `#[derive(RustEmbed)] #[folder = "templates"]` plus handlebars' rust-embed support (u) | `#[derive(Template)] #[template(path = "x.stpl")]` (u) |
| Debug: reload from disk | yes (`FilesystemLoader`), reload needs `clear_cache` today | no, compiled in (u) | `path_loader` reads disk; auto-reload via a separate crate (u) | `autoreload()` (u) | rust-embed reads disk in debug (u) | no, compiled in (u) |
| Release: embedded | yes, static sorted table | yes, as code (u) | yes via `minijinja-embed` (`build.rs` embeds the files) (u) | no built-in; `add_raw_templates` with `include_str!` (u) | yes, rust-embed (u) | yes, as code (u) |
| One call site, two behaviours | yes | n/a | no, two setups (u) | no | yes, rust-embed's debug/release split (u) | n/a |
| Proc macro / build script | proc macro, std only; `build.rs` line for new files | proc macros with `syn`/`quote` (u) | `build.rs` helper crate (u) | none | proc macro (rust-embed) (u) | proc macros with `syn`/`quote` (u) |
| Third-party deps added by the embedding | **none** (`twig-embed` uses std only) | several (u) | `minijinja-embed` (u) | none | `rust-embed` and its macro crates (u) | several (u) |
| Template errors found at compile time | no (parsed at first load) | yes (u) | no (u) | no (u) | no (u) | yes (u) |
| Added file picked up in release without a hint | no: needs `build.rs` line | needs rebuild; derive tracks only named files (u) | `build.rs` rerun handles it (u) | n/a | rust-embed tracks the folder (u) | needs rebuild (u) |

What the table does not say: Askama and Sailfish give type-checked contexts, which a dynamic engine cannot; the
`twig-rs` approach trades that for runtime flexibility (templates chosen by name, extended by users, sandboxed).

## Assessment: `#[derive(Template)] #[template(path = "page.twig")]` (not built)

Wanted: `#[derive(Template)] #[template(path = "page.twig")] struct Page { title: String, items: Vec<Item> }` and
`page.render(&env)`, the struct becoming the context. Doable without `syn`/`quote`, with manual token parsing:

1. **Attribute and item parsing by hand.** Walk the `TokenStream`: skip outer attributes (`#[...]` groups, keeping
   `#[template(...)]` and parsing `path = "..."` / `name = "..."`), skip visibility (`pub`, `pub(crate)`), expect
   `struct`, the name, then optional generics `<'a, T: Bound, const N: usize>` with a `where` clause, then a brace
   group of named fields (type tokens are only needed as text, field names as identifiers). Tuple and unit structs and
   enums are rejected with `compile_error!`.
2. **Code generation as strings.** Emit `impl<generics> twig_rs::embed::Render for Page<generics> where ... { fn
   context(&self) -> twig_rs::Array { ... } }` with `format!` and `str::parse::<TokenStream>()` (as `twig-embed`
   already does). No `quote!` needed; spans for errors are set by hand on the offending token.
3. **A conversion trait in `twig-rs`** (`ToValue` for `String`, `&str`, numbers, `bool`, `Option<T>`, `Vec<T>`, maps,
   and `#[derive]`d structs for nesting). This is the real design work, not the macro.
4. **Template binding.** `path = "page.twig"` could either name a template in the environment (cheap, no file access in
   the macro) or be embedded with `include_str!` of `<manifest>/templates/page.twig` (relative to the templates dir like
   Askama, tracked by rustc).

Cost estimate: the parser for items with generics and `where` clauses is the bulk, about 250-400 lines plus tests for
lifetimes, const generics, defaults, raw identifiers, `#[cfg]`ed fields; the conversion trait and impls about 150
lines; docs and `compile_error!` quality (without `syn`, spans and messages are hand work). Two to three days, then
maintenance whenever Rust syntax grows. There is no compile-time benefit to buy: Askama's draw is type-checking the
template against the struct, but Twig is dynamically typed and parsing the template inside the macro would put the
whole engine behind a proc-macro dependency (a third crate, because `twig-rs` itself depends on `twig-embed`).

**Recommendation: do not build it.** The remaining value is "struct as context", which a `macro_rules!` covers in
about 20 lines without a proc macro and without parsing generics:

```rust
// possible follow-up, not implemented
let ctx = twig_rs::context! { title: page.title, items: page.items };
```

## Limits and open points

- `embed_dir!` takes a literal path only and always matches the extension `.twig` (no glob, no other extensions yet).
- Symlinked directories are followed; a symlink cycle would recurse until the OS stops it.
- Missing-template errors differ in detail between modes (`FilesystemLoader` adds `(looked into: ...)`).
- Namespaces (`@admin/...`) are a `FilesystemLoader` feature; the embedded table has plain names only.
- The `embed` feature and `twig-embed` stay `publish = false` like the rest of the workspace.
