# Structs as contexts and templates: `ToValue`, `#[derive(ToValue)]`, `#[derive(Template)]`

Three layers, each usable without the next:

1. **`ToValue`** (always available): converts `&T` to a template `Value`. `context!` uses it.
2. **`#[derive(ToValue)]`** (feature `derive`): a struct with named fields becomes an eager `Array`.
3. **`#[derive(Template)]`** (feature `derive`): the struct also names its template and gets
   `render(&self, &Environment)`.

```toml
twig-rs = { path = "...", features = ["derive"] }   # `embed` implies `derive`
```

The derives live in the dependency-free proc-macro crate `twig-embed` (std only: no `syn`, `quote`,
`proc-macro2`; `cargo tree -p twig-embed` shows only itself). `derive` pulls in nothing else, and
`twig-wasm` never enables it (`cargo check -p twig-rs --target wasm32-unknown-unknown` is part of the
checks).

```rust
use twig_rs::{Environment, Template, ToValue};

#[derive(ToValue)]
struct Item { name: String, price: f64 }

#[derive(ToValue, Template)]
#[template(path = "page.twig")]          // src/pages/page.twig, or <crate>/templates/page.twig
struct Page<'a> { title: &'a str, items: Vec<Item> }

let html = Page { title: "Shop", items }.render(&env)?;
```

## 1. `ToValue` and `context!`

`From<T> for Value` consumes its argument; a render context is built from `&self`. `ToValue` borrows:

```rust
pub trait ToValue { fn to_value(&self) -> Value; }
```

Implemented for `bool`, all integer types (`i8..i128`, `u8..u128`, `isize`, `usize`), `f32`, `f64`, `char`, `()`,
`str`, `String`, `Cow<str>`, `Value`, `Array`, `Markup`, `&T`, `&mut T`, `Box<T>`, `Rc<T>`, `Arc<T>`,
`Option<T>`, `Vec<T>`, `[T]`, `[T; N]`, `HashMap<K, V>` and `BTreeMap<K, V>` with `K: AsRef<str>`. The existing
`From` impls are unchanged (a generic `From<Vec<T>>` next to `From<Vec<Value>>` is a coherence error, E0119,
checked in a scratch crate, which is why this is a separate trait).

Rules worth knowing:

- Integers that do not fit an `i64` (`u64`/`usize`/`u128` above `i64::MAX`) become a **float**, like PHP's integer
  overflow. (`From<usize>` saturates at `i64::MAX`; `ToValue` does not, so the two differ at that edge.)
- A `HashMap` is converted with **sorted keys**, so output does not change between runs. Use `BTreeMap` or a
  `Vec` of pairs when you want another order. Numeric string keys are normalised to integers like every
  `Array` key.
- `None` is `null`; `Vec<u8>` is a list of integers (not bytes, not a string).
- Conversion is eager and copies: a `String` is copied into an `Arc<str>` per conversion, a `Vec<T>` is converted
  element by element. Build the context once per render, not once per template include.

`context!` converts through `ToValue`, by reference, so variables are not moved:

```rust
use twig_rs::context;
let title = "Hi"; let items = vec![1u8, 2];
let ctx = context! {
    title,                              // = "title" => title
    items,
    "user" => { "name" => "Ada" },      // nested mapping (also [ ... ] for lists)
    ..defaults                          // last: entries of an Array/&Array/Arc<Array> not set above
};
```

- The shorthand key is the identifier as written; for a raw identifier use `"type" => type_`.
- `..parent` mirrors struct update syntax: it must come last, and explicit keys win. The parent's own order follows
  the explicit entries. `..page.to_array()` works with the derive.
- **Behaviour change:** a type that only implements `Into<Value>` is no longer accepted by `context!`. Implement
  `ToValue` or write `Value::from(x)` (a `Value` is a `ToValue`).

## 2. `#[derive(ToValue)]`

```rust
#[derive(ToValue)]
struct Page {
    title: String,
    #[twig(rename = "meta-data")] meta: BTreeMap<String, u32>,   // key "meta-data" (reach it with attribute())
    #[twig(skip)] db: Connection,                                // not converted, no ToValue needed
    #[twig(flatten)] base: Base,                                 // base's entries merged into this array
}
```

Generated: `impl ToValue for Page` and the inherent `pub fn to_array(&self) -> Array` (field name, or the `rename`,
to `ToValue::to_value(&self.field)`, in declaration order). Because the result is an `Array`, templates see a
PHP-like array: `{{ page|keys }}`, `{% for k, v in page %}`, `json_encode`, `is defined` and the sandbox behave as for
any array. (A lazy `Object` would not, and would go through the sandbox policy.)

