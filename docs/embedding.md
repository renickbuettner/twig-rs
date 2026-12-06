# Templates next to the code (feature `embed`)

Rust has no decorators, so "this file belongs to this code" is spelled with macros. The optional
feature `embed` (off by default; the wasm builds never enable it) adds three call-site macros and a
loader. It implies `derive` (see [derive.md](derive.md)). Without the feature you only get the plain
[`EmbeddedLoader`](#embeddedloader-without-macros) type (a few hundred bytes of code, no dependency,
no proc macro).

```toml
[dependencies]
twig-rs = { path = "...", features = ["embed"] }   # one line; twig-embed comes with it
```

## Which one do I use?

| Need | Use | Debug build | Release build |
|---|---|---|---|
| A directory of templates, edit without rebuild in development | `templates!("dir")` | Disk (`FilesystemLoader`) | Compiled in (`EmbeddedLoader`) |
| A directory, always compiled in (tests, debug-only binaries) | `embed_templates!("dir")` | Compiled in | Compiled in |
| One file next to a Rust file | `template!("f.twig")` | `include_str!`, rebuild on edit | same |
| Table written by hand | `EmbeddedLoader::new(&[..])` | Compiled in | Compiled in |
| Struct renders itself | `#[derive(Template)]` ([derive.md](derive.md)) | File read per render | `include_str!` |
| Struct as context only | `#[derive(ToValue)]` or `context!` | n/a | n/a |

```mermaid
flowchart TD
  A["Templates compiled into the binary?"] -->|no| B["FilesystemLoader, see loaders.md"]
  A -->|yes| C{"one file or a directory?"}
  C -->|one file| D["template!"]
  C -->|directory| E{"disk in debug builds wanted?"}
  E -->|yes| F["templates!"]
  E -->|no| G["embed_templates!"]
```

