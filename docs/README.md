# Documentation

Index of everything under `docs/`, grouped by audience.
Start with the path below; each row says what a file is for and who needs it.

## Start here

| Step | Read | You get |
| --- | --- | --- |
| 1 | [../README.md](../README.md) | what twig-rs is, install, parity and performance numbers |
| 2 | [examples.md](examples.md) | runnable use cases: Rust, Node, browser, React |
| 3 | [api.md](api.md) | modules, stability, extension points, features |
| 4 | [architecture.md](architecture.md) | crates and the render data flow (contributors) |

## Using the library

| Doc | Purpose | Audience |
| --- | --- | --- |
| [examples.md](examples.md) | map of the example projects with run commands | everyone |
| [api.md](api.md) | public API map, error model, thread safety, feature flags | Rust users |
| [loaders.md](loaders.md) | loaders and environment setup, path arguments | Rust users |
| [derive.md](derive.md) | `ToValue`, `#[derive(Template)]`, `testing::check_templates` | Rust users |
| [embedding.md](embedding.md) | `templates!`, `embed_templates!`, `template!`: templates next to the code | Rust users |
| [template-cache.md](template-cache.md) | bounding the compiled-template cache | server operators |
| [relative-names.md](relative-names.md) | opt-in includer-relative template names | Rust users |
| [wasm-size.md](wasm-size.md) | wasm variants, sizes, regex backend, budget | JS users, maintainers |

## Understanding the engine

| Doc | Purpose | Audience |
| --- | --- | --- |
| [architecture.md](architecture.md) | crate layout, render pipeline, extension points (diagrams) | contributors |
| [parity.md](parity.md) | measured parity with Twig 3.31.1, known deviations, skip classification | contributors, evaluators |
| [hashing.md](hashing.md) | in-house hashing that keeps the core dependency-free | contributors |
| [ordmap.md](ordmap.md) | the in-house ordered map behind `Array` | contributors |
| [conventions.md](conventions.md) | code conventions | contributors |

## Measurements

| Doc | Purpose | Audience |
| --- | --- | --- |
| [benchmarks.md](benchmarks.md) | Rust vs PHP Twig: method and results | evaluators |
| [benchmark-matrix.md](benchmark-matrix.md) | generated matrix: native, PHP, wasm in several runtimes | evaluators |
| [memory.md](memory.md) | generated memory numbers per runtime | evaluators |
| [parallelism.md](parallelism.md) | multi-thread scaling options and measurements | server operators |
| [performance.md](performance.md) | log of interpreter optimisations | contributors |

## Planning

| Doc | Purpose | Audience |
| --- | --- | --- |
| [plan.md](plan.md) | implementation plan and architecture decisions | maintainers |
| [gap-analysis.md](gap-analysis.md) | what is missing to make the library easy to adopt | maintainers |
| [decisions.md](decisions.md) | decision log (date, reason, who decided, status) and decisions still pending | maintainers |
| [glossary.md](glossary.md) | terms used across the docs (Environment, Loader, Gate, ordmap, ...) | everyone |

## Other READMEs

| File | Purpose |
| --- | --- |
| [../packages/twig-wasm/README.md](../packages/twig-wasm/README.md) | npm package: API, options, limits |
| [../packages/twig-react/README.md](../packages/twig-react/README.md) | React component and hook |
| [../tools/php-oracle/README.md](../tools/php-oracle/README.md) | regenerating golden files from PHP |
