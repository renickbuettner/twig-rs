# Changelog

All notable changes are listed here. The project follows [Semantic Versioning](https://semver.org)
once it has a 1.0; until then minor versions may break the API. Parity target: Twig 3.31.1.
Nothing has been published to crates.io or npm (`publish = false`).

## Unreleased

### Added

- Optional byte-bounded template cache: `EnvironmentOptions::template_cache_limit: Option<CacheLimit>`
  (`CacheLimit::bytes`/`mib`), `Environment::cache_stats()` (entries, estimated bytes, hits, misses,
  evictions). Read-locked lookups with CLOCK eviction (no write per hit), single-flight compiles,
  oversize templates are not cached; the default (`None`) keeps the unbounded cache unchanged. The
  limit is approximate, see `docs/template-cache.md`.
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

- `Error` no longer stores the template path separately; `template_path()` reads it from the source.
- `Extension::globals()` returns `Vec<(String, Value)>` (was an unused `Attr` placeholder).
- Dependency `regex` replaced by `fancy-regex` and `regex-syntax`.

### Earlier milestones (no release)

- M1-M5: lexer, parser, AST, interpreter, core extension (filters, functions, tests, tags), escaper
  and charsets, dates, sandbox, macros/embed/include/`use`/`guard`, extensions API; 479 fixtures
  passing at the end of M5. See `docs/plan.md` and `docs/parity.md`.
