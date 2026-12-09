# Structs as contexts and templates: `ToValue`, `#[derive(ToValue)]`, `#[derive(Template)]`

Three layers, each usable without the next: `ToValue` converts `&T` to a template `Value`;
`#[derive(ToValue)]` turns a struct into an eager `Array`; `#[derive(Template)]` also names the
template and adds `render(&self, &Environment)`.

| Layer | What it gives | Needs feature | Use when |
|---|---|---|---|
| `ToValue` | `&T` -> `Value`; `context!` uses it | none (always available) | Building contexts from Rust values |
| `#[derive(ToValue)]` | Named-field struct -> eager `Array`, `to_array()` | `derive` | A struct is the context |
| `#[derive(Template)]` | Struct names its template, `render`, `render_to` | `derive` | The struct and its template belong together |

```mermaid
flowchart TD
  A["Need a context from Rust values"] --> B{"one struct per template?"}
  B -->|no| C["context! macro"]
  B -->|yes| D{"struct renders itself?"}
  D -->|no| E["derive ToValue, then env.render name"]
  D -->|yes| F["derive Template with template attribute"]
```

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

## Macros at a glance

| Macro | Where documented | Debug build | Release build |
|---|---|---|---|
| `context!` | [Section 1](#1-tovalue-and-context) | Same | Same |
| `#[derive(ToValue)]` | [Section 2](#2-derivetovalue) | Same | Same |
| `#[derive(Template)]` with `path` | [Section 3](#3-derivetemplate) | File read at run time on every render, compared by mtime; compiled-in copy as fallback | `include_str!(absolute path)`: embedded, no file access |
| `#[derive(Template)]` with `source` | same | Embedded | Embedded |
| `templates!`, `embed_templates!`, `template!` | [embedding.md](embedding.md) | see there | see there |

## 1. `ToValue` and `context!`

`From<T> for Value` consumes its argument; a render context is built from `&self`. `ToValue` borrows:

```rust
pub trait ToValue { fn to_value(&self) -> Value; }
```

Implemented for `bool`, all integer types (`i8..i128`, `u8..u128`, `isize`, `usize`), `f32`, `f64`,
`char`, `()`, `str`, `String`, `Cow<str>`, `Value`, `Array`, `Markup`, `&T`, `&mut T`, `Box<T>`,
`Rc<T>`, `Arc<T>`, `Option<T>`, `Vec<T>`, `[T]`, `[T; N]`, `HashMap<K, V>` and `BTreeMap<K, V>` with
`K: AsRef<str>`. The existing `From` impls are unchanged: a generic `From<Vec<T>>` next to
`From<Vec<Value>>` is a coherence error (E0119, checked in a scratch crate), which is why this is a
separate trait.

| Rule | Detail |
|---|---|
| Large integers | `u64`/`usize`/`u128` above `i64::MAX` become a **float**, like PHP's integer overflow. `From<usize>` saturates at `i64::MAX`; `ToValue` does not, so the two differ at that edge |
| `HashMap` | Converted with **sorted keys**, so output does not change between runs. Use `BTreeMap` or a `Vec` of pairs for another order. Numeric string keys are normalised to integers like every `Array` key |
| `None` | `null` |
| `Vec<u8>` | A list of integers (not bytes, not a string) |
| Cost | Eager and copying: a `String` is copied into an `Arc<str>` per conversion, a `Vec<T>` is converted element by element. Build the context once per render, not once per template include |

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

| `context!` rule | Detail |
|---|---|
| Shorthand key | The identifier as written; for a raw identifier use `"type" => type_` |
| `..parent` | Mirrors struct update syntax: must come last, explicit keys win. The parent's own order follows the explicit entries. `..page.to_array()` works with the derive |
| **Behaviour change** | A type that only implements `Into<Value>` is no longer accepted. Implement `ToValue` or write `Value::from(x)` (a `Value` is a `ToValue`) |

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

Generates `impl ToValue for Page` and the inherent `pub fn to_array(&self) -> Array` (field name, or
the `rename`, to `ToValue::to_value(&self.field)`, in declaration order). The result is an `Array`, so
templates see a PHP-like array: `{{ page|keys }}`, `{% for k, v in page %}`, `json_encode`,
`is defined` and the sandbox behave as for any array. (A lazy `Object` would not, and would go through
the sandbox policy.)

| Input | Behaviour |
|---|---|
| named-field struct | supported, also empty `struct A {}` |
| generics: lifetimes, type parameters (with bounds and defaults), const parameters, `where` clauses | supported; every type parameter `T` gets `T: ToValue` added to the generated impls |
| tuple struct, unit struct, enum, union | `compile_error!` at the offending token, e.g. ``#[derive(ToValue)] needs a struct with named fields, not a tuple struct`` |
| `#[twig(rename = "x")]` | array key `x` |
| `#[twig(skip)]` | field omitted |
| `#[twig(flatten)]` | the field's value is converted; if it is an array its entries are merged (later fields win on a clash); anything else adds nothing |
| `#[twig(crate = "path")]` on the struct | path of the `twig-rs` crate in the generated code (default `::twig_rs`; use it when the dependency is renamed or re-exported) |
| unknown option, `rename` without value, `skip = "x"`, `flatten` with `rename`/`skip`, two fields with the same key | `compile_error!` at the option or field |

Raw identifiers: the key is the name without `r#` (`r#type` gives `"type"`). `#[cfg]` on fields is
already applied when a derive runs; doc comments and other attributes are ignored.

| Not supported | Instead |
|---|---|
| Enums (a unit-only enum as a string would be cheap, but there is no agreed Twig representation yet) | Convert by hand |
| Tuple structs | Named-field struct |
| `#[twig(with = ...)]` / custom conversion functions | Implement `ToValue` by hand |
| Field type checks beyond "implements `ToValue`" | n/a |

The macro paths are fixed to `::twig_rs::...`; hygiene across crates is not available without `$crate`.

## 3. `#[derive(Template)]`

```rust
#[derive(Template)]
#[template(path = "page.twig")]            // or: source = "Hello {{ name }}"
struct Page { name: String }               // optional: name = "pages/page.twig"

page.render(&env)?;                        // -> Result<String, twig_rs::Error>
page.render_to(&env, &mut out)?;           // out: impl core::fmt::Write; written only on success
```

`render` needs an `Environment`: `include`, `extends`, filters, globals, escaping options and
sandboxing all hang off it; there is no `render()` without one. The struct's fields are the context
(as `#[derive(ToValue)]` would build it, with the same field options); the struct does not have to
derive `ToValue` as well, but may.

### Where `path` is looked up

```mermaid
flowchart TD
  A["path literal"] --> B{"file next to the Rust file?"}
  B -->|yes| C["use it"]
  B -->|no| D{"file in CARGO_MANIFEST_DIR/templates?"}
  D -->|yes| E["use it"]
  D -->|no| F["compile error at the path literal, lists both places"]
```

| Order | Place | How |
|---|---|---|
| 1 | Next to the Rust file that contains the struct | `proc_macro::Span::local_file()` (stable since Rust 1.88) |
| 2 | `<CARGO_MANIFEST_DIR>/templates/` | The Askama convention |

The first existing file wins; a file next to the source shadows one in `templates/` of the same
relative name.

**Verified** (scratch workspace with a proc-macro crate and an app crate, rustc 1.99.1, Linux; the
probe printed `Span::local_file()`, `file()`, the working directory and `CARGO_MANIFEST_DIR` from
inside a derive):

| Situation | `local_file()` |
|---|---|
| `src/main.rs`, `src/lib.rs`, a nested `src/sub/mod.rs` | `Some("app/src/...")` |
| `tests/t.rs` under `cargo test` | `Some("app/tests/t.rs")` |
| `cargo run` from the workspace root and from inside the member directory; `--release` | same paths |

The path is **relative to rustc's working directory**, which for a workspace member is the *workspace
root*, not the member directory (while `CARGO_MANIFEST_DIR` is the member). The derive therefore joins
relative results with `std::env::current_dir()`: the same working directory cargo gave rustc, because
proc macros run inside it.

| Not verified | What happens / advice |
|---|---|
| `--remap-path-prefix` | The documentation says `local_file` returns the real local path |
| rust-analyzer | May report `None`; the derive falls back to `templates/` and, if the file is not there, reports an error saying the source location is unknown |
| Windows | Not run |
| Path dependency outside the workspace | The cwd rule is the same, not run |

If `local_file()` returns `None` everywhere in your setup, keep templates in `<crate>/templates/`;
nothing else changes.

### Debug and release (like `templates!`)

The derive emits a `static` description with `#[cfg(debug_assertions)]` evaluated in the *calling*
crate.

| | Debug build | Release build |
|---|---|---|
| `path` | File read at run time on every render, compared by mtime: an edit shows without a rebuild. The compiled-in copy is the fallback when the file cannot be read (binary moved to another machine) | `include_str!(absolute path)`: embedded, no file access, rustc tracks the file |
| Absolute build-host path | Baked into the binary | Never baked in |
| `source = "..."` | Always embedded. Escapes (`\n`, `\t`, `\"`, `\\`, `\u{..}`, `\x..`, line continuation) and raw strings work | same |

`include_str!` is emitted in both profiles, so a missing file is a compile error in both, and editing
the file makes cargo rebuild the crate (a *running* debug process still sees the new text without a
rebuild).

Reload rule: a file counts as changed when it was modified in or after the second it was loaded
(seconds, not nanoseconds), so a save in the same second as the previous render is not missed; the
price is one extra re-parse in that second.

### The cache is keyed by struct, not by code

| Aspect | Behaviour |
|---|---|
| Why not by code | `create_template` keys by a hash of the code, which would add an entry per debug edit |
| Key | `derive:<absolute path>`, or `derive:<module path>::<Struct>` for `source` |
| Edit | **Replaces** the entry (tested: five edits, one entry) |
| Limit and clearing | Lives in the environment's normal cache: counts against `template_cache_limit` ([template-cache.md](template-cache.md)); `clear_cache()` drops it |
| Generics | Generic structs share one template for all instantiations |

### `extends` and `include`

Inside a derived template `{% extends %}`, `{% include %}`, `{% import %}` resolve through the
environment's loader as always. To let *other* templates include a derived one, register it:

```rust
use twig_rs::derive::TemplateSet;
let chain = ChainLoader::new();
chain.add_loader(twig_rs::templates!("templates"));
chain.add_loader(TemplateSet::new().with::<Badge>());     // name: #[template(name = "...")], default the `path` as written
env.set_loader(chain);
```

`TemplateSet` is a `Loader` (name lookup; `is_fresh` follows the file in debug builds, so
`auto_reload` works). Registering is optional and independent from `render`: a derived struct renders
without it. Names clash only if you register two templates under one name (the first wins).

### Errors and checking

Template syntax is **not checked at compile time**:

| Why not | Detail |
|---|---|
| Crate cycle | It would put the whole engine behind the proc-macro crate, which `twig-rs` itself depends on; a third crate that `twig-rs` cannot re-export is the only way |
| Unknown callables | Unknown filters/functions are parse errors, so every host-defined `path()` or `trans` would break the build until a syntax-only parse mode exists |

| Check | How |
|---|---|
| First render | Usual `twig_rs::Error` with template name, line and column (for a debug build the real file path) |
| All files of a directory | `twig_rs::testing::check_templates(&env, "templates")` loads every `*.twig` file through `env`; returns **all** failures with template names (`Ok(n)` = number checked) |
| One derived struct | `twig_rs::testing::check_derived::<Page>(&env)` (also `source = "..."`) |
| Unknown variables | Use `strict_variables(true)` in development and tests: `{{ custmer.name }}` then fails at render time instead of printing nothing. Nothing compares template variables with struct fields; that is Askama's compile-time benefit and a dynamic engine cannot offer it |

```rust
#[test]
fn every_template_parses() {
    let env = Environment::builder().templates_dir("templates").build().unwrap();
    twig_rs::testing::check_templates(&env, "templates").unwrap();   // Display lists every failure
}
```

Use the same environment setup as production (extensions, filters), otherwise unknown callables are
reported.

### Generated code

For `struct Page<'a, T> where T: Clone { .. }` the derive emits (names simplified):

```rust
impl<'a, T> ::twig_rs::derive::DerivedTemplate for Page<'a, T> where T: Clone, T: ::twig_rs::ToValue {
    fn template() -> &'static ::twig_rs::derive::TemplateDesc { /* static DESC, cfg(debug_assertions) */ &DESC }
    fn context(&self) -> ::twig_rs::Array { /* insert_str("field", ToValue::to_value(&self.field)) ... */ }
}
impl<'a, T> Page<'a, T> where ... { pub fn render(..); pub fn render_to(..); }
```

`#[derive(Template)]` and `#[derive(ToValue)]` on one struct do not conflict (`context` is a trait
method, `to_array` is inherent).

## Compile errors

Errors carry the span of the offending token (no `syn`: spans are copied from the tokens by hand).
Without `proc_macro::Diagnostic` (unstable) only hard errors are possible: no warnings. The cases are
asserted with `rustc` in `crates/twig-embed-tests/tests/compile_errors.rs` (message and source text at
the span) and as `compile_fail` doc tests in `crates/twig-embed-tests/src/lib.rs`.

## Limits

| Limit | Detail |
|---|---|
| Hand-written parser | Struct items only. New Rust syntax in generics (for example attributes on generic parameters) is rejected with `unsupported generic parameter`, not mis-parsed. Field types are never read |
| Copy per render | For large collections rendered often, build an `Array` once and use `..parent`, or implement `Object` for a lazy view |
| Absolute path in generated code | The crate must be built where the template exists (always true for `cargo build`) |
| One template per struct | A struct cannot pick a template at run time (use `Environment::render(name, ..)`) |
| `render_to` | Renders to a `String` first and writes it afterwards (the engine has no streaming output) |
| Directories and single files | [embedding.md](embedding.md) covers `templates!`, `embed_templates!`, `template!`; its rebuild caveat for *added* files does not apply to a single `path` |
| Test coverage | `crates/twig-embed-tests` runs in debug and `--release`; Windows and rust-analyzer were not run |
