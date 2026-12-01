# twig-rs

A from-scratch Rust implementation of the [Twig](https://twig.symfony.com) template language,
tracking **Twig 3.31.1**. No PHP at run time: the engine lexes, parses and interprets templates
itself, and reproduces PHP's scalar semantics (loose comparison, float printing, array keys,
string conversion) where templates depend on them.

> Status: pre-release (`0.0.0`, `publish = false`). The crate is not on crates.io and no npm package
> is published. The API may still change before 1.0; see [docs/api.md](docs/api.md) for what is
> stable.

## Parity

Parity is measured, not claimed. The upstream Twig 3.31.1 integration fixtures (488 `.test` files)
run against the engine, plus golden corpora generated from the PHP reference in a container.

| | |
| --- | --- |
| Upstream fixtures passing | **483 / 488** (0 failing) |
| Skipped, all classified in [`conformance/php-only.toml`](conformance/php-only.toml) | 3 PHP-only (`SplObjectStorage`, `SimpleXMLElement` iterators, `SplFileInfo`/resources), 2 false PHP-version conditions |
| Parity = pass / (total - excluded) | **100 %** |

Details, known deviations and the ported PHPUnit suites are in [docs/parity.md](docs/parity.md).
Reproduce: `cargo run -p twig-conformance --bin conformance -- --report`.

## Quick start

```toml
# Cargo.toml (path or git dependency; the crate is not published)
twig-rs = { path = "crates/twig" }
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

A struct as the context, and as its own template (feature `derive`, [docs/derive.md](docs/derive.md)):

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

Templates from directories, with namespaces, chained behind other loaders
(`cargo run -p twig-rs --example quickstart`):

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

Names are normalised like Twig 3.31 does (`./a//b`, `x/../a`, `@__main__/a`), and a name that climbs
out of the configured directories is a `LoaderError`.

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

`Extension` can also add functions, tests, tags (`parser::tags::TokenParser`), operators, node
visitors and globals; `Environment::add_global` and `register_undefined_*_callback` cover the
dynamic cases. Host data enters templates as `Value`s, or as your own types through the
[`Object`](docs/api.md) trait (properties, methods, `ArrayAccess`, iteration, `__toString`).

### Sandbox

Untrusted templates run in a dedicated environment under an allow-list policy
(`cargo run -p twig-rs --example sandbox`):

```rust
use twig_rs::{Sandbox, SecurityPolicy};

let policy = SecurityPolicy::new().with_strict(true).with_tags(&["if"]).with_filters(&["upper"]);
let sandbox = Sandbox::new(env, policy)?;
sandbox.render("user-template.twig", &context)?;   // `{{ x|lower }}` -> SecurityNotAllowedFilterError
```

`{% sandbox %}`, `include(..., sandboxed=true)`, `render_sandboxed()`, method and property
allow-lists, and the 3.x deprecations around the always-allowed set follow upstream.

### Charsets

Templates are UTF-8 `String`s inside the engine. At the boundary, `BytesLoader` decodes templates in
GBK, GB18030, Big5, ISO-8859-x and the other `encoding_rs` charsets, and `Environment::render_bytes`
encodes the output into the configured `charset` (feature `encoding`, opt-in;
`cargo run -p twig-rs --features encoding --example charsets`). `convert_encoding` follows PHP's `iconv()` semantics.

### Errors

One `Error` type with an `ErrorKind` that maps to Twig's exception classes (`php_class()`). Messages
are byte-identical to PHP, including `in "name" at line N` and "Did you mean" suggestions. Errors keep
their `Source`, so `Error::source_excerpt(2)` returns the failing lines for a debug page.

## Features (crate `twig-rs`)

