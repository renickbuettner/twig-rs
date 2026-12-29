# Parity status

Measured against Twig 3.32.1 (PHP 8.5 reference): 502/502 non-excluded upstream fixtures pass (5 skips, all classified). All numbers are reproduced by `cargo test --workspace` and the conformance runner; no PHP is needed because PHP results are checked-in golden files.

## How parity is measured

```mermaid
flowchart LR
    T["Twig 3.32.1<br/>vendor/twig"] --> O["PHP 8.5 oracle<br/>podman"]
    O --> G["Golden files<br/>conformance/golden"]
    T --> F["507 .test fixtures"]
    F --> R["conformance runner"]
    G --> U["cargo test"]
    R --> S["status.toml ratchet<br/>+ php-only.toml"]
```

| Source | What it checks | Where |
| --- | --- | --- |
| Upstream fixtures | 507 `.test` files, per-fixture result | `conformance/status.toml`, `conformance/php-only.toml` |
| Oracle goldens | PHP output for generated cases, recorded with Twig 3.32.1; `tools/php-oracle/parse.php` re-records the parser goldens, the other generators are in the history before commit `1bcc130` | `conformance/golden/*.golden` |
| PHPUnit ports | unit tests ported to Rust | `crates/twig/tests/`, unit tests next to the code |

## Status at a glance

| Scope | Result |
| --- | --- |
| Conformance runner, `cargo run -p twig-conformance --bin conformance` | 502 pass, 0 fail, 5 skip; `parity = pass / (total - excluded)` = **502/502 = 100.0 %** (3 `php-only`, 2 `condition-false`, 0 open gaps) |
| `matches` on the compact engine (the only one) | all 502 pass natively and through wasm |
| Parser vs PHP | 709 upstream templates: 665 identical AST + deprecations, 44 identical error `Class: message`, 0 known mismatches |
| `twig-rs` unit tests | 322 (2 ignored), plus lexer/parser golden tests, fixture tests, `objects` (7), `api` (8), render golden |
| Line coverage, `cargo llvm-cov -p twig-rs` (parser-era figure, not re-measured) | 98.9 % total |

A skip that is not listed in `php-only.toml`, or a listed entry that stops skipping, is reported; the latter fails the run.

## Remaining skips (5)

| Skip | Kind | Why |
| --- | --- | --- |
| `expressions/array.test` | php-only | DATA is a `SplObjectStorage` keyed by object identity |
| `filters/filter.test` | php-only | lazy `CallbackFilterIterator` over a `SimpleXMLElement` keeps duplicate keys |
| `tests/in.test` | php-only | `SplFileInfo` and an `opendir()` resource |
| `functions/template_from_string_error_php80.test` | condition-false | `PHP_VERSION_ID < 80100` is false on 8.5.12 |
| `regression/simple_xml_element.test` | condition-false | `version_compare(phpversion(), '8.0', '<')` is false |

## Parser (M1)

| Corpus | Templates | AST + deprecations identical | Error `Class: message` identical | Known mismatches |
| --- | --- | --- | --- | --- |
| Upstream fixtures (`conformance/golden/parse-fixtures.golden`, `crates/twig-conformance/tests/parse_fixtures.rs`) | 709 | 665 | 44 | 0 |
| Hand-written, profile `default` (`crates/twig/tests/golden/parse.golden`) | 2189 | all but 3 | (included) | 3 |
| Hand-written, profile `fixtures` (`parse_cases_fixtures.rs`) | 76 | all but 4 | (included) | 4 |

The 44 fixtures whose `--EXCEPTION--` is a compile-time `Twig\Error\SyntaxError` match byte for byte, including `in "index.twig" at line N.`.

### Known parser deviations (7, all in the hand-written corpus)

