# Gap analysis: what is missing to make twig-rs easy to adopt

Status as of 2026-12-09. Priorities: **P0** blocks a first public release, **P1** needed for a good first
impression, **P2** later. Items marked *in progress* are being built on branches (see the end).
Nothing here has been published: publishing to crates.io and npm is deferred by decision.

## Where we stand

| Area | State |
| --- | --- |
| Twig 3.31.1 language parity | 483/483 conformance fixtures pass; documented differences in [parity.md](parity.md) |
| Speed | 1.4x to 1.5x faster than PHP Twig with opcache warm, 1.9x to 18x cold ([benchmark-matrix.md](benchmark-matrix.md)) |
| Memory | 2 to 7 MB added per render process, no growth over repeated renders ([memory.md](memory.md)) |
| Threads | `Environment` is `Send + Sync`; scales to the hardware ceiling with one per thread ([parallelism.md](parallelism.md)) |
| WebAssembly | 330 KB gzip default build, within 3x of native, Node, Bun, Chrome, Firefox, WebKit measured |
| Examples | Rust CLI, Rust HTTP server, Node, browser, React component, Vite app ([examples.md](examples.md)) |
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
| Building a context is verbose | P1 | `Array::new()` + `insert_str` + `Value::array(..)`. A `context!` macro and `render` taking something lighter are *in progress* (branch `names-loader`). |
| No conversion from Rust data | P1 | An optional `serde` feature (`Serialize` -> `Value`) is what most users expect from a template library; it must stay opt-in because of the dependency preference. A zero-dependency alternative is a small `IntoValue` trait with impls for std types and a derive (see [embedding.md](embedding.md) once merged for the assessment). |
| Template files next to the code | P1 | Directory loader with reload in debug, embedding in release, one call site: *in progress* (branch `embed`). |
| Includer-relative names (`./partial.twig`) | P2 | Opt-in, off by default so Twig parity is unchanged: *in progress* (branch `names-loader`). |
| Bounded in-memory template cache | P1 | Fixed budget such as 64, 128 or 256 MiB with eviction, no per-hit write: *in progress* (branch `cache-limit`). Today the cache is unbounded and also holds string templates. |
| Auto-reload for development | P1 | `is_fresh` is never called in the load path today: *in progress* (branch `names-loader`). |
| API documentation is thin | P0 | `docs/api.md` is 99 lines. Needs a guide in rustdoc (crate-level docs with a quick start), doc tests for every public entry point, a "coming from PHP Twig" page and an extension-writing guide (filters, functions, tests, token parsers). |
| Stable surface | P0 | `unstable-ast` is documented as unstable; decide which modules are 0.x-stable, mark the rest `#[doc(hidden)]` or behind the feature, and run `cargo-semver-checks` in CI. |
| Errors | P1 | Make sure every error carries template name, line and a source excerpt, and that `Display` output is readable in a terminal (examples show `?` for a missing template name in JS). |
| `FilesystemLoader` takes `&str` | P1 | Accept `AsRef<Path>`: *in progress*. |
| Docs on configuration order | P1 | `set_loader`, `add_global`, `add_filter` need `&mut` before the `Environment` is placed in an `Arc`. |
| No async API | P2 | Rendering is CPU-bound and synchronous; document it and show `spawn_blocking` in the HTTP example for async servers. |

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
| Official Twig extension packages | P1 | The core extension is covered. Not implemented (to be confirmed against `docs/parity.md`): `html-extra` (`html_classes`, `data_uri`), `intl-extra` (`format_date`, `format_number`, `country_names`), `markdown-extra`, `string-extra` (`u`, `slug`), `cache-extra`, `inky-extra`, `cssinliner-extra`. Decide which are in scope; `string-extra` and `html-extra` are the cheapest and most used. |
| Symfony-specific filters | P2 | `path`, `asset`, `trans` belong to the framework, not Twig. Document how to register equivalents. |
| Host objects | P1 | Document how Rust structs expose properties and methods to templates (the object model in `value` and the `objects` tests) with a runnable example. |

## 5. Quality and trust

| Gap | Prio | Notes |
| --- | --- | --- |
| CI runs on Linux and the stable compiler only | P0 | It already checks fmt, clippy, tests, conformance, the wasm32 build, file sizes and the wasm size budget. Add: macOS and Windows; MSRV; `cargo doc -D warnings`; the examples (`docs/examples.md` lists the commands); the coverage gate stated in conventions. |
| No fuzzing | P1 | Parser, lexer and the compact regex matcher are exposed to untrusted input in sandbox use. Add `cargo-fuzz` targets (a `fuzz/` crate, not a dependency of the library) and run them for a while before release. |
| Security policy | P0 | `SECURITY.md`, a threat model for the sandbox and limits (`maxSteps`, `maxOutputBytes`, nesting), a note on regex backtracking in `matches`. |
| Supply chain | P1 | Add `deny.toml` (licence allow-list: MIT, Apache-2.0, Unlicense, Zlib, BSL-1.0, BSD-3-Clause) and run `cargo deny` and `cargo audit` in CI. |
| Third-party notices | P0 | `THIRD_PARTY_NOTICES.md` lists Twig only; `encoding_rs` has a BSD-3-Clause part that requires its notice. |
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