| Input | Behaviour |
|---|---|
| named-field struct | supported, also empty `struct A {}` |
| generics: lifetimes, type parameters (with bounds and defaults), const parameters, `where` clauses | supported; every type parameter `T` gets `T: ToValue` added to the generated impls |
| tuple struct, unit struct, enum, union | `compile_error!` at the offending token, e.g. ``#[derive(ToValue)] needs a struct with named fields, not a tuple struct`` |
| `#[twig(rename = "x")]` | array key `x` |
| `#[twig(skip)]` | field omitted |
| `#[twig(flatten)]` | the field's value is converted; if it is an array its entries are merged (later fields win on a clash); anything else adds nothing |
| `#[twig(crate = "path")]` on the struct | the path of the `twig-rs` crate in the generated code (default `::twig_rs`; use it when the dependency is renamed or re-exported) |
| unknown option, `rename` without value, `skip = "x"`, `flatten` with `rename`/`skip`, two fields with the same key | `compile_error!` at the option or field |

Raw identifiers: the key is the name without `r#` (`r#type` gives `"type"`). `#[cfg]` on fields is already applied
when a derive runs, doc comments and other attributes are ignored.

Not supported: enums (a unit-only enum as a string would be cheap, but there is no agreed Twig representation yet),
tuple structs, `#[twig(with = ...)]`/custom conversion functions (implement `ToValue` by hand instead), field type
checks beyond "implements `ToValue`".

The macro paths are fixed to `::twig_rs::...`; hygiene across crates is not available without `$crate`.

## 3. `#[derive(Template)]`

```rust
#[derive(Template)]
#[template(path = "page.twig")]            // or: source = "Hello {{ name }}"
struct Page { name: String }               // optional: name = "pages/page.twig"

page.render(&env)?;                        // -> Result<String, twig_rs::Error>
page.render_to(&env, &mut out)?;           // out: impl core::fmt::Write; written only on success
```

`render` needs an `Environment`: `include`, `extends`, filters, globals, escaping options and sandboxing all hang
off it. There is no `render()` without one. The struct's fields are the context (as `#[derive(ToValue)]` would
build it, with the same field options); the struct does not have to derive `ToValue` as well, but may.

### Where `path` is looked up

1. **Next to the Rust file that contains the struct**, using `proc_macro::Span::local_file()` (stable since
   Rust 1.88).
2. Otherwise **below `<CARGO_MANIFEST_DIR>/templates/`** (the Askama convention).

The first existing file wins; if neither exists the build fails with an error at the `path` literal that lists both
places. Be aware that a file next to the source shadows one in `templates/` of the same relative name.

**Verified** (scratch workspace with a proc-macro crate and an app crate, rustc 1.99.1, Linux; the probe printed
`Span::local_file()`, `file()`, the working directory and `CARGO_MANIFEST_DIR` from inside a derive):

| Situation | `local_file()` |
|---|---|
| `src/main.rs`, `src/lib.rs`, a nested `src/sub/mod.rs` | `Some("app/src/...")` |
| `tests/t.rs` under `cargo test` | `Some("app/tests/t.rs")` |
| `cargo run` from the workspace root and from inside the member directory; `--release` | same paths |

The path is **relative to rustc's working directory**, which for a workspace member is the *workspace root*, not
the member directory (while `CARGO_MANIFEST_DIR` is the member). The derive therefore joins relative results with
`std::env::current_dir()`. That is the same working directory cargo gave rustc, because proc macros run inside it.
Not verified: `--remap-path-prefix` (the documentation says `local_file` returns the real local path), rust-analyzer
(it may report `None`; the derive then falls back to `templates/` and, if the file is not there, reports an error
that says the source location is unknown), Windows, a path dependency outside the workspace (the cwd rule is the
same, but it was not run). If `local_file()` returns `None` everywhere in your setup, keep templates in
`<crate>/templates/`; nothing else changes.

### Debug and release (like `templates!`)

The derive emits a `static` description with `#[cfg(debug_assertions)]` evaluated in the *calling* crate:

- **debug build:** the file is read at run time on every render and compared by modification time, so an edit shows
  without a rebuild. The compiled-in copy is the fallback when the file cannot be read (a binary moved to another
  machine); the absolute build-host path is baked into debug binaries, never into release binaries.
- **release build:** `include_str!(absolute path)`: embedded, no file access, rustc tracks the file.
- `source = "..."` is always embedded. Escapes (`\n`, `\t`, `\"`, `\\`, `\u{..}`, `\x..`, line continuation) and raw
  strings work.

Because `include_str!` is emitted in both profiles, a missing file is a compile error in both, and editing the
file makes cargo rebuild the crate (a *running* debug process still sees the new text without a rebuild).

