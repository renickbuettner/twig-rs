# Gap analysis: what is missing to make twig-rs easy to adopt

Status as of 2026-12-09, all work merged to `main`. Nothing is published (deferred by owner decision, see [decisions.md](decisions.md)). Below: current state, 44 gap rows by section with priority and status, dependencies with measured numbers, release order.

Priorities: **P0** blocks a first public release, **P1** needed for a good first impression, **P2** later. *Done* = merged to `main`.

## Status overview

| Section | Rows | P0 | P1 | P2 | Done |
| --- | --- | --- | --- | --- | --- |
| 1. Release and packaging | 8 | 5 | 3 | 0 | 0 |
| 2. Public API and developer experience | 17 | 2 | 10 | 5 | 7 (3 with open follow-ups) |
| 3. JavaScript, browser and React | 9 | 0 | 4 | 5 | 0 |
| 4. Twig ecosystem | 3 | 0 | 2 | 1 | 0 |
| 5. Quality and trust | 7 | 2 | 5 | 0 | 0 |
| 6. Integrations and tooling | 4 | 0 | 0 | 4 | 0 |
| **Total** | **48** | **9** | **24** | **15** | **7** |

## Where we stand

| Area | State |
| --- | --- |
| Twig 3.31.1 language parity | 483/483 conformance fixtures pass; documented differences in [parity.md](parity.md) |
| Speed | 1.4x to 1.5x faster than PHP Twig with opcache warm, 1.9x to 18x cold ([benchmark-matrix.md](benchmark-matrix.md)) |
| Memory | 2 to 7 MB added per render process, no growth over repeated renders ([memory.md](memory.md)) |
| Threads | `Environment` is `Send + Sync`; scales to the hardware ceiling with one per thread ([parallelism.md](parallelism.md)) |
| WebAssembly | 330 KB gzip default build, within 3x of native, Node, Bun, Chrome, Firefox, WebKit measured |
| Examples | Rust CLI (with the derives), Rust HTTP server, Node, browser, React component, Vite app ([examples.md](examples.md)) |
| Dependencies | `twig-rs` has **zero** external third-party dependencies in default and `--all-features` builds; `date` uses the in-house TZif resolver and `derive`/`embed` use the dependency-free proc-macro crate (section 7) |
| Template DX | `templates!`/`template!`/`embed_templates!`, `#[derive(ToValue, Template)]`, `context!`, builder, auto-reload, relative names, bounded cache ([derive.md](derive.md), [embedding.md](embedding.md), [loaders.md](loaders.md), [template-cache.md](template-cache.md)) |
| Licence | MIT |

## 1. Release and packaging

| Gap | Prio | Notes |
| --- | --- | --- |
| Crates are `publish = false`, version `0.0.0` | P0 | Decide the first version (suggest `0.1.0`), remove `publish = false` from `twig-rs` and `twig-wasm` only when publishing is approved. |
| Names | P0 | Checked on 2026-12-09: crates.io `twig-rs` and `twig-wasm` are free, `twig` is taken; npm `twig-wasm` and `twig-react` are free. Reserve by publishing `0.1.0`. |
| No declared MSRV | P0 | Set `rust-version` and test it in CI. The project builds with a very new compiler (1.99); users will ask. |
| Crate metadata | P0 | `readme`, `keywords`, `categories` (`template-engine`, `web-programming`), `documentation`, `homepage`, per-crate README and LICENSE in each package directory. |
| docs.rs configuration | P1 | `[package.metadata.docs.rs]` with `all-features` and `--cfg docsrs`, feature badges. |
| npm package build | P0 | `packages/twig-wasm/dist` is generated and gitignored: add `prepack` that builds it, check the tarball with `npm pack --dry-run`, publish with provenance. |
| Release automation | P1 | A tag-triggered workflow with dry-run first, a release checklist, `cargo-semver-checks` against the previous tag. |
| Changelog and versioning policy | P1 | CHANGELOG exists; write down what is stable (see section 2) and the Twig-version policy (3.x only, how new Twig minors are adopted). |

## 2. Public API and developer experience

