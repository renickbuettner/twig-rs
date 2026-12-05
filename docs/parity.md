# Parity status (M1: front end)

Measured against Twig 3.31.1 (PHP 8.5 oracle). All numbers are reproduced by `cargo test --workspace`
(no PHP needed; the PHP results are checked-in golden files, see `tools/php-oracle/README.md`).

## Parser vs PHP

| Corpus | Templates | AST dump + deprecations identical | Error `Class: message` identical | Known mismatches |
| --- | --- | --- | --- | --- |
| Upstream fixtures (`conformance/golden/parse-fixtures.golden`, `crates/twig-conformance/tests/parse_fixtures.rs`) | 682 | 638 | 44 | 0 |
| Hand-written corpus, profile `default` (`crates/twig/tests/golden/parse.golden`) | 2189 | all but 3 | (included) | 3 |
| Hand-written corpus, profile `fixtures` (`parse_cases_fixtures.rs`) | 76 | all but 4 | (included) | 4 |

The 44 fixtures whose `--EXCEPTION--` is a compile-time `Twig\Error\SyntaxError` match byte-identically
including `in "index.twig" at line N.`.

## Known deviations (7, all in the hand-written corpus)

- `matches` with an invalid regex body (`'/[/'`): the default compact matcher reports PCRE-style compile errors (`missing terminating ] for character class at offset 1`); with `pcre-fancy` the text is `fancy-regex`'s (`Parsing error at position 1: ...`).
- `default(x=1, x=2)` and `default(x=1,)`: PHP throws a `LogicException` (not a Twig error); the Rust error model has no such kind.
- Undefined filter/function/test callbacks that throw (4 cases, `fixtures` profile): the Rust callback type returns `Option`, so it cannot throw the `SyntaxError` the IntegrationTest callbacks throw.
- Skipped unit tests (`#[ignore]`): OptimizerNodeVisitor print-to-text folding is not ported; generic documentation targets beyond block/macro are not modelled.

## Test counts

`cargo test --workspace`: 322 unit tests in `twig-rs` (2 ignored, see above), plus lexer/parser golden tests, the fixture tests, `objects` (7), `api` (8) and the render golden.

## Line coverage (`cargo llvm-cov -p twig-rs`)

| Module | Lines |
| --- | --- |
| ast | 98.4 % |
| parser | 98.4 % (only unreachable `if` fallback arm uncovered) |
| env | 99.7 % |
| ext | 99.8 % |
| lexer | 99.5 % |
| token | 99.7 % |
| error / source / deprecation | 100 % |
| **total** | **98.9 %** |

## Runtime and extensions (M5)

| Check | Result |
| --- | --- |
| Conformance runner (`cargo run -p twig-conformance --bin conformance`), 488 upstream integration fixtures | 483 pass, 0 fail, 5 skip after the parity-gaps scope (below); 479/0/9 at the end of M5 |
| Oracle render goldens (`conformance/golden/render-m5.golden`, PHP Twig 3.31.1) | 629 cases (escaper strategies, date/date_modify/date(), random with seeded MT, enum, convert_encoding, charset boundary, plus sweeps for sprintf/format, round modes, json_encode flags, number_format, title/capitalize multilingual, striptags, url_encode, slice/sort, cycle); all match byte for byte. 48 generated cases were dropped because PHP printed a diagnostic (Notice/Warning/Deprecated) into the output, which Twig does not model |
| DATA fallback (`conformance/golden/data/*.json`) | 24 fixtures whose DATA is PHP code are exported as typed JSON by `tools/php-oracle/data_export.php` and replayed through `phpdata::export` |
| Shims (`twig-conformance/src/shims/`) | Rust stand-ins for `TwigTestFoo`, `IteratorAggregateStub`, `MagicCallStub` (incl. `__call`), `ToStringStub`, `Countable`, `SimpleIterator`, `SimpleXMLElement`, plus the closure/`$`-variable/`__DIR__` DATA cases, so those fixtures run for real |
| Ports | `EscaperRuntimeTest` special-character tables and OWASP range checks (`tests/escaper_tables.rs`); `SafeAnalysisTest` (a PHP GC/WeakReference check) and `NodeVisitor\EscaperTest` (counts compiled PHP runtime classes) have no equivalent in an interpreter |
| Line coverage of the new M5 files | at least 90 % per file in the engine (`date/convert.rs` 90.8 %, `date/diff.rs` and `filters/striptags.rs` raised by their unit tests); shim files 75-100 % |

