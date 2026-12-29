# Changelog

Notable changes per release. Until 1.0, minor versions may break the API. Parity target: Twig 3.32.1.
Details are in the commit history and in `docs/`.

| Version | Date | crates.io | npm |
|---|---|---|---|
| 0.2.1 | 2026-12-29 | `twig-rs`, `twig-embed`, `twig-encoding`, `twig-rs-markdown`, `twig-intl` | `twig-wasm`, `twig-react` |
| 0.2.0 | 2026-12-10 | `twig-rs`, `twig-embed`, `twig-encoding`, `twig-rs-markdown`, `twig-intl` | `twig-wasm`, `twig-react` |
| 0.1.0 | 2026-12-09 | `twig-rs`, `twig-embed`, `twig-encoding` | |

## 0.2.1 (2026-12-29)

Security fixes and behaviour of Twig 3.32.1, and dependency updates.

### Security

- Macros, blocks defined in macros and blocks of `embed` tags now keep the strategy of an
  enclosing `autoescape` tag. Before, they followed the environment's default strategy, so their
  output could be unescaped.

### Added

- `BlockChain::block_source` returns the source and line that define a block.
- Tests `true` and `false`: `x is true` matches only the boolean `true`.

### Changed

- `x is true` returned `x` before; it now is a strict comparison, as in Twig 3.32.
- `??` calls a getter method only once. `is defined` and `??` now probe properties through
  `Object::has_property`; override it if reading a property has side effects, so that `??` reads it
  only once. It must agree with `property(name).is_some()`.
- In a child template, blank text nested in tags outside of blocks is no longer rendered.
- Macros imported in a template body are no longer available after that render.
- `slice`, `first` and `empty` no longer read lazy iterators further than needed.
- `merge` and `reverse` keep all items of traversables that yield repeated integer keys; keys that
  are neither integers nor strings are deprecated.
- Float timestamps are converted as timestamps, not parsed as date strings.
- Unstable AST (`unstable-ast`): new `NodeKind` variants `CoalescedValueExpression`,
  `SameAsTrueTest` and `SameAsFalseTest`.
- `twig-wasm` is built with `wasm-bindgen` 0.2.131.
- Lock files, examples and benchmarks are on current dependencies (Vite 8 in `examples/react-app`,
  `minijinja` 3 and `tera` 2 in the engine comparison, whose published numbers are re-measured).
- The `slug` oracle runs on symfony/string 8.2.2; its answers are unchanged.
- CI and release workflows use `actions/checkout` v7, `actions/setup-node` v7 and Release Drafter v8;
  CI runs the wasm tests on Node 24 and Node 20.

## 0.2.0 (2026-12-10)

### Breaking

- The charset codec belongs to the environment: `charset::set_codec` and
  `twig_encoding::install_codec` are gone. Use `Environment::set_charset_codec` or
  `Extension::charset_codec`; `charset::decode_source` and `encode_output` take the codec first.
- `TzProvider` must be `Send + Sync` outside single-threaded wasm.
- `Limits` has the new public field `max_regex_backtracks`.
- `runtime::Macros` is a struct (was a `HashMap` alias); `apply_calendar` returns `Option<Local>`.

### Added

- Streaming: `render_to_writer` on `Environment`, `TemplateRef` and `Sandbox`.
- Feature `serde`: `Value::from_serialize`, `Array::from_serialize`, `render_serialize`.
- Extensions in `twig_rs::ext`, without third-party dependencies: `HtmlExtension`
  (`html_classes`, `data_uri`), `TranslationExtension` (`trans`), `StringExtension` (`slug`, `u`),
  `ObfuscateExtension`, and the link policy `UrlSchemes`.
- `slug` follows Symfony's `AsciiSlugger` for Latin, Cyrillic, Greek, Georgian, Armenian, Hebrew
  and Arabic text, checked against PHP with ICU. Other scripts are not transliterated
  (`docs/parity.md`).
- New crate `twig-rs-markdown`: `markdown_to_html`, safe by default.
- New crate `twig-intl`: number, currency, date and display-name filters from CLDR 48 in
  33 languages, one cargo feature per language.
- `Environment::set_tz_provider`: time-zone data per environment.
- `Limits::max_regex_backtracks` bounds the `matches` operator.
- Loader lookup caches can be cleared and switched off (`docs/loaders.md`).
- `twig-wasm`: options `templateCacheBytes`, `autoReload`, `relativeTemplateNames`,
  `limits.maxRegexBacktracks`, `loader.isFresh`; time zones per engine.
- Documentation site in six languages, rendered by twig-rs: <https://renickbuettner.github.io/twig-rs/>.
- Fuzz targets (`fuzz/`), a benchmark against `minijinja` and `tera`, `examples/rust-axum`.

### Changed

- `auto_reload` also covers template lookups: a template that appears, vanishes or moves is
  seen on the next render.

### Fixed

- Security: checked arithmetic in dates and in the regex matcher; `json_encode` enforces its
  depth; `column`, `striptags`, `empty` and `default` no longer swallow a `SecurityError`.
- Wildcard names in the callable registry match in polynomial time (was exponential).
- Loader lookup caches are bounded; a template that was missing once no longer stays missing.
- Smaller fixes in `in`, dates before a zone's first transition, `twig-embed` and the JS packages.

### Performance

- Fewer allocations for calls with named arguments, float output and `date`.
- Block and macro lookup by name is O(1); a `for` loop builds only the `loop` properties it uses.

## 0.1.0 (2026-12-09)

First release: `twig-rs`, `twig-embed` and `twig-encoding`.

- Lexer, parser and interpreter for Twig 3.31.1 with the core tags, filters, functions and
  tests, the escaper, the sandbox and the extension API; 483 of 488 upstream fixtures pass.
- No third-party runtime dependency in the core crate: in-house ordered map, hasher, regex
  matcher for `matches`, and TZif reader.
- Loaders: `FilesystemLoader`, `ChainLoader`, `ArrayLoader`, `EmbeddedLoader`.
- Derives `Template` and `ToValue`, `context!`, `templates!` (features `derive`, `embed`).
- Options: byte-bounded template cache, `auto_reload`, includer-relative template names.
- Assignment expressions and destructuring.
- Charset conversion in the separate crate `twig-encoding`.
- MIT licence.