| Feature | Default | What it adds |
| --- | --- | --- |
| `unstable-ast` | yes | `twig_rs::ast`: the node tree, visitors, `ast::dump` (shape follows Twig's node classes; may change) |
| `date` | yes | `date`, `date_modify`, DateTime/DateInterval host values (`jiff`) |
| `tzdb-bundled` | yes | implies `date`; the IANA tz database compiled in |
| `encoding` | no | `BytesLoader`, `render_bytes`, `convert_encoding` (`encoding_rs`); `cargo run -p twig-rs --features encoding --example charsets` |
| `pcre-fancy` | no | `matches` on `fancy-regex` instead of the in-house compact matcher. Not additive: any crate in the graph enabling it changes `matches` for everyone |
| `derive` | no | `#[derive(ToValue)]`, `#[derive(Template)]`, `derive::TemplateSet` ([docs/derive.md](docs/derive.md)); proc-macro crate without dependencies |
| `embed` | no | `templates!`, `embed_templates!`, `template!` ([docs/embedding.md](docs/embedding.md)); implies `derive` |

Everything compiles for `wasm32-unknown-unknown` (`cargo check -p twig-rs --target wasm32-unknown-unknown`).

## Repository layout

| Path | Contents |
| --- | --- |
| `crates/twig` | the engine (`twig-rs`) |
| `crates/twig-conformance` | fixture runner, ratchet (`conformance/status.toml`), classification (`conformance/php-only.toml`) |
| `vendor/twig` | git submodule, Twig 3.31.1 (reference and fixtures) |
| `tools/php-oracle` | container script that runs the PHP reference to regenerate golden files |
| `docs/` | [plan](docs/plan.md), [API map](docs/api.md), [parity](docs/parity.md), [decisions](docs/decisions.md), [benchmarks](docs/benchmarks.md), [embedding templates](docs/embedding.md), [derives](docs/derive.md) |

## Development

```sh
git submodule update --init
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace                       # no PHP needed
cargo run -q -p twig-conformance --bin conformance
tools/check-file-size.sh
cargo doc --workspace --no-deps
```

Conventions are in [docs/conventions.md](docs/conventions.md): domain modules, files under 500 lines,
unit tests with at least 90 % line coverage per file, no `unwrap`/`expect`/`panic!` in engine code.

## Performance

Warm render of a complex layout (4 inheritance levels, macros, includes, loops; median ms, one machine,
details in [docs/benchmark-matrix.md](docs/benchmark-matrix.md)):

| | small | medium | large |
|---|---|---|---|
| twig-rs (native) | 0.38 | 3.22 | 28.11 |
| PHP Twig 3.31.1, opcache | 0.53 | 4.45 | 41.57 |
| twig-wasm in Node / Bun / Chrome | 1.12 / 1.08 / 1.08 | 8.88 / 8.37 / 8.42 | 76.8 / 73.1 / 73.2 |
| twig-wasm in Firefox / WebKit | 1.23 / 1.12 | 9.50 / 8.75 | 85.0 / 76.0 |
| twig-wasm in Ladybird 2026.50 (alpha, LibJS) | 3.29 | 25.7 | 236 |

Cold (new process, Twig cache off) twig-rs is 2x to 18x faster than PHP. 8 threads scale to 8.0x
on 8 P-cores ([docs/parallelism.md](docs/parallelism.md)).

Memory added by one render process on the medium page, over the empty runtime, context data excluded ([docs/memory.md](docs/memory.md)):
twig-rs 1.9 MB, PHP 8.5 with opcache 5.3 MB, twig-wasm in Node 34.5 MB, in Chrome 50.6 MB, in Firefox 88.5 MB (browser numbers are PSS over all processes).

## More

- [docs/examples.md](docs/examples.md): Rust, Node, browser and React use cases, copy-pasteable.
- [docs/gap-analysis.md](docs/gap-analysis.md): what is still missing to make the library easy to adopt.
- [docs/memory.md](docs/memory.md), [docs/benchmark-matrix.md](docs/benchmark-matrix.md), [docs/parallelism.md](docs/parallelism.md): measurements.

## Licence

MIT, see [LICENSE-MIT](LICENSE-MIT). Twig is BSD-3-Clause and
twig-rs reproduces behaviour and test cases from it: see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