| Gap | Prio | Notes |
| --- | --- | --- |
| Building a context is verbose | P1 | **Done**: `context!` (shorthand keys, `..parent`), `render` takes `impl AsRef<Array>`, builder (`Environment::builder()`). |
| Conversion from Rust data | P1 | **Done without a dependency**: `ToValue` (by reference; std types, `Vec<T>`, maps, `Option`, smart pointers) and `#[derive(ToValue)]`. Still open: an optional `serde` feature (`Serialize` -> `Value`) for hosts that only have `Serialize` types; for cms-rs a `serde_json::Value` -> `twig_rs::Value` converter (about 40 lines) in the adapter is enough. Note: `context!` no longer accepts types that only implement `Into<Value>`. |
| Template files next to the code | P1 | **Done**: `templates!` (disk in debug, embedded in release), `template!`, `embed_templates!`, and `#[derive(Template)]` with `path`/`source`. Open: verify the derive's path lookup under rust-analyzer, `--remap-path-prefix`, Windows and path dependencies outside the workspace (`Span::local_file()` was verified for `cargo run/test/--release` only). |
| Includer-relative names (`./partial.twig`) | P2 | **Done**, opt-in and off by default so Twig parity is unchanged (`relative_template_names`). Open decision: climbing above the root is swallowed by `ignore missing` (matches PHP). |
| Bounded in-memory template cache | P1 | **Done**: `template_cache_limit` with `CacheLimit::mib(n)`, CLOCK eviction, no write per hit, stampede protection, `cache_stats()`. Default is still unbounded (today's behaviour). The size estimate is calibrated at 0.84x to 1.02x of the measured heap; RSS is about 1.2x to 1.5x the limit (documented guess). A limit below one template's size makes `include` recompile on every use (17x slower in the test), so set it above the working set. |
| Auto-reload for development | P1 | **Done**: `auto_reload` checks mtime and size once per template per render. The derive reload is second-granular. |
| Compile-time template syntax check | P2 | Not built: needs a crate split (`twig-rs` depends on `twig-embed`) and a syntax-only parse mode. Use `testing::check_templates` in a test and `strict_variables` in development. |
| API documentation | `docs/api.md` now includes the quick start and feature map. Still open: doc tests for every public entry point, a "coming from PHP Twig" page and an extension-writing guide (filters, functions, tests, token parsers). |
| Stable surface | P0 | `unstable-ast` is documented as unstable; decide which modules are 0.x-stable, mark the rest `#[doc(hidden)]` or behind the feature, and run `cargo-semver-checks` in CI. |
| Errors | P1 | Make sure every error carries template name, line and a source excerpt, and that `Display` output is readable in a terminal (examples show `?` for a missing template name in JS). |
| `FilesystemLoader` takes `&str` | P1 | **Done**: `AsRef<Path>`, `from_dir`, `rooted`. |
| Docs on configuration order | P1 | `set_loader`, `add_global`, `add_filter` need `&mut` before the `Environment` is placed in an `Arc`. |
| No async API | P2 | Rendering is CPU-bound and synchronous; document it and show `spawn_blocking` in the HTTP example for async servers. |
| True streaming output / `std::io::Write` | P1 | Rendering currently returns a `String` (or bytes through separate encoding support); no writer-based streaming API. Large outputs are accumulated in memory. |
| `no_std` | P2 | The engine requires `std`; supporting `no_std` would need a crate/API design and alloc-only audit. |
| Reverse `FromValue` / deserialization | P1 | `ToValue` covers host-to-template conversion; there is no general typed conversion from template `Value`s back to Rust data. |
| Structured diagnostics (`miette`/`ariadne`) | P2 | Errors provide source excerpts, but there is no rich terminal diagnostic renderer or optional `miette`/`ariadne` integration. |

## 3. JavaScript, browser and React

| Gap | Prio | Notes |
| --- | --- | --- |
| Directory loader for Node | P1 | Every Node loader must guard against `../` traversal by hand. Ship a small `fsLoader(dir)` in a Node-only entry point. |
| Prefetching templates in browsers | P1 | `preload(names, fetchSource)` instead of hand-written `fetch` + `addTemplates`. |
| `TwigError` fields | P2 | `templateName` and `line` are optional; set `templateName` for loader errors. |
| React package untested with TypeScript | P1 | `index.d.ts` was never type-checked with `tsc` and `@types/react`; async rendering path is only covered by a browser check, not by an automated test. |
| React: sync build and SSR | P2 | The sync build needs `wasmBytes` supplied by the caller; add a helper export for bundlers and a server-rendering example. |
| React: instance lifetime | P2 | Options changes after mount are ignored (documented); decide whether to recreate. |
| Other frameworks | P2 | Vue and Svelte wrappers are a few lines each on top of the same core; wait for demand. |
| Runtime coverage | P1 | CI does not run the JS tests in Bun or Deno or in browsers other than Chrome. The podman scripts exist and can be wired into CI. |
| Edge runtimes | P2 | 330 KB gzip fits typical worker limits; add a Cloudflare Workers and a Deno Deploy example and test them. |

## 4. Compatibility with the Twig ecosystem

| Gap | Prio | Notes |
| --- | --- | --- |
| Official Twig extension packages | P1 | Implemented as opt-in extensions: `html-extra` (`html_classes`, `data_uri`), `string-extra` (`u`, `slug`; `slug` follows Symfony's `AsciiSlugger` for Latin, Cyrillic, Greek, Georgian, Armenian, Hebrew and Arabic, other scripts are not transliterated), `markdown-extra` (`markdown_to_html`, crate `twig-rs-markdown`), and a subset of `intl-extra` (crate `twig-intl`: number, currency and date formatting, display names; CLDR 48 data for 33 languages). Not implemented: the remaining `html-extra` functions (`html_attr`, `html_cva`), `singular`/`plural`, the `intl-extra` bulk-name functions, `collate`, `format_list`, spellout/duration number styles, `cache-extra`, `inky-extra`, `cssinliner-extra`. |
| Symfony-specific filters | P2 | `path`, `asset`, `trans` belong to the framework, not Twig. Document how to register equivalents. |
| Host objects | P1 | Document how Rust structs expose properties and methods to templates (the object model in `value` and the `objects` tests) with a runnable example. |

## 5. Quality and trust

| Gap | Prio | Notes |
| --- | --- | --- |
| CI is manual and runs on Linux and the stable compiler only | P0 | CI is `workflow_dispatch` only (cost decision, 2026-12-09); it ran green once on the rewritten history (run 48345162631, 2026-12-09); start it by hand before releases (`gh workflow run CI --ref main`). It checks fmt, clippy, tests for the default, `--all-features` and `--no-default-features` sets of `twig-rs`, conformance, wasm32 build, file sizes, wasm size budget, and `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`. Add: macOS and Windows; MSRV; examples (`docs/examples.md` lists the commands); coverage gate stated in conventions. |
| No fuzzing | P1 | Parser, lexer and the compact regex matcher are exposed to untrusted input in sandbox use. Add `cargo-fuzz` targets (a `fuzz/` crate, not a dependency of the library) and run them for a while before release. |
| Supply chain | P1 | Add `deny.toml` (licence allow-list: MIT, Apache-2.0, Unlicense, Zlib, BSL-1.0, BSD-3-Clause) and run `cargo deny` and `cargo audit` in CI. |
| Security policy | P0 | No project-root `SECURITY.md` exists (the vendored Twig policy under `vendor/` is not the project's reporting policy). Add project reporting guidance and a threat model for the sandbox and limits (`maxSteps`, `maxOutputBytes`, nesting), plus a note on regex backtracking in `matches`. |
| Benchmarks against other Rust engines | P1 | Only PHP Twig is compared. Readers will ask about Tera, MiniJinja, Askama and Handlebars. A fair comparison needs the same template translated to each syntax; do it with caveats stated (Askama compiles templates, so it is not a like-for-like interpreter). |
| Community files | P1 | CONTRIBUTING, CODE_OF_CONDUCT, issue and PR templates, a roadmap page, README badges (CI, crates.io, docs.rs, npm, licence). |

## 6. Integrations and tooling

| Gap | Prio | Notes |
| --- | --- | --- |
| Web framework glue | P2 | `axum`, `actix-web`, `rocket` responders as separate small crates (`twig-axum`, ...) so that the core keeps zero dependencies. The `std::net` example already shows the pattern. |
| Command line tool | P2 | `twig-rs render`, `lint` and `check` for CI and for editors; can reuse the existing parser errors. |
| Editor support | P2 | Twig syntax highlighting already exists in most editors; an LSP is out of scope for now, but error positions with line and column are needed for it. |
| Precompilation | P2 | Parse templates at build time (the embedding macro could store a serialized form). Only worthwhile if cold start matters; the cold render is already 1.9x to 18x faster than PHP. |

## 7. Dependencies (owner preference: as few as possible)

Measured `cargo tree -e normal` facts are superseded by the in-house date/TZif and encoding work: `twig-rs` has **zero external third-party dependencies** with default features and with `--all-features`. `derive`/`embed` use `twig-embed`, a dependency-free workspace proc-macro crate.

| Dependency | Used for | State |
| --- | --- | --- |
| Removed crates (`indexmap`, `foldhash`, `xxhash-rust`) | map and hashing | Replaced by in-house `value::ordmap` and `hash` implementations; none is a `twig-rs` dependency. |
| `date` | date filters/functions and time-zone resolution | Default; in-house TZif parser reads `/usr/share/zoneinfo`, uses an environment provider while rendering, or uses thread-default `set_tz_provider` outside renders and for environments without one; no third-party dependency. |
| `twig-encoding` | `convert_encoding`, WHATWG charsets, `BytesLoader`, `render_bytes` | Separate crate; charset dependencies do not enter `twig-rs`. |
| `pcre-fancy` | optional alternative matcher | Not a `twig-rs` feature; the default compact matcher is in-house. |
Current `twig-rs` features are `unstable-ast` and `date` by default, with opt-in `derive` and `embed`; there is no bundled tzdb feature. These historical binary-size measurements and the old `encoding`/`pcre-fancy` feature decision no longer describe the current crate.

| Other crate | Dependencies | Reach library users |
| --- | --- | --- |
| `twig-conformance`, `bench/rust-bench` | `serde_json`, `regex`, `rayon` | no |
| `twig-wasm` | `wasm-bindgen` (unavoidable for the JS bindings) | wasm users |
| `twig-embed` (proc-macro) | none | no |

Open: `deny.toml` in CI to keep it that way.

## 8. Suggested order

```mermaid
flowchart LR
    A["Done: DX, caches, derives,<br/>zero-dependency core"] --> B["1. Before any publish (P0)"]
    B --> C["2. Make it pleasant (P1)"]
    C --> D["3. Grow (P2)"]
    B --> P{"Owner approves publish?"}
    P -->|yes| R["0.1.0 on crates.io and npm"]
```

| Step | Items | Status |
| --- | --- | --- |
| 1. Before any publish (P0) | API guide and doc tests, stable-surface decision, MSRV, crate metadata, CI matrix, `SECURITY.md`, third-party notices, npm `prepack` | open |
| 2. Make it pleasant (P1) | optional `serde` feature, Node `fsLoader`, browser preload, fuzzing, deny/audit, benchmark against other Rust engines, community files | open; template DX, caches, relative names, auto-reload, `ToValue` and derives are done |
| 3. Grow (P2) | framework glue crates, CLI, more Twig extension packages, edge-runtime examples | open |

## Branches

| Branch | State |
| --- | --- |
| all feature work | merged to `main` |
| `exp/rwlock-cache` | earlier lock experiment, superseded by the bounded cache; deleted locally, remove on `origin` if it still exists |

## Unmeasured or unverified (carry-over)

- CI ran green once (2026-12-09) but only when started by hand; the artifact page was never rendered by a viewer; Mermaid diagrams in the docs were not rendered by a tool.
- wasm run time of the in-house hasher, and a Node run of the new wasm build (the Node benchmark trapped for both
  baseline and candidate in the worktrees; not investigated).
- `full` wasm variant not built in the latest checks.
- Derive path lookup under rust-analyzer, `--remap-path-prefix`, Windows; eager `Array` contexts vs. large data
  (no benchmark).
- Publishing to crates.io and npm is deferred by decision; names were free on 2026-12-09.