Measured with `cargo tree` on 2026-12-09. The core crate with `--no-default-features` has **3 direct and 5
transitive** crates. The default build adds 17 more, all because of four optional features.

| Dependency | Used for | Replace by in-house code? | Recommendation |
| --- | --- | --- | --- |
| `foldhash` | hasher for the PHP-array map and the callable tables (4 call sites) | about 40 to 80 lines | **done** on branch `hashing`: `hash::FoldState` (about 200 lines incl. the wasm32 flavour) for `Array`, std's default hasher for the never-iterated native tables; gate in `docs/hashing.md` |
| `xxhash-rust` | the `__string_template__<hash>` name of `createTemplate` and `EmbeddedLoader::cache_key` (PHP-compatible `xxh3_128`, `xxh3_64`) | about 300 to 400 lines, must be bit-exact | **done** on branch `hashing`: scalar `hash::xxh3` (about 400 lines in three files plus tests), 37 literal reference vectors plus the upstream fixture |
| `indexmap` (+ `hashbrown`, `equivalent`) | the insertion-ordered `Array`, the hottest data structure | about 300 to 500 lines of safe Rust | in-house `value::ordmap` on branch `ordmap` (`docs/ordmap.md`); merge only after the benchmark gate there shows no regression |
| `jiff` (+ `jiff-core`, tz data) | `date` feature, time zone resolution only (calendar math is already in-house) | 500 to 800 lines for a TZif parser and POSIX-TZ rule | stays default (`date`, `tzdb-bundled`); replace later, test against `jiff` as a dev dependency |
| `encoding_rs` (+ 5 small crates) | `convert_encoding` and non-UTF-8 charsets | single-byte and UTF-16 about 300 lines; CJK needs about 100 KB of tables | opt-in (default off since option C); optionally split single-byte (in-house) from CJK (`encoding_rs`) |
| `fancy-regex` (+ 6 crates, about 190k lines) | the `matches` operator with full Unicode, feature `pcre-fancy` | the in-house compact matcher (1.8k lines) already exists and is the default and what wasm uses | opt-in (default off since option C); not additive, see `docs/api.md` |

Decision (owner, 2026-12-09, option C): `encoding` and `pcre-fancy` are opt-in; `date` and `tzdb-bundled` stay default (`default = ["unstable-ast", "date", "tzdb-bundled"]`). Originally proposed: make all heavy features opt-in (`default = ["unstable-ast"]`).
A default user then has 3 crates instead of 21. The cost is behavioural: `matches` would use the compact
matcher (limited `\p{..}` classes, no linear-time guarantee) and `date`/charset support must be named
explicitly. This changes native defaults and is **your decision**. After that, replacing `foldhash`, `xxhash-rust`
and `indexmap` (all three done on the `ordmap` and `hashing` branches) gives a core with zero third-party dependencies (about 700 to 1000 lines of new code in total, only
`indexmap` is performance-relevant). Test and tool crates (`twig-conformance`, `bench/rust-bench`) have their own
dependencies (`serde_json`, `regex`, `rayon`) that do not reach library users; `twig-wasm` needs `wasm-bindgen`,
which is unavoidable for the JavaScript bindings. Optional-feature code that is not replaced stays behind its flag.

## 8. Suggested order

1. **Before any publish (P0):** API guide and doc tests, stable-surface decision, MSRV, crate metadata, CI matrix,
   `SECURITY.md`, third-party notices, npm `prepack`.
2. **Make it pleasant (P1):** merge the in-progress branches (context macro, embedding, relative names, bounded
   cache, auto-reload), serde feature or `IntoValue`, Node `fsLoader`, browser preload, fuzzing, deny/audit, benchmark
   against other Rust engines, community files.
3. **Grow (P2):** framework glue crates, CLI, more Twig extension packages, edge-runtime examples.

## In-progress work (not merged yet)

| Branch | Content |
| --- | --- |
| `cache-limit` | byte-budget template cache with eviction and statistics |
| `names-loader` | opt-in includer-relative names, loader ergonomics, auto-reload, `context!` macro |
| `embed` | zero-dependency embedding macro and `EmbeddedLoader` for template files next to the code |
| `exp/rwlock-cache` | earlier lock experiment, superseded by `cache-limit` for the cache design |