| Case | Deviation | Why |
| --- | --- | --- |
| `matches` with an invalid regex (`'/[/'`) | the compact matcher reports PCRE-style text (`missing terminating ] for character class at offset 1`), not PCRE2's exact wording | in-house matcher |
| `default(x=1, x=2)`, `default(x=1,)` | PHP throws `LogicException`; Rust has no such error kind | error model |
| Undefined filter/function/test callbacks that throw (4 cases, `fixtures` profile) | the Rust callback returns `Option`, it cannot throw the `SyntaxError` the IntegrationTest callbacks throw | callback type |
| Skipped unit tests (`#[ignore]`, 2) | OptimizerNodeVisitor print-to-text folding not ported; generic documentation targets beyond block/macro not modelled | not ported |

### Line coverage by module

| Module | Lines |
| --- | --- |
| ast | 98.4 % |
| parser | 98.4 % (only an unreachable `if` fallback arm uncovered) |
| env | 99.7 % |
| ext | 99.8 % |
| lexer | 99.5 % |
| token | 99.7 % |
| error / source / deprecation | 100 % |
| **total** | **98.9 %** |

## Runtime and extensions (M5)

Conformance at the end of M5: 479 pass, 0 fail, 9 skip (483/0/5 after the parity-gaps scope below).

| Check | Result |
| --- | --- |
| Oracle render goldens `conformance/golden/render-m5.golden` (PHP Twig 3.32.1) | 629 cases (escaper strategies, `date`/`date_modify`/`date()`, `random` with seeded MT, `enum`, `convert_encoding`, charset boundary, sweeps for sprintf/format, round modes, json_encode flags, number_format, title/capitalize multilingual, striptags, url_encode, slice/sort, cycle); all match byte for byte. 48 generated cases were dropped because PHP printed a Notice/Warning/Deprecated into the output, which Twig does not model |
| DATA fallback `conformance/golden/data/*.json` | 24 fixtures whose DATA is PHP code, exported as typed JSON and replayed through `phpdata::export` |
| Shims `twig-conformance/src/shims/` | Rust stand-ins for `TwigTestFoo`, `IteratorAggregateStub`, `MagicCallStub` (incl. `__call`), `ToStringStub`, `Countable`, `SimpleIterator`, `SimpleXMLElement`, plus the closure/`$`-variable/`__DIR__` DATA cases |
| Ports | `EscaperRuntimeTest` tables and OWASP range checks (`tests/escaper_tables.rs`). Not portable: `SafeAnalysisTest` (PHP GC/WeakReference) and `NodeVisitor\EscaperTest` (counts compiled PHP runtime classes) |
| Line coverage of new M5 files | at least 90 % per engine file (`date/convert.rs` 90.8 %); shim files 75-100 % |

| Implemented in M5 | Detail |
| --- | --- |
| Escaper | strategies js/css/url/html_attr/html_attr_relaxed, custom escapers, file-extension strategy, safe classes |
| Dates | `date`, `date_modify`, `date()`, `DateTime` (incl. `diff`), `DateInterval`, `DateTimeZone` on `jiff` (feature `date`, default) |
| Random | `random`/`shuffle` with a PHP-exact MT19937 incl. the 64-bit range path (`Environment::seed_random`) |
| Enums | `enum`/`enum_cases` via `Environment::register_enum` |
| Charsets | `convert_encoding` with `iconv` semantics on `encoding_rs` (crate `twig-encoding`, added with `EncodingExtension`; GB18030, GBK, Big5, ISO-2022-JP encoder); `InvalidUtf8` with PHP's "Malformed UTF-8" errors; `render_bytes`; loader charset decoding (`BytesLoader`, BOM sniffing, per-template charset, `Unmappable` policy `HtmlReference`/`QuestionMark`); js/css/html_attr escaping of non-UTF-8 charsets |

### Deviations from PHP (M5)