| Macro | Expands to | Resolved relative to | Profile decided |
|---|---|---|---|
| `templates!("dir")` | `twig_rs::embed::TemplateDir` | `CARGO_MANIFEST_DIR` of the calling crate | At the call site (`#[cfg(debug_assertions)]`) |
| `embed_templates!("dir")` | `twig_rs::loader::EmbeddedLoader` | `CARGO_MANIFEST_DIR` | Never: always embedded |
| `template!("f" [as "name"])` | `("f", include_str!("f"))` pair | The **calling source file** | Never |
| `context! { .. }` | `Array` | n/a | n/a (see [loaders.md](loaders.md#context-and-render)) |
| `#[derive(ToValue)]`, `#[derive(Template)]` | Impls | Source file, then `<crate>/templates/` | At the call site |

## Call sites

### 1. A directory: `templates!`

```rust
use twig_rs::Environment;

let mut env = Environment::new();
env.set_loader(twig_rs::templates!("templates"));   // <crate root>/templates
let html = env.render("pages/home.twig", &context)?;
```

| Aspect | Behaviour |
|---|---|
| Path | Relative to the crate containing the call (directory of `Cargo.toml`), so `templates/` next to `src/` is usual. `"../../examples/x"` also works |
| Debug (`debug_assertions` on, plain `cargo run` / `cargo test`) | Read from disk through `FilesystemLoader`; a changed file is read again on the next load, no rebuild |
| Release | Every `*.twig` file below the directory is compiled in (`EmbeddedLoader`, binary search, no file access at run time) |
| Type | `twig_rs::embed::TemplateDir`: one concrete type, so it fits in a struct field |
| Names | Path relative to the directory with `/` separators, identical in both modes, so `{% extends "layouts/base.twig" %}` and `{% include "partials/note.twig" %}` behave the same |
| Literal | Must be a plain string literal: the proc macro sees unexpanded tokens, so `concat!`/`env!` do not work |

### 2. Always embedded: `embed_templates!`

```rust
let loader: twig_rs::loader::EmbeddedLoader = twig_rs::embed_templates!("templates");
```

Same table as release `templates!`, in every profile. Use it for tests that must not depend on the
working copy, or for binaries always built in debug.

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

`template!("file")` expands to the pair `("file", include_str!("file"))`; the path is resolved like
`include_str!`, relative to the **calling source file**. The registered name is the literal as
written, or what follows `as`. It is plain `include_str!`: editing the file rebuilds the crate (also
in debug builds) and a removed file is a compile error. Combine freely: `ChainLoader` over
`templates!(..)` and an `ArrayLoader` of `template!` pairs.

### `EmbeddedLoader` without macros

```rust
use twig_rs::loader::EmbeddedLoader;

static TEMPLATES: &[(&str, &str)] = &[
    ("base.twig", include_str!("base.twig")),
    ("page.twig", include_str!("page.twig")),
]; // sorted by name: binary search; unsorted tables still work (linear scan)
env.set_loader(EmbeddedLoader::new(TEMPLATES));
```

| Aspect | Behaviour |
|---|---|
| Lookup | Binary search on the name; no allocation for a canonical name; `\`, `./`, `//` and `..` are normalised on a miss, like `FilesystemLoader` |
| `Loader::source` | Borrows the static text (`Source::from_static`): allocates the shared `Source` handle, copies neither code nor name |
| `cache_key` | `name:<xxh3 of the code>` |

## Rebuild behaviour

| Mode | Edit a template | Add / remove a template |
|---|---|---|
| debug `templates!` | Read from disk; needs `auto_reload(true)` or `clear_cache()` | Read from disk immediately |
| release `templates!`, `embed_templates!` | Rebuild (automatic: rustc tracks the file) | Rebuild; **automatic only with the one-line `build.rs`**, otherwise `touch` any source file |
| `template!` | Rebuild (automatic) | n/a; a removed file breaks the build |

Measured with `cargo build` after each change (`app` calling `lib::dir!("templates")`, which forwards
to `embed_dir!`; "rebuild" = `Compiling app` printed and the new content visible in the binary):

| Change under `templates/` | Proc macro only | Proc macro + `build.rs` with `cargo:rerun-if-changed=templates` |
|---|---|---|
| no change | no rebuild | no rebuild |
| modify a listed file | **rebuilds** (file is tracked) | rebuilds |
| **add** a file (top level or subdirectory) | **no rebuild; the new template is missing** | rebuilds, picked up |
| modify the file added earlier | no rebuild until the next real rebuild; then tracked | rebuilds |
| **remove** a file | rebuilds (tracked file vanished), template gone | rebuilds |
| `touch templates/` without changes | no rebuild | rebuilds once (harmless) |

Single-file `template!` / `include_str!`: modify rebuilds; remove fails the build with
``couldn't read `app/src/sub/page.txt`: No such file or directory``; there is nothing to "add".

The fix is one file, `build.rs` next to `Cargo.toml` (`build = "build.rs"` is picked up automatically):

```rust
fn main() {
    println!("cargo:rerun-if-changed=templates"); // cargo scans a directory recursively
}
```

Without it, a newly created template is silently absent until something else rebuilds the crate
(`touch src/main.rs`, `cargo clean -p your-crate`).

| Alternative | Why not |
|---|---|
| `proc_macro::tracked_path` | Nightly only |
| `include_str!` / `include_bytes!` on a directory | Accept files only |
| A file written by the proc macro | Cannot notice a file that is not there yet |
| `twig_embed::track!` trick | Reasoned about, not built |

The debug path avoids the problem: nothing is embedded and new files are read from disk immediately
(`TemplateDir::Disk`).

Rules of thumb:

- Add the `build.rs` once per crate that uses `templates!` or `embed_templates!`.
- Ship release binaries from `cargo build --release` in CI (clean target dir), where the caveat cannot bite.
- `cargo test` in the crate that uses the macros exercises the disk path, `cargo test --release` the embedded path (`crates/twig-embed-tests` runs both in CI).

## Debug reload

In debug builds `TemplateDir::Disk` reads the file on every `Loader::source` and answers
`is_fresh(name, time)` from the file's modification time, like `FilesystemLoader`
(unit-tested in `crates/twig/src/embed/mod.rs`). The `Environment` asks `is_fresh` only with
`auto_reload(true)` ([loaders.md](loaders.md#auto_reload)); without it, call `env.clear_cache()` (or
rebuild the `Environment`) per request in development. Not covered by a test: `templates!` together
with `auto_reload(true)` end to end.

## Verified facts

Run in a scratch two-crate workspace (`lib` exporting `macro_rules!` and using `twig-embed`; `app` with
`src/main.rs`, `src/sub/mod.rs`, `templates/`), rustc 1.99 stable, Linux. Nothing needs nightly.

### (a) `include_str!` inside another crate's `macro_rules!`

```rust
// lib: #[macro_export] macro_rules! inc { ($p:literal) => { include_str!($p) }; }
// app/src/sub/mod.rs:  lib::inc!("page.txt")   and   include_str!("page.txt")
```

`cargo run`: both resolve to **`app/src/sub/page.txt`**. The path is relative to the source file of
the *call site of the macro* (`src/sub/mod.rs`), not to the file that defines the macro
(`lib/src/lib.rs`); a `src/page.txt` next to `main.rs` is not used. This is what makes
`template!("page.twig")` read like `include_str!`.

### (b) `env!("CARGO_MANIFEST_DIR")` and `cfg!(debug_assertions)` inside an exported macro

`lib` is built with `debug-assertions = false` through a `[profile.dev.package.lib]` override in the
*workspace root* (a profile section in a member's `Cargo.toml` is ignored by cargo); `app` keeps the
dev default.

| Expression | Where it expands | `cargo run` | `cargo run --release` |
|---|---|---|---|
| `lib::manifest!()` = `env!("CARGO_MANIFEST_DIR")` | in the macro | `.../app` (the caller) | - |
| `lib::lib_manifest()` (same `env!` in a function of `lib`) | in `lib` | `.../lib` | - |
| `lib::dbg_on!()` = `cfg!(debug_assertions)` | in the macro | **true** (caller) | false |
| `lib::lib_dbg()` (function of `lib`) | in `lib` | false (lib override) | false |

Both are evaluated for the **caller's** crate inside a `macro_rules!` body (the expansion is compiled
in the caller), and for the defining crate inside a plain function. That is why the macros are
`macro_rules!` and the profile decision is made at the call site: a function in `twig-rs` testing
`cfg!(debug_assertions)` would see the profile of `twig-rs`, which can differ through profile
overrides.

`templates!` uses `#[cfg(debug_assertions)] let dir = ...; #[cfg(not(debug_assertions))] let dir = ...;`
instead of `if cfg!(..)`, because `cfg!` still compiles both branches: the disk branch costs nothing
in release, and in debug the proc macro does not even run, so it does not walk the directory or record
dependencies.

### (c) Enumerating a directory needs a proc macro: `crates/twig-embed`

`macro_rules!` cannot list a directory. `twig-embed` is a proc-macro crate with **no dependencies**
(`cargo tree -p twig-embed` shows only itself; only `proc_macro` from std, no `syn`, `quote`,
`proc-macro2`). `embed_dir!("templates")`:

```mermaid
flowchart LR
  A["string literal from TokenStream"] --> B["join to CARGO_MANIFEST_DIR"]
  B --> C["walk directory, keep *.twig"]
  C --> D["sort names by byte order"]
  D --> E["emit table of include_str! absolute paths"]
```

| Step | Detail |
|---|---|
| 1 | Takes the single string literal from the `TokenStream` by hand (`"..."` or `r"..."`; `\\` and `\"` escapes) |
| 2 | Joins it to `CARGO_MANIFEST_DIR` of the crate being compiled (the proc macro runs inside the caller's rustc invocation, so the variable is the caller's) |
| 3 | Walks the directory (symlinks followed, non-UTF-8 names skipped), keeps `*.twig`, names them relative with `/` |
| 4 | Sorts by name (byte order, what the binary search needs; sorts the full names, not per directory) |
| 5 | Emits `&[("a.twig", include_str!("/abs/a.twig")), ("sub/b.twig", include_str!("/abs/sub/b.twig")), ...]`, so rustc records every file as a dependency of the crate |

An existing directory that is missing yields `compile_error!("template directory ... does not exist")`.

### (d) Windows path separators

Names are built segment by segment and joined with `/` (`scan.rs`), never from `Path::display`, so a
`\` cannot reach a name. Absolute paths inside `include_str!` use Rust's `{:?}` escaping, which
doubles backslashes and survives a `C:\...` path. `EmbeddedLoader` also accepts `\` in the
*requested* name (`layouts\base.twig`, unit-tested on Linux).

| Check | Status |
|---|---|
| `cargo check --target x86_64-pc-windows-msvc -p twig-embed` | Compiles (verified) |
| Name and sorting logic | Covered by tests on Linux |
| A run on Windows | **Not verified** (no Windows machine in that session; CI matrix is Linux only) |

## Tests in this repository

| Where | What |
|---|---|
| `crates/twig/src/loader/embedded.rs`, `crates/twig/src/embed/mod.rs` | Loader unit tests: names, normalisation, unsorted fallback, borrowing, errors, cache key, disk reload, missing directory |
| `crates/twig-embed/src/scan.rs` | Sorted `/` names, only `*.twig` |
| `crates/twig-embed-tests` | The macros against a fixture directory (`templates/`); `template!` resolved relative to `src/sub/mod.rs`; `examples/complex-layout/templates` rendered through `FilesystemLoader`, `embed_templates!` and `templates!`: all three outputs byte-identical. `cargo test` runs `templates!` on disk, `cargo test --release` embedded; both compare against the disk reference |

## Comparison

Cells marked (u) are from memory of the projects' documentation and were **not verified**; the
`twig-rs` column was.

| | twig-rs `embed` | Askama | MiniJinja | Tera | Handlebars (+ rust-embed) | Sailfish |
|---|---|---|---|---|---|---|
| Engine model | runtime, dynamic | compile-time Rust code per struct (u) | runtime, dynamic | runtime, dynamic | runtime, dynamic | compile-time Rust code per struct (u) |
| Call site | `templates!("templates")`, or `#[derive(Template)] #[template(path = "page.twig")]` | `#[derive(Template)] #[template(path = "x.html")]` (u) | `path_loader("templates")` or `minijinja-embed` (u) | `Tera::new("templates/**/*")` (u) | `#[derive(RustEmbed)] #[folder = "templates"]` plus handlebars' rust-embed support (u) | `#[derive(Template)] #[template(path = "x.stpl")]` (u) |
| Debug: reload from disk | yes (`FilesystemLoader`); with `auto_reload(true)` or `clear_cache` | no, compiled in (u) | `path_loader` reads disk; auto-reload via a separate crate (u) | `autoreload()` (u) | rust-embed reads disk in debug (u) | no, compiled in (u) |
| Release: embedded | yes, static sorted table | yes, as code (u) | yes via `minijinja-embed` (`build.rs` embeds the files) (u) | no built-in; `add_raw_templates` with `include_str!` (u) | yes, rust-embed (u) | yes, as code (u) |
| One call site, two behaviours | yes | n/a | no, two setups (u) | no | yes, rust-embed's debug/release split (u) | n/a |
| Proc macro / build script | proc macro, std only; `build.rs` line for new files | proc macros with `syn`/`quote` (u) | `build.rs` helper crate (u) | none | proc macro (rust-embed) (u) | proc macros with `syn`/`quote` (u) |
| Third-party deps added by embedding | **none** (`twig-embed` uses std only) | several (u) | `minijinja-embed` (u) | none | `rust-embed` and its macro crates (u) | several (u) |
| Template errors found at compile time | no (parsed at first load; `testing::check_templates` in a test) | yes (u) | no (u) | no (u) | no (u) | yes (u) |
| Added file picked up in release without a hint | no: needs `build.rs` line | needs rebuild; derive tracks only named files (u) | `build.rs` rerun handles it (u) | n/a | rust-embed tracks the folder (u) | needs rebuild (u) |

Askama and Sailfish give type-checked contexts, which a dynamic engine cannot; `twig-rs` trades that
for runtime flexibility (templates chosen by name, extended by users, sandboxed).

## `#[derive(Template)]` and `#[derive(ToValue)]`

Built (feature `derive`, implied by `embed`): a struct becomes a context and, with
`#[template(path = "page.twig")]`, renders itself. Design, limits and what is *not* checked at compile
time: [derive.md](derive.md). Underneath: the by-reference trait `ToValue` and the extended
`context!` (`context! { title, items, ..parent }`).

## Limits and open points

| Limit | Detail |
|---|---|
| `embed_dir!` | Literal path only; always matches the extension `.twig` (no glob, no other extensions yet) |
| Symlinks | Followed; a symlink cycle would recurse until the OS stops it |
| Missing-template errors | Differ in detail between modes (`FilesystemLoader` adds `(looked into: ...)`) |
| Namespaces (`@admin/...`) | A `FilesystemLoader` feature; the embedded table has plain names only |
| Publishing | `embed` and `twig-embed` stay `publish = false` like the rest of the workspace |
