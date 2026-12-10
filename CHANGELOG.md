# Changelog

All notable changes are listed here. The project follows [Semantic Versioning](https://semver.org)
once it has a 1.0; until then minor versions may break the API. Parity target: Twig 3.31.1.

| Version | Date | Published |
|---|---|---|
| 0.2.0 | not released yet | planned on crates.io: `twig-rs`, `twig-embed`, `twig-encoding`, `twig-rs-markdown`, `twig-intl` |
| 0.1.0 | 2026-12-09 | crates.io: `twig-rs`, `twig-embed`, `twig-encoding` |

The npm package `twig-wasm` has not been published.

## 0.2.0 (not released yet)

### Breaking

- The charset codec belongs to the environment, not the process. `charset::set_codec` and
  `twig_encoding::install_codec` are gone; adding `EncodingExtension` to one environment no longer
  changes the others. Use `Environment::set_charset_codec` or the `Extension::charset_codec` hook;
  `BytesLoader::with_codec` reads non-UTF-8 sources and `twig_encoding::codec()` provides the handle.
  The free functions `charset::decode_source` and `charset::encode_output` take the codec as
  their first argument.
- A time-zone provider (`TzProvider`) must be `Send + Sync` outside single-threaded wasm.
- `Limits` has a new public field, `max_regex_backtracks`. A struct literal without
  `..Limits::default()` has to name it.
- Low-level runtime API: `runtime::Macros` is a struct (was an alias for a `HashMap`), and
  `apply_calendar` in `ext::core::date::relative` returns `Option<Local>` (`None` on overflow).

This list was derived by hand from the removed and changed `pub` items since 0.1.0; no API
diff tool was run.

### Added

Core (`twig-rs`):

- Streaming: `render_to_writer` on `Environment`, `TemplateRef` and `Sandbox` writes top-level
  output to any `std::io::Write`, honours `max_output_bytes`, and keeps the capture buffers of
  `set`, `apply` and macros.
- Feature `serde` (opt-in): `Value::from_serialize`, `Array::from_serialize` and `render_serialize`
  for any `Serialize` type. Nesting deeper than 128 is an error; integers outside `i64` become
  floats.
- Extensions in `twig_rs::ext`, all without third-party dependencies:
  - `HtmlExtension`: `html_classes()` and `data_uri` (RFC 4648 base64, `text/*` percent-encoded,
    media type guessed from the content: PNG, JPEG, GIF, WebP, PDF, SVG or plain text). `with_mime_guesser` puts a host guesser in front
    of the built-in one.
  - `TranslationExtension`: `Translator` trait, `MapTranslator` and the `trans` filter
    (`arguments`, `domain`, `locale`); placeholders are substituted in one pass with `strtr`
    semantics.
  - `StringExtension`: `slug` and the chainable `u` filter (`UnicodeString`, counting extended
    grapheme clusters from Unicode 17 tables). The built-in slugger follows Symfony's
    `AsciiSlugger` for Latin, Cyrillic, Greek, Georgian, Armenian, Hebrew and Arabic text: the
    same steps, ICU's transliteration rules for those scripts compiled in as data (no ICU
    library), and the locales that select them (`ru`, `uk`, `be`, `bg`, `sr`, `mk`, `kk`,
    `ky`, `mn`, `az`, `tk`, `uz`, `el`, `ka`, `hy`, `he`, `ar`, `fa`, `ps`, plus `de` and
    `en`). Checked against PHP 8.4 with ICU 76.1 and glibc iconv
    (`crates/twig/tests/data/slug`, `crates/twig/gen/slug`). Other scripts (Han, Hangul,
    kana, Thai, Indic scripts and more) are not transliterated and separate words. `with_slugger`
    replaces the slugger; `default_slug` is the built-in one.
  - `ObfuscateExtension`: `obfuscate`, `obfuscate_email` and `obfuscate_link` as mixed character
    references, or (mode `Script`) with the destination in a data attribute until
    `obfuscate_script()` restores it. The script is checked in Chromium, Firefox, WebKit and
    Ladybird (`bench/wasm-runtimes/obfuscate.mjs`).
  - `UrlSchemes`: the link-destination policy shared by `ObfuscateExtension` and
    `twig-rs-markdown` (relative URLs plus `http`, `https`, `mailto`, `tel` by default).