| Area | Deviation |
| --- | --- |
| Strings | UTF-8 internally; other charsets only at the boundary (`render_bytes`, `convert_encoding`, `InvalidUtf8`) |
| `convert_encoding` | follows `iconv`: unknown or unmappable input yields `false` (empty output); PHP's Notice/Warning is not reproduced. EUC-JP is limited to JIS X 0208 (no sharp s) |
| Date parser | documented `strtotime()` subset: ISO/slash/textual dates, compact `YYYYMMDDTHHMM[SS]`, ISO weeks, times with zones, `@ts`, keywords, `+N unit`, `ago`, weekdays incl. `this/next/last week`, `first/last day of`, `first..fifth/last <weekday> of`; anything else raises `Failed to parse time string`. `modify` and `setTimezone` return copies |
| Exported DATA objects | structural snapshots (public properties, items, count, string value, zero-argument getters) |
| Iterators | lazy iterators and generators not modelled (`filter` over an iterator is eager) |
| PCRE errors | compile-error text follows PCRE's style (`... at offset N`), not PCRE2's exact wording; backreferences, lookaround, atomic groups and the backtrack limit work |
| `slug` (optional `StringExtension`) | follows Symfony's `AsciiSlugger` for Latin, Cyrillic, Greek, Georgian, Armenian, Hebrew and Arabic text, without an ICU library: the steps of `UnicodeString::ascii()` in their order, ICU's rule files for `Any-Latin` over those scripts and for the `/BGN` transliterators of `ru`, `uk`, `be`, `bg`, `sr`, `mk`, `kk`, `ky`, `mn`, `az`, `tk`, `uz`, `el`, `ka`, `hy`, `he`, `ar`, `fa`, `ps`, Symfony's Latin table, `de` and `en` handling, and glibc's `iconv` answers for what is left. Measured on 2026-12-10 against PHP 8.4.27 (PCRE2 10.44), ICU 76.1 (Unicode 16), glibc 2.41 iconv, symfony/string 8.2.1: all 46 226 checked-in rows agree (`crates/twig/tests/data/slug`), as do 172 092 rows of letter triples in the 19 locales, 11 518 rows of letter pairs, 865 129 rows of random text over the seven scripts and, checked once, 204 texts of up to 183 000 characters. Not covered: scripts without rules here. Of 84 459 assigned code points up to U+1FFFF, 40 422 come out differently, none of them in the seven scripts or in Common or Inherited: Han 27 486, Hangul 11 393, Ethiopic 331, kana 233, Indic and other scripts the rest. They separate words where upstream transliterates. Other deviations: the target is glibc `iconv` (upstream's last step depends on the platform's `iconv`); marks are removed as PCRE2 10.44 knows them (Unicode 15.0), which is what upstream does on PHP 8.4; a call spends at most 256 set tests per character, which only text built to exhaust it reaches (for example thousands of Greek vowels that each carry a rough breathing), and then the rest stays untransliterated; Hangul is not normalized; a separator that holds non-ASCII grapheme clusters is trimmed by code point. `StringExtension::with_slugger` replaces the slugger |

## Not applicable from Twig 3.32

| Upstream change | Why twig-rs has nothing to do |
| --- | --- |
| Deprecation of a callable resolved with a different number of dynamic arguments | host callables are resolved by name against the environment; the mismatch cannot arise |
| Deprecation of integer global names (`array_merge()` renumbers them) | global names are strings and are never renumbered |
| Sandbox checks no longer interleaved with output in PHP's compiled templates | twig-rs checks per render, not in compiled code |

One 3.32 change is only partly matched: PHP counts a `Countable` sequence before the first iteration only if the loop can
read `loop`. twig-rs skips `Object::count()` only for loops whose context is not observable and that don't use `loop`. Other
loops call it even where PHP would not, for example with `_context is defined`. `tags/for/loop_without_context_read.test`
is therefore checked for its output only.

## Runtime tags and sandbox (M4/M6)

