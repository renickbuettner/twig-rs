# twig-rs

A from-scratch Rust implementation of the [Twig](https://twig.symfony.com) template language.

**Status:** early planning. Nothing is usable yet.

## Goals

1. **Feature parity with Twig 3.x** — syntax, tags, filters, functions, tests, operators, escaping and inheritance, verified against the reference PHP implementation.
2. **Extra features** on top of parity (to be defined later, always opt-in so parity mode stays strict).

## Deploy targets

| Target | Audience |
| --- | --- |
| Rust crate | Any Rust application can depend on it. |
| WASM package (npm) | Any Node/browser project can import it and render templates client-side. |

## Documentation

See [`docs/`](docs/). The implementation plan lives in [`docs/plan.md`](docs/plan.md).