- `Limits::max_regex_backtracks` bounds the `matches` operator (default 1 000 000, as before). An
  inline `(*LIMIT_MATCH=n)` can lower the budget but not raise it above the host value.
- `Environment::set_tz_provider` and `remove_tz_provider`: time-zone data per environment, with
  its own zone cache. Environments without a provider keep the thread default and the system
  zoneinfo.
- Loader lookup caches can be controlled: `Loader::clear_cache` (default: nothing),
  `clear_cache`, `set_lookup_cache` and `lookup_cache` on `FilesystemLoader` and `ChainLoader`
  (`docs/loaders.md`).

New crates:

- `twig-rs-markdown`: `markdown_to_html` on `pulldown-cmark`. Raw HTML is escaped unless
  `allow_raw_html(true)`; link and image destinations follow a `UrlSchemes` policy
  (`MarkdownExtension::url_schemes`), independent of the raw-HTML setting.
- `twig-intl`: a subset of `twig/intl-extra` without third-party dependencies: `format_number`,
  `format_currency`, `format_datetime`, `format_date`, `format_time`, `country_name`,
  `language_name`, `currency_name`, `currency_symbol`, `locale_name`, `timezone_name` and
  `country_timezones`. CLDR 48 data for 33 languages: English is always compiled in, the other 32 have one `lang-*`
  feature each (all on by default). The date filters sit behind the default feature `datetime`; without it the crate
  does not need the `date` feature of `twig-rs`. The generator (`gen/locales.mjs`) and the oracle
  tests ship with the crate.

wasm (`twig-wasm`):

- Options `templateCacheBytes`, `autoReload`, `relativeTemplateNames` and
  `limits.maxRegexBacktracks`; `loader.isFresh` lets a host report stale sources.
- Each engine registers its time-zone data on its own environment, so two engines no longer
  replace each other's zones. `addTemplates` is atomic.

Tooling:

- `fuzz/`: cargo-fuzz targets for the lexer, the parser, sandboxed rendering and the regex matcher.
- `bench/rust-bench compare`: head-to-head benchmark against `minijinja` and `tera` with
  byte-identical output checks. `examples/rust-axum`.

### Changed

- `auto_reload` also covers template lookups. The loader's lookup caches are cleared when a
  render starts and in `load`, `load_template` and `template_exists`, so a template that
  appears, vanishes or moves is seen on the next render. Without `auto_reload` nothing changes.
- `FilesystemLoader::is_fresh`: a template is fresh only while its name still resolves to the
  file it was read from.

### Fixed

- Security: checked arithmetic in relative dates, intervals and the lookbehind length of the
  regex matcher; `json_encode` enforces its depth while it walks the value; `column`,
  `striptags`, `empty` and `default` no longer swallow a `SecurityError`.
- Wildcard names in the callable registry are matched in polynomial time (was exponential).
- `FilesystemLoader` and `ChainLoader` lookup caches are bounded at 4 096 names and start over
  when full; before they grew without bound.
- A template that was missing once stayed missing for the lifetime of the loader, and a deleted
  one kept "existing"; see `clear_cache`, `set_lookup_cache` and `auto_reload` above.
- `in` compares a `Markup` needle as a string for iterables, as it already did for strings.
- The per-thread regex cache no longer retains large patterns and programs.
- Dates: timestamps before the first transition of a zone use local time type 0 (RFC 8536);
  system zone files must resolve inside the zoneinfo root; the per-thread zone cache is bounded.
- `twig-embed`: parenthesized `Fn(...)` predicates in where-clauses; symlink cycles in template
  directories.
- JS packages: `DataView` and typed-array slices in `tzdata.js`; `TwigTemplate` respects the
  enclosing `<TwigProvider>` in `twig-react`.

### Performance

- Call sites with named arguments bind through a plan built at lowering (39 to 9 allocations per
  call); floats print into the output buffer (12 to 4 allocations).
- `date` on a date string: 43 to 23 allocations per call.
- Block and macro lookup by name is O(1); imported macro namespaces and a template's block table
  are shared instead of cloned; constant attribute keys carry their hash.
- A `for` loop builds only the `loop` properties its body reads.
- `in` / `not in` without cloning; `replace` buckets its keys by first byte; single-probe map
  upserts; pre-sized lists.

## 0.1.0 (2026-12-09)

First release on crates.io: `twig-rs`, `twig-embed` and `twig-encoding`.