| Check | Result |
| --- | --- |
| Conformance after this scope (shared with M5) | 479 pass, 0 fail, 9 skip; the import/macro/embed/guard/sandbox/attribute-callable and `include(..., sandboxed)` skips are removed |
| Oracle golden `conformance/golden/render-ext.golden` | 332 cases (macros, embed, inheritance, sandbox policies/objects/`sandbox` tag/sandboxed include/strict-mode tests, guard, deprecated, types); output, exception class, message and deprecation list match for all |
| Ports | `Sandbox/SandboxTest` and `Extension/SandboxBridgeExtensionTest` (`tests/sandbox.rs`, 22), `BlockChainTest` (`tests/block_chain.rs`, 17), `TemplateTest` getAttribute matrix lax/strict/`is defined` (`tests/get_attribute.rs`, 5), `TwigMacroTest`/`CallMacroTest` (`runtime/macros/tests.rs`, `tests/macros.rs`), `GuardTokenParserTest` (`tests/guard_tag.rs`); template values, `dump`, macro host API, `use` in sandboxes (`tests/tags_runtime.rs`) |
| Line coverage of new files | at least 91 % per file (`sandbox/*` 92-100 %, `error/security.rs` 100 %, `ext/sandbox*.rs` 100 %, `runtime/block_chain.rs` 100 %, `runtime/render_sandboxed.rs` 100 %, `runtime/macros.rs` 98 %, `runtime/embed.rs` 99 %, `runtime/interp/macros.rs` 96 %, `runtime/interp/sandbox.rs` 100 %, `ext/debug.rs` 94 %) |

| Implemented | Detail |
| --- | --- |
| Macros | `macro`/`import`/`from`/`_self` with the exact `MacroNamespace`/`callLegacy` binding, deprecations and `defined` semantics |
| Composition | `embed`; `include`/`source`/`template_from_string` incl. template values as names (`TemplateWrapper`), arrays of names, `ignore missing`; dynamic and array `extends`; `use` with aliases; `guard`, `deprecated`, `types` |
| Sandbox | `SecurityPolicy` allow-lists with strict mode and the 3.12/3.27/3.28 "always allowed" deprecations; `Tag/Filter/Function/Test/Method/Property` security errors with PHP classes; `{% sandbox %}`; global sandbox; `needs_is_sandboxed`; checks at display, block owners, `getParent`, `use`; policy-bound property/method/`__toString` access through the single `Access` chokepoint; `..` counts as `range` |
| Host API | `Sandbox` type and `render_sandboxed()` (`SandboxBridgeExtension`, literal `output_strategy`), `BlockChain`, `dump()` (`var_dump` text, debug mode only), `BadMethodCallException` from host `__call` |

### Deviations (deliberate, none changes a fixture result)

| Area | Deviation |
| --- | --- |
| Macro namespaces | per render (`Interp.global_macros`), not per template instance; visible only to hosts reusing one PHP template object |
| `__toString` checks | at the `Access` chokepoint, not at PHP's compile-time wrap sites; host natives declare no PHP types so every conversion is checked (never less strict). `Extension/SandboxTest.php` (3000 lines) is covered by the oracle goldens, not ported test by test |
| `SandboxStateChangeTest`, `enableSandbox()`/`disableSandbox()`/`isSandboxedGlobally()` deprecations | not applicable: environments are configured before use and every render starts with fresh sandbox state; the `include()` `sandboxed` deprecation is tested via the oracle |
| `include(..., sandboxed)` | "passed" vs "not passed" through a `null` default, so an explicit `null` counts as passed (as PHP) |
| `BlockChain` | re-resolves the lineage on every call (no `fixed` cache); blocks from `use` are ordered alphabetically, own blocks keep definition order; no `display`/`stream` variants (no output streaming) |
| Undefined callable callbacks | return `Option`; cannot throw the `SyntaxError` PHP's `guard` swallows (`None` has the same effect) |
| `Sandbox::new` | takes the environment by value; configure through `Sandbox::environment_mut()` |
| `include ... only` with a non-array `variables` | reports the `array_merge()` TypeError wrapped as PHP does, without the eval'd code path and line numbers PHP leaks |
| Oracle | Compiles templates once per process; loader cache keys are salted per case so parse-time deprecations show for every case |

The two `dump` fixtures depend on xdebug being absent; they run now (see below).

## Parity gaps closed (destructuring, PCRE, loaders, PHPUnit ports)