Reload rule: a file counts as changed when it was modified in or after the second it was loaded (seconds, not
nanoseconds), so a save in the same second as the previous render is not missed; the price is one extra
re-parse in that second.

### The cache is keyed by struct, not by code

`create_template` keys the cache by a hash of the code, which would add an entry per debug edit. Derived templates
are cached under `derive:<absolute path>` (or `derive:<module path>::<Struct>` for `source`): an edit **replaces**
the entry (tested: five edits, one entry). They live in the environment's normal cache, so they count against
`template_cache_limit` and `clear_cache()` drops them. Generic structs share one template for all instantiations.

### `extends` and `include`

Inside a derived template `{% extends %}`, `{% include %}`, `{% import %}` resolve through the environment's loader
as always. To let *other* templates include a derived one, register it:

```rust
use twig_rs::derive::TemplateSet;
let chain = ChainLoader::new();
chain.add_loader(twig_rs::templates!("templates"));
chain.add_loader(TemplateSet::new().with::<Badge>());     // name: #[template(name = "...")], default the `path` as written
env.set_loader(chain);
```

`TemplateSet` is a `Loader` (name lookup, `is_fresh` follows the file in debug builds, so `auto_reload` works).
Registering is optional and independent from `render`: a derived struct renders without it. Names clash only if you
register two templates under one name (the first wins).

### Errors and checking

Template syntax is **not checked at compile time**. Doing it would put the whole engine behind the proc-macro
crate, which `twig-rs` itself depends on (a crate cycle; a third crate that `twig-rs` cannot re-export is the only
way), and unknown filters/functions are parse errors, so every host-defined `path()` or `trans` would break the build
until a syntax-only parse mode exists. Instead:

- Errors appear at the **first render**, as the usual `twig_rs::Error` with template name, line and column (for a
  debug build the real file path).
- `twig_rs::testing::check_templates(&env, "templates")` loads every `*.twig` file of a directory through `env`
  and returns **all** failures with their template names (`Ok(n)` is the number checked):

  ```rust
  #[test]
  fn every_template_parses() {
      let env = Environment::builder().templates_dir("templates").build().unwrap();
      twig_rs::testing::check_templates(&env, "templates").unwrap();   // Display lists every failure
  }
  ```

  Use the same environment setup as production (extensions, filters), otherwise unknown callables are reported.
- `twig_rs::testing::check_derived::<Page>(&env)` does the same for one derived struct (also `source = "..."`).
- Use `strict_variables(true)` in development and tests: `{{ custmer.name }}` then fails at render time instead of
  printing nothing. Nothing compares template variables with struct fields; that is Askama's compile-time benefit
  and a dynamic engine cannot offer it.

### Generated code

For `struct Page<'a, T> where T: Clone { .. }` the derive emits (names simplified):

```rust
impl<'a, T> ::twig_rs::derive::DerivedTemplate for Page<'a, T> where T: Clone, T: ::twig_rs::ToValue {
    fn template() -> &'static ::twig_rs::derive::TemplateDesc { /* static DESC, cfg(debug_assertions) */ &DESC }
    fn context(&self) -> ::twig_rs::Array { /* insert_str("field", ToValue::to_value(&self.field)) ... */ }
}
impl<'a, T> Page<'a, T> where ... { pub fn render(..); pub fn render_to(..); }
```

`#[derive(Template)]` and `#[derive(ToValue)]` on one struct do not conflict (`context` is a trait method,
`to_array` is inherent).

## Compile errors

Errors carry the span of the offending token (no `syn`: spans are copied from the tokens by hand). Without
`proc_macro::Diagnostic` (unstable) only hard errors are possible: no warnings. The cases are asserted with
`rustc` in `crates/twig-embed-tests/tests/compile_errors.rs` (message and source text at the span) and as
`compile_fail` doc tests in `crates/twig-embed-tests/src/lib.rs`.

## Limits

- Parsing is by hand: struct items only. New Rust syntax in generics (for example attributes on generic parameters)
  is rejected with `unsupported generic parameter`, not mis-parsed. Field types are never read.
- Conversion copies data per render (see above); for large collections that are rendered often, build an `Array`
  once and use `..parent`, or implement `Object` for a lazy view.
- The absolute path of the template is part of the generated code, so the crate must be built where the template
  exists (always true for `cargo build`).
- One template per struct; a struct cannot pick a template at run time (use `Environment::render(name, ..)`).
- `render_to` renders to a `String` first and writes it afterwards (the engine has no streaming output).
- `docs/embedding.md` covers `templates!`, `embed_templates!` and `template!` (directories and single files); the
  rebuild caveat for *added* files there does not apply to a single `path`.
- The test crate `crates/twig-embed-tests` runs in debug and `--release`; Windows and rust-analyzer were not run.