### Added

- `#[derive(Template)]` with `#[template(path = "page.twig")]` (resolved next to the `.rs` file via `Span::local_file`, then `<crate>/templates/`) or `source = "..."`, `name = "..."`: `render(&env)` / `render_to`; debug builds read the file at run time (compiled-in fallback), release builds embed it; the cache is keyed by struct, not by code hash; `derive::TemplateSet` loader for `include`/`extends` of derived templates; `Environment::load_derived`. `testing::check_templates(&env, dir)` (all parse errors with file names) and `testing::check_derived::<T>`. `docs/derive.md`; `examples/rust-cli` uses the derives.
- `#[derive(ToValue)]` (new feature `derive`, implied by `embed`; hand-parsed in `twig-embed`, still no dependencies): structs with named fields, generics, lifetimes and const parameters become an eager `Array` (`to_array()`); options `#[twig(rename = "x")]`, `skip`, `flatten`, `crate = "path"`; errors carry the span of the offending token. Tests incl. compile-error cases in `crates/twig-embed-tests`.
- `ToValue`: by-reference conversion to `Value` (all integer and float types, `char`, strings, `Option`, `Vec`, slices, arrays, `HashMap`/`BTreeMap` with string keys, `&T`/`&mut T`/`Box`/`Rc`/`Arc`, `Array`, `Markup`, `Value`); `context!` converts through it (values are borrowed, not moved), accepts the shorthand `context! { title, items }` and `..parent`. **Behaviour change:** a type that only implements `Into<Value>` is no longer accepted by `context!`; the existing `From` impls are unchanged.
- In-house insertion-ordered map `value::ordmap` (safe Rust, entries `Vec` plus an open-addressing `u32` index table, hashes stored per entry) replacing the `indexmap` dependency (and `hashbrown`, `equivalent`) behind `Array`; same observable behaviour. Randomised oracle test, `rust-bench map` micro-benchmark, `docs/ordmap.md`.
- The core crate no longer has any third-party runtime dependency (`foldhash` and `xxhash-rust` removed). New `hash` module: `FoldState`, a zero-sized folded-multiply hasher for `Array` (safe Rust, wide and 32-bit multiply flavours, `Array` shrinks from 72 to 64 bytes; found and fixed an even-multiplier clustering weakness with a probe-length test over seven key families), and a scalar `xxh3_64`/`xxh3_128` port that is bit-exact with the reference (37 literal vectors, the upstream `createTemplate` fixture; template names and `EmbeddedLoader` cache keys are unchanged). The native lookup tables use std's default hasher. `THIRD_PARTY_NOTICES.md` now carries the foldhash (Zlib), xxHash (BSD-2-Clause) and xxhash-rust (BSL-1.0) attributions that were missing. Performance gate and driver: `docs/hashing.md`, `bench/hash-gate.py`.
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
- `matches` runs on an in-house backtracking matcher (`runtime::pcre::compact`, no regex
  dependency): backreferences, lookahead, fixed-length lookbehind, atomic groups and possessive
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

### Changed during development

- Features of `twig-rs` at release: `unstable-ast` and `date` are on by default; `derive` and
  `embed` are opt-in. There is no bundled time-zone database: IANA zones are read from the
  system zoneinfo or a provider through an in-house TZif parser. Charset conversion
  (`convert_encoding`, non-UTF-8 charsets through `encoding_rs`) lives in the separate crate
  `twig-encoding`. Using a filter or function whose feature is off fails with
  `filter "date" requires the "date" Cargo feature of twig-rs`; `convert_encoding` without the
  extension names the `twig-encoding` crate.
- The earlier features `tzdb-bundled`, `encoding` and `pcre-fancy` of `twig-rs` and its
  dependencies `jiff`, `fancy-regex`, `regex-syntax` and `regex` were removed before the release.
  `matches` has one engine, the in-house matcher.
- `Error` no longer stores the template path separately; `template_path()` reads it from the source.
- `Extension::globals()` returns `Vec<(String, Value)>` (was an unused `Attr` placeholder).

### Milestones before the release

- M1-M5: lexer, parser, AST, interpreter, core extension (filters, functions, tests, tags), escaper
  and charsets, dates, sandbox, macros/embed/include/`use`/`guard`, extensions API; 479 fixtures
  passing at the end of M5. See `docs/plan.md` and `docs/parity.md`.