| Item | Result | Limits and deviations |
| --- | --- | --- |
| `expressions/set.test` | assignment expressions (`SetBinary`), sequence/object destructuring; lazy generator counter via `Object::iterate_lazy()` (pull-based), so `pair_traversable.yielded` is 2 as in PHP; default `iterate_lazy()` drains `iterate()`, existing host objects unaffected | destructuring a non-array, non-iterable raises a `RuntimeError` with PHP's `array_pad()` `TypeError` text, not a PHP `TypeError` |
| `expressions/matches_error_execution.test` | `matches` runs on the in-house compact matcher (`runtime/pcre/compact`): backreferences, lookahead, fixed-length lookbehind, atomic groups, possessive quantifiers. Default backtrack budget = PHP's `pcre.backtrack_limit` (1,000,000, `Limits::max_regex_backtracks`), exhaustion raises `Regexp "..." passed to "matches" failed: Backtrack limit exhausted.`. A leading `(*LIMIT_MATCH=n)` lowers the budget, never above the host's value; `(*FAIL)` is supported | step counts are not PCRE's `match()` counts (only the existence of a limit error is faithful for small limits); `(*LIMIT_DEPTH)`, `(*LIMIT_HEAP)`, newline/`\R` conventions, `(*SKIP)`, `(*COMMIT)`, `(*PRUNE)`, `(*THEN)`, `(*ACCEPT)`, recursion and conditionals stay `NotImplemented` |
| `matches` engine | one engine, natively and in every `twig-wasm` artifact; all 502 fixtures pass both ways. The earlier `pcre-fancy` feature (`fancy-regex`) was removed before 0.1.0 | Unicode classes from `core`: `\p{..}` limited to `L Lu Ll N Nd Han`, `\w` and `/i` folding approximate for a few exotic characters, others `NotImplemented`; `a{2,1}` and variable-length lookbehind are errors (as PCRE); backtracking, no linear-time guarantee, the 1,000,000 budget can trip on long subjects. Details: [wasm-size.md](wasm-size.md) |
| `functions/dump.test`, `dump_array.test` | runner evaluates `--CONDITION--` (`PHP_VERSION_ID`, `[!]extension_loaded()`, `version_compare(phpversion(), ...)`, `||`); the pinned oracle (`php:8.5-cli`) has no xdebug, so both pass (were mis-reported `not-yet`) | none |
| Loaders | `FilesystemLoader` (namespaces, `@__main__`, 3.31 name normalisation, traversal guard, `is_fresh`, `cache_key`, unchecked `add_path`/`prepend_path`, error and name caches), `ChainLoader`, `Loader::cache_key`/`is_fresh`/`class_name`; ports `Loader/ArrayTest`, `ChainTest`, `FilesystemTest` | not ported: `testLoadTemplateFromPhar` (`phar://`) |
| `ErrorTest` (`tests/error_test.rs`) | errors keep their `Source` (`Error::source()`) and offer `Error::source_excerpt(n)` | not ported (PHP-only): wrapping of `\Exception`s, `getFile()`/`getLine()` of compiled classes, custom compile nodes (`testErrorWithoutLineAndContext`) |
| `EnvironmentTest` (`tests/environment_test.rs`) | `Environment::VERSION` = `3.32.1`, `autoescape` callbacks, extension registration (tag, node visitor, filter, function, test, globals), duplicate extensions, undefined-callable callbacks, hot cache (`clear_cache`), `globals()`/`reset_globals()` with extension globals (`Extension::globals()` returns `Value`s and is honoured) | not applicable: PHP file cache, compiled classes, runtime loaders, cloning (`auto_reload` was later added, see [CHANGELOG](../CHANGELOG.md)). PHP throws `LogicException` when a global is added after a template loaded; Rust borrows the environment while a `TemplateRef` lives, so globals change between uses |
| `MarkupTest`, `Util/DeprecationCollectorTest`, `Util/CallableArgumentsExtractorTest` | `value/markup.rs`; `util::DeprecationCollector` (`collect`, `collect_dir`); argument-name normalisation table in `parser/callables.rs`, rest covered by `parser/tests/support_test.rs` | not applicable: `Util/CallableParametersTest` (PHP reflection) and the variadic snake_case deprecation (Rust callables declare parameter names) |
