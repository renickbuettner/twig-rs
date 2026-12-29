# twig-rs

A from-scratch Rust implementation of the [Twig](https://twig.symfony.com) template language,
tracking **Twig 3.31.1**. No PHP at run time: the engine lexes, parses and interprets templates
itself and reproduces PHP's scalar semantics where templates depend on them.

| | |
| --- | --- |
| Status | `0.2.1` on [crates.io](https://crates.io/crates/twig-rs) (`twig-rs`, `twig-embed`, `twig-encoding`, `twig-rs-markdown`, `twig-intl`); [release notes](https://github.com/renickbuettner/twig-rs/releases/tag/v0.2.1) |
| Website | <https://renickbuettner.github.io/twig-rs/> (English, Español, Français, 日本語, Русский, 中文) |
| API | may change before 1.0; [docs/api.md](docs/api.md) says what is stable |
| Parity | 483 / 488 upstream fixtures pass, 5 classified skips (below) |
| Speed | 1.4x–1.5x faster than PHP Twig (opcache); `minijinja` 3 and `tera` 2 are faster on the microbenchmarks below |
| Dependencies | **0 external third-party dependencies** by default (optional `serde` feature opt-in) |
| Targets | native and `wasm32-unknown-unknown` (npm: [`twig-wasm`](https://www.npmjs.com/package/twig-wasm), [`twig-react`](https://www.npmjs.com/package/twig-react); [packages/twig-wasm](packages/twig-wasm/README.md)) |

All docs: [docs/README.md](docs/README.md). How it works: [docs/architecture.md](docs/architecture.md).

## How it works

```mermaid
flowchart LR
    t["template source"] --> l["lexer"] --> p["parser"] --> a["AST"] --> i["interpreter"]
    c["context"] --> i
    i --> o["escaped output"]
```

Details and the crate layout: [docs/architecture.md](docs/architecture.md).

## Parity

Measured, not claimed: the upstream Twig 3.31.1 integration fixtures (488 `.test` files) run against
the engine, plus golden corpora generated from the PHP reference in a container.

| | |
| --- | --- |
| Upstream fixtures passing | **483 / 488** (0 failing) |
| Skipped, all classified in [`conformance/php-only.toml`](conformance/php-only.toml) | 3 PHP-only (`SplObjectStorage`, `SimpleXMLElement` iterators, `SplFileInfo`/resources), 2 false PHP-version conditions |
| Parity = pass / (total - excluded) | **100 %** |

Details, known deviations and the ported PHPUnit suites: [docs/parity.md](docs/parity.md).
Reproduce: `cargo run -p twig-conformance --bin conformance -- --report`.

## Quick start

```toml
# Cargo.toml
twig-rs = "0.2"
# opt-in features: derive, embed (uses dependency-free proc-macro crate twig-embed)
# twig-rs = { version = "0.2", features = ["derive"] }
# non-UTF-8 WHATWG charsets & convert_encoding (separate optional crate):
# twig-encoding = "0.2"
```

```rust
use twig_rs::loader::ArrayLoader;
use twig_rs::{Array, Environment, Value};

let mut env = Environment::new();
env.set_loader(ArrayLoader::with_templates([
    ("base.twig", "<h1>{% block title %}{% endblock %}</h1>"),
    ("hello.twig", "{% extends 'base.twig' %}{% block title %}Hello {{ name|title }}!{% endblock %}"),
]));

let mut context = Array::new();
context.insert_str("name", Value::str("fabien"));
assert_eq!(env.render("hello.twig", &context)?, "<h1>Hello Fabien!</h1>");
# Ok::<(), twig_rs::Error>(())
```

### Struct as context and as template

Feature `derive`, see [docs/derive.md](docs/derive.md):

```rust
use twig_rs::{Template, ToValue, context};

#[derive(ToValue)]
struct Item { name: String, price: f64 }

#[derive(ToValue, Template)]
#[template(path = "page.twig")]       // next to this .rs file, or in <crate>/templates/
struct Page<'a> { title: &'a str, items: Vec<Item> }

let html = Page { title: "Shop", items }.render(&env)?;         // debug: file read at run time
let ctx = context! { title, items, ..defaults };                // or by hand: borrowed, shorthand keys
```

### Directories, namespaces, chained loaders

`cargo run -p twig-rs --example quickstart`:

```rust
use twig_rs::loader::{ChainLoader, FilesystemLoader};

let files = FilesystemLoader::empty(None);          // relative paths resolve against the cwd
files.add_path("templates", "__main__")?;            // `index.twig`
files.add_path("src/admin/views", "admin")?;         // `@admin/index.twig`

let chain = ChainLoader::new();
chain.add_loader(ArrayLoader::with_templates([("greeting.twig", "hi")]));
chain.add_loader(files);
env.set_loader(chain);
```

Names are normalised like Twig 3.31 (`./a//b`, `x/../a`, `@__main__/a`); a name that climbs out of
the configured directories is a `LoaderError`.

### Filters, functions, tests and globals

An `Extension` declares the callables and supplies their Rust bodies
(`cargo run -p twig-rs --example extend`):

```rust
use twig_rs::env::{Extension, Filter};
use twig_rs::runtime::{Natives, Params};
use twig_rs::Value;

struct Shop;

impl Extension for Shop {
    fn name(&self) -> &str { "shop" }
    fn filters(&self) -> Vec<Filter> { vec![Filter::new("money")] }
    fn register_natives(&self, natives: &mut Natives) {
        // `{{ 5|money(currency='USD') }}`: parameter names enable named arguments
        natives.filter("money", Params::new().req("value").opt("currency", "EUR"), |_, args| {
            let amount = if let Value::Int(i) = &args[0] { *i } else { 0 };
            Ok(Value::from(format!("{amount} {}", args[1].as_str().unwrap_or("EUR"))))
        });
    }
}

env.add_extension(Shop)?;
```

| Need | Use |
| --- | --- |
| more callables, tags, operators, node visitors, globals | `Extension` (tags: `parser::tags::TokenParser`) |
| dynamic names | `Environment::add_global`, `register_undefined_*_callback` |
| host data | `Value`s, or your own types via the [`Object`](docs/api.md) trait (properties, methods, `ArrayAccess`, iteration, `__toString`) |

### Sandbox

Untrusted templates run in a dedicated environment under an allow-list policy
(`cargo run -p twig-rs --example sandbox`):

```rust
use twig_rs::{Sandbox, SecurityPolicy};

let policy = SecurityPolicy::new().with_strict(true).with_tags(&["if"]).with_filters(&["upper"]);
let sandbox = Sandbox::new(env, policy)?;
sandbox.render("user-template.twig", &context)?;   // `{{ x|lower }}` -> SecurityNotAllowedFilterError
```

Follows upstream: `{% sandbox %}`, `include(..., sandboxed=true)`, `render_sandboxed()`, method and
property allow-lists, and the 3.x deprecations around the always-allowed set.

### Charsets

| Boundary | API | Notes |
| --- | --- | --- |
| Inside the engine | UTF-8 `String`s | built-in, zero dependencies |
| Input | `BytesLoader` | UTF-8 built-in; full WHATWG charsets (GBK, GB18030, Big5, ISO-8859-x, …) via `twig-encoding` |
| Output | `Environment::render_bytes` | encodes into the configured `charset` |
| `convert_encoding` | filter | provided by `twig-encoding::EncodingExtension` (follows PHP's `iconv()` semantics) |

Run the charset example: `cargo run -p twig-encoding --example charsets`.
### Errors

| Item | Detail |
| --- | --- |
| Type | one `Error` with an `ErrorKind` that maps to Twig's exception classes (`php_class()`) |
| Messages | byte-identical to PHP, including `in "name" at line N` and "Did you mean" suggestions |
| Debug pages | errors keep their `Source`; `Error::source_excerpt(2)` returns the failing lines |


### Streaming & built-in Twig Extra extensions

- **True `std::io::Write` streaming:** `Environment::render_to_writer`, `TemplateRef::render_to_writer`, and `Sandbox::render_to_writer` stream top-level output directly into any `Write` sink while respecting `max_output_bytes` and preserving `set`/`apply`/macro capture buffers.
- **`serde::Serialize` support (feature `serde`):** `Value::from_serialize`, `Array::from_serialize`, and `render_serialize` render any `#[derive(Serialize)]` struct without implementing `ToValue`.
- **Zero-dependency Twig Extras (`twig_rs::ext`):**
  - `HtmlExtension` — `html_classes(...)` (strings + conditional maps) and `data_uri` (RFC 4648 base64; the media type is guessed from seven built-in types, and `HtmlExtension::new().with_mime_guesser(..)` puts a host guesser in front of them).
  - `TranslationExtension` — framework-agnostic `Translator` trait, `MapTranslator`, and `trans` filter (`arguments`, `domain`, `locale`).
  - `StringExtension` — `slug` filter and chainable `u` (`UnicodeString`: `truncate`, `wordwrap`, `camel`, `snake`, `title`, `trim`, `slice`, `replace`, `startsWith`, `endsWith`, `containsAny`, `length`). The built-in slugger follows Symfony's `AsciiSlugger` for Latin, Cyrillic, Greek, Georgian, Armenian, Hebrew and Arabic text, with ICU's transliteration rules compiled in (no ICU library) and the locales `ru`, `uk`, `be`, `bg`, `sr`, `mk`, `kk`, `ky`, `mn`, `az`, `tk`, `uz`, `el`, `ka`, `hy`, `he`, `ar`, `fa`, `ps`, `de` and `en`; it is checked against PHP with intl and glibc iconv. Other scripts (Han, Hangul, kana, Thai and more) separate words where upstream transliterates them; `StringExtension::new().with_slugger(..)` replaces the slugger.
  - `ObfuscateExtension` — `obfuscate`, `obfuscate_email`, `obfuscate_link` render addresses and outgoing links as mixed character references, or (mode `Script`) keep the destination out of the markup until `obfuscate_script()` restores it in the browser. A deterrent against simple crawlers, not a security boundary.
  - `UrlSchemes` — the link-destination policy shared by `ObfuscateExtension` and `twig-rs-markdown`: relative URLs plus `http`, `https`, `mailto`, `tel` by default; `UrlSchemes::new().allow("myapp")?` permits an application protocol.

See [examples/rust-axum](examples/rust-axum/README.md) for a complete Axum server example.
## Features (crate `twig-rs`)

| Feature | Default | What it adds |
| --- | --- | --- |
| `unstable-ast` | yes | `twig_rs::ast`: the node tree, visitors, `ast::dump` (shape follows Twig's node classes; may change) |
| `date` | yes | `date`, `date_modify`, DateTime/DateInterval host values (zero-dep RFC 8536 TZif + POSIX-TZ parser; reads `/usr/share/zoneinfo` on Unix or uses an environment provider; the thread-default `set_tz_provider` applies outside renders and to environments without one) |
| `derive` | no | `#[derive(ToValue)]`, `#[derive(Template)]`, `derive::TemplateSet` ([docs/derive.md](docs/derive.md)); proc-macro crate without dependencies |
| `embed` | no | `templates!`, `embed_templates!`, `template!` ([docs/embedding.md](docs/embedding.md)); implies `derive` |
| `serde` | no | `Value::from_serialize`, `Array::from_serialize`, `render_serialize` for any `serde::Serialize` type |

Everything compiles for `wasm32-unknown-unknown` (`cargo check -p twig-rs --target wasm32-unknown-unknown`).
The default build (as well as `derive`/`embed`) has **zero external third-party dependencies** (`cargo tree -p twig-rs`).
Non-UTF-8 WHATWG charsets and `convert_encoding` live in the separate [`twig-encoding`](crates/twig-encoding/README.md) crate.

## Repository layout

| Path | Contents |
| --- | --- |
| `crates/twig` | the zero-dependency engine (`twig-rs`) |
| `crates/twig-embed` | zero-dependency proc macros for `derive` and `embed` |
| `crates/twig-encoding` | optional WHATWG charset & `convert_encoding` extension (`encoding_rs`) |
| `crates/twig-markdown` | optional CommonMark / GFM `markdown_to_html` extension (`pulldown-cmark`, safe-by-default) |
| `crates/twig-intl` | optional zero-dependency subset of `twig/intl-extra`: number, currency and date formatting plus country/language/currency/locale/timezone names for 33 languages (Europe, US, Chinese, Russian, Japanese) generated from CLDR 48, one cargo feature per language (`lang-de`, ...; all enabled by default) and `datetime` for the date filters (default; without it the crate does not need the `date` feature of `twig-rs`); limits in its README |
| `crates/twig-wasm` | wasm bindings; npm wrapper in `packages/twig-wasm` |
| `crates/twig-conformance` | fixture runner, golden tests, ratchet (`conformance/status.toml`), classification (`conformance/php-only.toml`) |
| `crates/xtask` | repo checks without third-party dependencies (`check-file-size`, `check-doc-links`, `wasm-size-check`) and `site`, which renders the documentation site in `site/` with twig-rs |
| `vendor/twig` | git submodule, Twig 3.31.1 (reference and fixtures) |
| `conformance/golden` | checked-in PHP-Twig golden fixtures used by parity tests |
| `fuzz/` | standalone `cargo-fuzz` targets (lexer, parser, sandboxed render, PCRE) |
| `bench/`, `examples/`, `packages/` | benchmarks, runnable examples, npm packages |
| `docs/` | index in [docs/README.md](docs/README.md); layout and data flow in [docs/architecture.md](docs/architecture.md) |
## Development

```sh
git submodule update --init
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace                       # no PHP needed
cargo run -q -p twig-conformance --bin conformance
cargo xtask check-file-size
cargo xtask check-doc-links
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
cargo bench -p twig-rs --bench engine
```
[docs/conventions.md](docs/conventions.md): domain modules, files under 500 lines, unit tests with at
least 90 % line coverage per file, no `unwrap`/`expect`/`panic!` in engine code.

## Performance

Warm render of a complex layout (4 inheritance levels, macros, includes, loops; median ms, one
machine; details in [docs/benchmark-matrix.md](docs/benchmark-matrix.md)):

| | small | medium | large |
|---|---|---|---|
| twig-rs (native) | 0.38 | 3.22 | 28.11 |
| PHP Twig 3.31.1, opcache | 0.53 | 4.45 | 41.57 |
| twig-wasm in Node / Bun / Chrome | 1.12 / 1.08 / 1.08 | 8.88 / 8.37 / 8.42 | 76.8 / 73.1 / 73.2 |
| twig-wasm in Firefox / WebKit | 1.23 / 1.12 | 9.50 / 8.75 | 85.0 / 76.0 |
| twig-wasm in Ladybird 2026.50 (alpha, LibJS) | 3.29 | 25.7 | 236 |

| Other numbers | Value |
| --- | --- |
| Cold start (new process, Twig cache off) | twig-rs 2x to 18x faster than PHP |
| 8 threads on 8 P-cores | 8.0x scaling ([docs/parallelism.md](docs/parallelism.md)) |


Head-to-head against other Rust template engines (`minijinja` 3.1.0, `tera` 2.4.0; context built once per engine, 50 samples, median of three runs, byte-identical HTML; reproduce with `cargo run --release --manifest-path bench/rust-bench/Cargo.toml --features compare -- compare`):

| Workload | twig-rs median (µs) | minijinja median (µs) | tera median (µs) |
| --- | ---: | ---: | ---: |
| Simple page | 0.54 | 0.38 | 0.35 |
| Table / 200 items | 233.90 | 178.08 | 122.58 |
| Inheritance + loop / 50 items | 15.62 | 14.50 | 13.00 |

Memory added by one render process on the medium page, over the empty runtime, context data excluded
([docs/memory.md](docs/memory.md)); browser numbers are PSS over all processes:

| twig-rs | PHP 8.5, opcache | twig-wasm Node | twig-wasm Chrome | twig-wasm Firefox |
| --- | --- | --- | --- | --- |
| 1.9 MB | 5.3 MB | 34.5 MB | 50.6 MB | 88.5 MB |

## More

| Doc | What |
| --- | --- |
| [docs/examples.md](docs/examples.md) | Rust, Node, browser and React use cases, copy-pasteable |
| [docs/gap-analysis.md](docs/gap-analysis.md) | what is still missing to make the library easy to adopt |
| [docs/memory.md](docs/memory.md), [docs/benchmark-matrix.md](docs/benchmark-matrix.md), [docs/parallelism.md](docs/parallelism.md) | measurements |
| [SECURITY.md](SECURITY.md) | vulnerability reporting, sandbox threat model, and runtime limits |

## Licence

MIT, see [LICENSE-MIT](LICENSE-MIT). Twig is BSD-3-Clause and
twig-rs reproduces behaviour and test cases from it: see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
