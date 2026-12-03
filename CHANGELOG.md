# Changelog

All notable changes are listed here. The project follows [Semantic Versioning](https://semver.org)
once it has a 1.0; until then minor versions may break the API. Parity target: Twig 3.31.1.
Nothing has been published to crates.io or npm (`publish = false`).

## Unreleased

### Added

- `#[derive(Template)]` with `#[template(path = "page.twig")]` (resolved next to the `.rs` file via `Span::local_file`, then `<crate>/templates/`) or `source = "..."`, `name = "..."`: `render(&env)` / `render_to`; debug builds read the file at run time (compiled-in fallback), release builds embed it; the cache is keyed by struct, not by code hash; `derive::TemplateSet` loader for `include`/`extends` of derived templates; `Environment::load_derived`. `testing::check_templates(&env, dir)` (all parse errors with file names) and `testing::check_derived::<T>`. `docs/derive.md`; `examples/rust-cli` uses the derives.
- `#[derive(ToValue)]` (new feature `derive`, implied by `embed`; hand-parsed in `twig-embed`, still no dependencies): structs with named fields, generics, lifetimes and const parameters become an eager `Array` (`to_array()`); options `#[twig(rename = "x")]`, `skip`, `flatten`, `crate = "path"`; errors carry the span of the offending token. Tests incl. compile-error cases in `crates/twig-embed-tests`.
- `ToValue`: by-reference conversion to `Value` (all integer and float types, `char`, strings, `Option`, `Vec`, slices, arrays, `HashMap`/`BTreeMap` with string keys, `&T`/`&mut T`/`Box`/`Rc`/`Arc`, `Array`, `Markup`, `Value`); `context!` converts through it (values are borrowed, not moved), accepts the shorthand `context! { title, items }` and `..parent`. **Behaviour change:** a type that only implements `Into<Value>` is no longer accepted by `context!`; the existing `From` impls are unchanged.
- In-house insertion-ordered map `value::ordmap` (safe Rust, entries `Vec` plus an open-addressing `u32` index table, hashes stored per entry) replacing the `indexmap` dependency (and `hashbrown`, `equivalent`) behind `Array`; same observable behaviour, `foldhash` stays the hasher. Randomised oracle test, `rust-bench map` micro-benchmark, `docs/ordmap.md`.
- The core crate no longer has any third-party runtime dependency (`foldhash` and `xxhash-rust` removed; only the optional feature crates remain). New `hash` module: `FoldState`, a zero-sized folded-multiply hasher for `Array` (safe Rust, wide and 32-bit multiply flavours, `Array` shrinks from 72 to 64 bytes; found and fixed an even-multiplier clustering weakness with a probe-length test over seven key families), and a scalar `xxh3_64`/`xxh3_128` port that is bit-exact with the reference (37 literal vectors, the upstream `createTemplate` fixture; template names and `EmbeddedLoader` cache keys are unchanged). The native lookup tables use std's default hasher. `THIRD_PARTY_NOTICES.md` now carries the foldhash (Zlib), xxHash (BSD-2-Clause) and xxhash-rust (BSL-1.0) attributions that were missing. Performance gate and driver: `docs/hashing.md`, `bench/hash-gate.py`.
- In-house insertion-ordered map `value::ordmap` (safe Rust, entries `Vec` plus an open-addressing `u32` index table, hashes stored per entry) replacing the `indexmap` dependency (and `hashbrown`, `equivalent`) behind `Array`; same observable behaviour. Randomised oracle test, `rust-bench map` micro-benchmark, `docs/ordmap.md`.
- Optional byte-bounded template cache: `EnvironmentOptions::template_cache_limit: Option<CacheLimit>`
  (`CacheLimit::bytes`/`mib`), `Environment::cache_stats()` (entries, estimated bytes, hits, misses,
  evictions). Read-locked lookups with CLOCK eviction (no write per hit), single-flight compiles,
  oversize templates are not cached; the default (`None`) keeps the unbounded cache unchanged. The
  limit is approximate, see `docs/template-cache.md`.
- Opt-in includer-relative template names (`EnvironmentOptions::relative_template_names`,
  default off): `./x` / `../x` resolve against the requesting template at every name site,
  climbing above the root is an error (`docs/relative-names.md`). `Environment::resolve_template_name`.
- `EnvironmentOptions::auto_reload` (default off): re-parse templates whose file changed, via
  `Loader::is_fresh` (mtime + size for `FilesystemLoader`), at most one check per template per render.
- `Environment::builder()` (`EnvironmentBuilder`); `FilesystemLoader` path arguments are
  `AsRef<Path>`, plus `from_dir` and `rooted` (`docs/loaders.md`).
- `twig_rs::context!` macro; `Environment::render`/`TemplateRef::render` take `impl AsRef<Array>`
  (source compatible; clippy now suggests dropping the `&` on temporaries).
- Conformance runner env toggles `TWIG_CONFORMANCE_RELATIVE_NAMES` / `TWIG_CONFORMANCE_AUTO_RELOAD`.
- Templates next to the code: `loader::EmbeddedLoader` (static name-sorted `(name, code)` table, binary-search lookup, borrowed `Source` via `Source::from_static`) and the optional feature `embed` with `twig_rs::templates!("templates")` (disk in debug builds, embedded in release builds, same names), `embed_templates!` (always embedded) and `template!("file.twig")` (relative to the calling source file). New dependency-free proc-macro crate `twig-embed` (std only), integration tests in `crates/twig-embed-tests` (debug and `--release`), `docs/embedding.md` (verified facts, rebuild caveat, comparison, derive assessment).
- Parallel rendering study: `bench/parallel.sh`, `bench/micro.sh`, `bench/wasm-runtimes/` (Node, Bun, Chrome, manual page for other browsers), `docs/parallelism.md`, generated `docs/benchmark-matrix.md`. `Environment` and `Value` are checked to be `Send + Sync` (`tests/send_sync.rs`).
- Assignment expressions and destructuring: `{% do a = b = 1 %}`, `{% do [a, , c] = seq %}`,
  `{% do {name, email: mail} = obj %}`. Sequence destructuring pulls only as many items as there
  are targets from a lazy host iterator (`Object::iterate_lazy`).
- `matches` runs on `fancy-regex`: backreferences, lookaround, atomic groups and possessive
  quantifiers; PHP's default backtrack limit with the `Backtrack limit exhausted` error;
  `(*LIMIT_MATCH=n)`; `(*FAIL)`. Dialect limits are listed in `docs/parity.md`.
- `FilesystemLoader` (namespaces, Twig 3.31 name normalisation and traversal guard), `ChainLoader`,
  `Loader::cache_key`/`is_fresh`/`class_name`, `Loader` for `Arc<L>`.
- `Error::source()` and `Error::source_excerpt()` for debug pages; `util::DeprecationCollector`.
- `Environment::globals()`, `reset_globals()`, extension globals (`Extension::globals` returns
  `Value`s), `Environment::VERSION` and friends.
- Conformance: `--CONDITION--` evaluation, `conformance/php-only.toml`, parity figure in the runner
  output (483 of 488 fixtures pass; the other 5 are classified).
- Ports of `Loader/*`, `ErrorTest`, `EnvironmentTest`, `MarkupTest`, `Util/*` PHPUnit suites.
- Crate docs (`#![warn(missing_docs)]`, `cargo doc` clean), `docs/api.md`, runnable examples
  (`quickstart`, `extend`, `sandbox`, `charsets`), README rewrite, `THIRD_PARTY_NOTICES.md`.
- Licensed under MIT (`LICENSE-MIT`); see `docs/decisions.md`.

### Changed

- Default features are now `unstable-ast`, `date` and `tzdb-bundled`. `encoding` (`encoding_rs`) and `pcre-fancy` (`fancy-regex`) are opt-in. `pcre-fancy` is not additive: it swaps the `matches` engine for every user in the build. Without them `matches` runs on the in-house compact matcher, and `convert_encoding`, `BytesLoader`, `render_bytes` and non-UTF-8 charsets are absent. Using a filter or function whose feature is off now fails with `filter "date" requires the "date" Cargo feature of twig-rs`. `cargo test -p twig-rs --no-default-features` passes; the `charsets` example requires `encoding`; CI tests the three feature sets of `twig-rs` explicitly.
- `Error` no longer stores the template path separately; `template_path()` reads it from the source.
- `Extension::globals()` returns `Vec<(String, Value)>` (was an unused `Attr` placeholder).
- Dependency `regex` replaced by `fancy-regex` and `regex-syntax`.

### Earlier milestones (no release)

- M1-M5: lexer, parser, AST, interpreter, core extension (filters, functions, tests, tags), escaper
  and charsets, dates, sandbox, macros/embed/include/`use`/`guard`, extensions API; 479 fixtures
  passing at the end of M5. See `docs/plan.md` and `docs/parity.md`.