Implemented in M5: escaper strategies js/css/url/html_attr/html_attr_relaxed, custom escapers, file-extension strategy, safe classes; `date`, `date_modify`, `date()`, `DateTime` (incl. `diff`)/`DateInterval`/`DateTimeZone` values on `jiff` (feature `date`, default); `random`/`shuffle` with a PHP-exact MT19937 incl. the 64-bit range path (`Environment::seed_random`); `enum`/`enum_cases` through `Environment::register_enum`; `convert_encoding` with `iconv` semantics on `encoding_rs` (feature `encoding`, default; GB18030, GBK, Big5 and an ISO-2022-JP encoder); invalid-UTF-8 strings (`InvalidUtf8`) with PHP's "Malformed UTF-8" errors; `render_bytes` and loader charset decoding (`BytesLoader`, BOM sniffing, per-template charset, `Unmappable` policy `HtmlReference`/`QuestionMark`); js/css/html_attr escaping of non-UTF-8 charsets by decoding the bytes in that charset.

Remaining skips: see "Parity gaps" below; all five are classified in `conformance/php-only.toml`.

Deviations from PHP:
- Strings are UTF-8 internally; other charsets exist at the boundary only (`render_bytes`, `convert_encoding`, `InvalidUtf8`).
- `convert_encoding` follows `iconv`: unknown or unmappable input yields `false` (empty output); the Notice/Warning PHP prints is not reproduced. EUC-JP is limited to JIS X 0208 (JIS X 0212 such as the sharp s is not encodable).
- The date parser is a documented `strtotime()` subset (ISO/slash/textual dates, compact `YYYYMMDDTHHMM[SS]`, ISO weeks, times with zones, `@ts`, keywords, `+N unit`, `ago`, weekdays incl. `this/next/last week` behaviour, `first/last day of`, `first..fifth/last <weekday> of`); anything else raises `Failed to parse time string`. `modify` and `setTimezone` return copies.
- Exported DATA objects are structural snapshots (public properties, items, count, string value, zero-argument getters).
- Lazy iterators and generators are not modelled (`filter` over an iterator is eager); destructuring assignment is not-yet.
- PCRE compile-error text is reproduced by the default compact matcher only (`pcre-fancy` uses `fancy-regex`'s messages); backreferences, lookaround, atomic groups and the backtrack limit work in both engines.

## Runtime tags and sandbox (M4/M6: macros, embed, include, guard, sandbox)

| Check | Result |
| --- | --- |
| Conformance runner after this scope (shared with the M5 work) | 479 pass, 0 fail, 9 skip; the import/macro/embed/guard/sandbox/attribute-callable and `include(..., sandboxed)` skips are all removed |
| Oracle render golden `conformance/golden/render-ext.golden` (PHP Twig 3.31.1, `tools/php-oracle/gen_ext_golden.py`) | 332 cases (macros, embed, inheritance, sandbox policies/objects/`sandbox` tag/sandboxed include/strict-mode built-in tests, guard, deprecated, types); output, exception class, message and deprecation list match for all |
| Ports | `Sandbox/SandboxTest` and `Extension/SandboxBridgeExtensionTest` (`tests/sandbox.rs`, 22), `BlockChainTest` (`tests/block_chain.rs`, 17), the `TemplateTest` getAttribute matrix lax/strict/`is defined` (`tests/get_attribute.rs`, 5), `TwigMacroTest`/`CallMacroTest` semantics (`runtime/macros/tests.rs`, `tests/macros.rs`), `GuardTokenParserTest` (`tests/guard_tag.rs`); runtime behaviour of template values, `dump`, macro host API, `use` in sandboxes (`tests/tags_runtime.rs`) |
| Line coverage of the new files | at least 91 % per file (`sandbox/*` 92-100 %, `error/security.rs` 100 %, `ext/sandbox*.rs` 100 %, `runtime/block_chain.rs` 100 %, `runtime/render_sandboxed.rs` 100 %, `runtime/macros.rs` 98 %, `runtime/embed.rs` 99 %, `runtime/interp/macros.rs` 96 %, `runtime/interp/sandbox.rs` 100 %, `ext/debug.rs` 94 %) |

Implemented: `macro`/`import`/`from`/`_self` with the exact `MacroNamespace`/`callLegacy` binding, deprecations and `defined` semantics; `embed`; `include`/`source`/`template_from_string` incl. template values as names (`TemplateWrapper`), arrays of names and `ignore missing`; dynamic and array `extends`; `use` with aliases; `guard`, `deprecated`, `types`; the sandbox (`SecurityPolicy` allow-lists with strict mode and the 3.12/3.27/3.28 "always allowed" deprecations, `Tag/Filter/Function/Test/Method/Property` security errors with their PHP classes, `{% sandbox %}`, global sandbox, `needs_is_sandboxed`, checks at display, block owners, `getParent`, `use`, policy-bound property/method/`__toString` access through the single `Access` chokepoint, the `..` operator counting as `range`), the dedicated `Sandbox` type and `render_sandboxed()` (`SandboxBridgeExtension`, literal `output_strategy`, safe for that strategy), `BlockChain`, `dump()` (`var_dump` text, debug mode only), `BadMethodCallException` from host `__call`.

Deviations (all deliberate, none changes a fixture result):
- Macro namespaces are per render (`Interp.global_macros`) instead of per template instance; observable only by hosts that reuse one PHP template object across renders.
- `__toString` checks happen where an object is converted (the `Access` chokepoint) instead of at the PHP compile-time wrap sites; PHP additionally skips wrapping for parameters whose declared type cannot string-coerce. Host natives (`Params`) declare no PHP types, so every conversion is checked (never less strict than PHP). `Extension/SandboxTest.php` (3000 lines, per-callable-signature `__toString` wrapping matrix) is therefore covered by the oracle goldens above, not ported test by test.
- `SandboxStateChangeTest` and the `enableSandbox()`/`disableSandbox()`/`isSandboxedGlobally()` deprecations of `SandboxDeprecationsTest` are not applicable: environments are configured before use and every render starts with fresh sandbox state, so the pre-warmed-template bypass class cannot occur; the `sandboxed` argument deprecation of `include()` is tested through the oracle.
- `include(..., sandboxed)` distinguishes "argument passed" from "not passed" through a `null` default, so an explicit `null` counts as passed (PHP: also passed).
- `BlockChain` re-resolves the lineage on every call (no `fixed` cache) and orders blocks that come from `use` tags alphabetically; own blocks keep definition order. `display`/`stream` variants are not provided (no output streaming in the runtime).
- Undefined filter/function/test callbacks return `Option`; they cannot throw the `SyntaxError` PHP's `guard` swallows (`None` has the same effect).
- `Sandbox::new` takes the environment by value; a sandbox environment is configured through `Sandbox::environment_mut()`.
- `include ... only` with a non-array `variables` argument reports the `array_merge()` TypeError wrapped as PHP does, without the eval'd code path and line numbers PHP leaks.
- The PHP oracle compiles templates once per process; `tools/php-oracle/ext.php` salts the loader cache key per case so parse-time deprecations are reported for every case.

The two `dump` fixtures depend on xdebug being absent; they run now (see "Parity gaps").


## Parity gaps (destructuring, PCRE, loaders, PHPUnit ports)

Conformance after this scope: **483 pass, 0 fail, 5 skip**. `conformance/php-only.toml` classifies every skip with a reason and the runner prints
`parity = pass / (total - excluded)`: **483/483 = 100.0 %** (3 `php-only`, 2 `condition-false`; 0 open gaps). A skip that is not listed, or a listed entry that stops skipping, is reported (the latter fails the run).

| Skip | Kind | Why |
| --- | --- | --- |
| `expressions/array.test` | php-only | DATA is a `SplObjectStorage` keyed by object identity |
| `filters/filter.test` | php-only | lazy `CallbackFilterIterator` over a `SimpleXMLElement` keeps duplicate keys |
| `tests/in.test` | php-only | `SplFileInfo` and an `opendir()` resource |
| `functions/template_from_string_error_php80.test` | condition-false | `PHP_VERSION_ID < 80100` is false on 8.5.12 |
| `regression/simple_xml_element.test` | condition-false | `version_compare(phpversion(), '8.0', '<')` is false |

Closed in this scope:

- **`expressions/set.test`**: assignment expressions (`SetBinary`) and sequence/object destructuring. The lazy generator counter is modelled with `Object::iterate_lazy()` (a pull-based iterator): sequence destructuring draws only as many items as there are targets, so `pair_traversable.yielded` is 2 exactly as in PHP. The default `iterate_lazy()` drains `iterate()`, so existing host objects are unaffected. Deviation: destructuring a non-array, non-iterable value raises a `RuntimeError` carrying PHP's `array_pad()` `TypeError` text instead of a PHP `TypeError`.
- **`expressions/matches_error_execution.test`**: `matches` with Cargo feature `pcre-fancy` runs on `fancy-regex` (backreferences, lookaround, atomic groups and possessive quantifiers work; they were `NotImplemented`). The default backtrack budget is PHP's `pcre.backtrack_limit` (1,000,000) and exhaustion raises `Regexp "..." passed to "matches" failed: Backtrack limit exhausted.`. A leading `(*LIMIT_MATCH=n)` switches to a small budgeted backtracker (`runtime/pcre/budget.rs`, one step per node visit, built on `regex-syntax`'s HIR) or, for patterns with backreferences or lookaround, to `fancy-regex` with the same limit. **Dialect limits:** the step counts are not PCRE's `match()` counts (only the existence of a limit error is faithful for small limits, not the exact threshold); the budgeted matcher gives up at a recursion depth of 1000 and reports that as exhaustion; `(*LIMIT_DEPTH)`, `(*LIMIT_HEAP)`, newline/`\R` conventions, `(*SKIP)`, `(*COMMIT)`, `(*PRUNE)`, `(*THEN)`, `(*ACCEPT)`, recursion and conditionals stay `NotImplemented`; `(*FAIL)` is translated to `(?!)`; `\Z` becomes `\n?\z`.
- **`matches` default (compact engine)**: without Cargo feature `pcre-fancy` (the default, also in every `twig-wasm` artifact) `matches` runs on `runtime/pcre/compact`; all 483 fixtures pass on it natively (`cargo run -p twig-conformance --bin conformance`), with `--features pcre-fancy`, and through wasm. `pcre-fancy` is not additive: it swaps the engine for every user in the build. Differences: Unicode classes come from `core` (`\p{..}` limited to `L Lu Ll N Nd Han`, `\w` and `/i` folding approximate for a few exotic characters, others `NotImplemented`), `a{2,1}` and variable-length lookbehind are errors (as in PCRE; `fancy-regex` accepts them), matching is by backtracking (no linear-time guarantee, the 1 000 000 backtrack budget can trip where native succeeds). Details: `docs/wasm-size.md`.
- **`functions/dump.test`, `functions/dump_array.test`**: the runner now evaluates `--CONDITION--` (`PHP_VERSION_ID`, `[!]extension_loaded()`, `version_compare(phpversion(), ...)`, `||`). The pinned oracle (`php:8.5-cli`) has no xdebug, so the fixtures run and pass; they were mis-reported as `not-yet`.
- **Loaders**: `FilesystemLoader` (namespaces, `@__main__`, 3.31 name normalisation, traversal guard, `is_fresh`, `cache_key`, unchecked `add_path`/`prepend_path`, error and name caches), `ChainLoader`, `Loader::cache_key`/`is_fresh`/`class_name`. Ports: `Loader/ArrayTest`, `Loader/ChainTest`, `Loader/FilesystemTest` (unit tests in `loader/`). Not ported: `testLoadTemplateFromPhar` (PHP `phar://`).
- **`ErrorTest`** (`tests/error_test.rs`): errors keep their `Source` (`Error::source()`) and offer `Error::source_excerpt(n)` for debug pages. Not ported (PHP-only): wrapping of `\Exception`s ("An exception has been thrown during the rendering of a template"), `getFile()`/`getLine()` of compiled classes and custom compile nodes (`testErrorWithoutLineAndContext`).
- **`EnvironmentTest`** (`tests/environment_test.rs`): version constants (`Environment::VERSION` = `3.31.1`), `autoescape` callbacks, extension registration (tag, node visitor, filter, function, test, globals), duplicate extensions, undefined-callable callbacks, hot cache (`clear_cache`), `Environment::globals()`/`reset_globals()` with extension globals (`Extension::globals()` now returns `Value`s and is honoured; it was a placeholder before). Not applicable: PHP file cache, `auto_reload`, compiled template classes, runtime loaders, cloning. Deviation: PHP throws a `LogicException` when a global is added after a template was loaded; Rust borrows the environment while a `TemplateRef` lives, so globals can be changed between uses.
- **`MarkupTest`** (`value/markup.rs`), **`Util/DeprecationCollectorTest`** (`util::DeprecationCollector`, `collect` and `collect_dir`), **`Util/CallableArgumentsExtractorTest`** (argument-name normalisation table in `parser/callables.rs`, the rest was already covered by `parser/tests/support_test.rs`). Not applicable: `Util/CallableParametersTest` (PHP reflection of parameter types) and the variadic snake_case deprecation (Rust callables declare their parameter names explicitly).
