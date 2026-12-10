# twig-rs

A Rust implementation of the [Twig](https://twig.symfony.com) template language, tracking Twig 3.31.1. It lexes, parses, and interprets templates without PHP, and reproduces PHP scalar semantics where templates depend on them.

**Zero external third-party dependencies** in the default build (and with `derive`/`embed`, which use the dependency-free `twig-embed` proc-macro crate). Supports `std::io::Write` streaming (`render_to_writer`), optional `serde::Serialize` contexts, and built-in zero-dep Twig Extra extensions (`HtmlExtension`, `TranslationExtension`, `StringExtension`). See the [API guide](https://github.com/renickbuettner/twig-rs/blob/main/docs/api.md) and [architecture](https://github.com/renickbuettner/twig-rs/blob/main/docs/architecture.md).

> Pre-1.0 (`0.2.0`): the API may still change before 1.0. Website: <https://renickbuettner.github.io/twig-rs/>.

## Quick start

```toml
[dependencies]
twig-rs = "0.2"
```
```rust
use twig_rs::loader::ArrayLoader;
use twig_rs::{Array, Environment, Value};

let mut env = Environment::new();
env.set_loader(ArrayLoader::with_templates([("hello.twig", "Hello {{ name|title }}!")]));
let mut context = Array::new();
context.insert_str("name", Value::str("twig"));
assert_eq!(env.render("hello.twig", &context)?, "Hello Twig!");
# Ok::<(), twig_rs::Error>(())
```

Examples for filesystem loaders, custom extensions, and sandboxing are in the [examples guide](https://github.com/renickbuettner/twig-rs/blob/main/docs/examples.md).

## Features

| Feature | Default | What it adds |
| --- | --- | --- |
| `unstable-ast` | yes | Exposes `twig_rs::ast`; node shape follows Twig and may change. |
| `date` | yes | Date filters/functions and date host values. Zero-dependency TZif lookup uses `/usr/share/zoneinfo` on Unix; hosts can supply zones with `set_tz_provider`. |
| `derive` | no | `#[derive(ToValue)]`, `#[derive(Template)]` and the `twig_rs::derive` API. |
| `embed` | no | `templates!`, `embed_templates!` and `template!`; implies `derive`. |
| `serde` | no | `Value::from_serialize`, `Array::from_serialize`, and `render_serialize`. |

Non-UTF-8 WHATWG charset support and `convert_encoding` are provided separately by the [`twig-encoding` crate](https://github.com/renickbuettner/twig-rs/blob/main/crates/twig-encoding/Cargo.toml).
## Conformance and licensing

The upstream Twig 3.31.1 fixture suite and known differences are documented in the [parity report](https://github.com/renickbuettner/twig-rs/blob/main/docs/parity.md). Third-party attributions are listed in [THIRD_PARTY_NOTICES.md](https://github.com/renickbuettner/twig-rs/blob/main/THIRD_PARTY_NOTICES.md). Licensed under MIT; see [LICENSE-MIT](https://github.com/renickbuettner/twig-rs/blob/main/LICENSE-MIT).
