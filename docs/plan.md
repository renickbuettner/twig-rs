# twig-rs implementation plan (historical)

Written 2026-12-08, shortened 2026-12-09. Parity baseline: **Twig v3.31.1** (released 2026-11-24; 4.0.0-beta1 the same day). Current state lives in [parity.md](parity.md), [gap-analysis.md](gap-analysis.md) and [decisions.md](decisions.md); this page keeps the milestones and the reasoning that is still valid.

Evidence labels: **[verified]** checked in the Twig 3.31.1 source, the registries or the PHP reference (PHP 8.5.12, `precision=14`, `serialize_precision=-1`); **[measured]** counted with a script; **[assumed]** reasoned, not measured; **[unknown]** needs a spike.

## Recommendation

| Item | Plan |
| --- | --- |
| What | From-scratch engine: one core crate (hand-written lexer, Pratt parser, AST, node visitors, tree-walking interpreter over a resolved IR, core extension, escaper, sandbox, loaders), one WASM glue crate for npm, one conformance crate running Twig's 488 `.test` fixtures plus oracle-generated goldens |
| Parity | A ratcheting pass count against fixtures, not a feature checklist. PHP scalar semantics (loose comparison, float printing, array keys, string conversion) are a separate, oracle-pinned module |
| Confidence | High on architecture, measurement and crate layout; medium on WASM packaging and size budget (since built, see M7); low on effort per milestone (no estimates given on purpose) |
| If you decide otherwise (MiniJinja or Tera) | Keep the conformance crate and the PHP oracle anyway: they are engine-independent and show within days how far a fork drifts; that number is the real cost |

## Why from scratch

| Alternative | Finding | Evidence |
| --- | --- | --- |
| Existing Rust Twig ports | crates.io `twig` 0.1.0 last updated 2015-12-11, owner `Nercury`; Nercury/twig-rs, colin-kiegel/twig-rust, rust-web/twig stopped in 2015; `oak-twig` is a parser only; all tried a 1:1 class port | crates.io [verified]; repos [search results, not re-inspected] |
| MiniJinja 3.1.0 (2026-11-07), Tera 2.4.0 (2026-09-11) | Jinja2 semantics; gap is runtime semantics real Twig templates rely on (below) | versions [verified]; feature sets not re-inspected |
| twig.js 3.0.0 (2026-03-26) | README: "supports a limited subset of the Twig templating language" | npm [verified] |
| twing 7.3.1 (2026-02-09) | "first-class JavaScript Twig compiler"; parity unknown | npm [verified] |
| Neither JS engine serves Rust apps | One Rust core for Rust and browser is the point | n/a |
| The reference is scriptable | Twig clone runs under `docker.io/library/php:8.5-cli` via podman with a 5-line PSR-4 autoloader, no composer; `Twig\Environment::VERSION` = 3.31.1 | [verified] |

Semantics a Jinja fork would have to retrofit, all [verified] with the oracle:

| Area | Example |
| --- | --- |
| Comparison (`CoreExtension::compare`, `CoreExtension.php:1123`) | `"1e3" == "1000"` true, `"abc" == 0` false |
| Truthiness | `"0"` false, `"0.0"` true |
| Float printing | `0.1 + 0.2` prints `0.3`, `2**63` prints `9.2233720368548E+18` |
| Structure | ordered PHP arrays with key normalisation; `getAttribute` order; escaper safe-analysis (`is_safe`, `pre_escape`, `preserves_safety`); `embed`/`use`/`apply`/`guard`/`types`; macro scoping; sandbox |
| Errors | byte-identical messages incl. "Did you mean" (`src/Error/SyntaxError.php:32-44`) |

## Architecture

```mermaid
flowchart LR
    S["Source"] --> L["Lexer"] --> P["Parser + Environment"] --> A["AST"]
    A --> V["Node visitors<br/>safe-analysis, sandbox, optimizer"]
    V --> W["Lowering to Program"]
    W --> I["Interpreter"]
    I --> O["String or Writer"]
```

| Part | Decision | Reason or detail |
| --- | --- | --- |
| Lexer | hand-written state machine: `DATA`, `BLOCK`, `VAR`, `STRING`, `INTERPOLATION` (`src/Lexer.php:45-49`) | whitespace control `-` and `~`, `#{...}` interpolation, `verbatim`, inline `#` comments, numbers with `_` and exponents (`{{ 1_000 }}` prints `1000`), configurable delimiters; tokens carry line and column |
| Parser | Pratt, operator table from `CoreExtension::getExpressionParsers()` (`:344-407`) | table below; 3.x precedence plus the 3.15 `PrecedenceChange` diagnostic; the 4.0 table under `Dialect::Twig4` |
| Parser needs the `Environment` | unknown filter/function/test/tag is a compile-time `SyntaxError` (`src/Parser.php:510-569`) | registration precedes parsing as in Twig; the harness classifies "not yet implemented" from that error |
| AST | public behind `unstable-ast` | visitors can live outside the core |
| Execution | tree-walking interpreter over a lowered IR; no bytecode VM, no codegen | Twig's cost is runtime semantics, not dispatch; templates load dynamically in WASM; the compiled-template model maps 1:1 onto a `Program` with block and macro tables. VM later behind the same boundary [assumed] |
| Output | `Output` sink (`String`, `fmt::Write`, `io::Write`, JS callback); `render()` returns a string | "sandbox may fail mid-stream" caveat applies (`doc/sandbox.rst:102-106`); `display()` streaming was not built |
| Errors | one `Error` with kind `Syntax`, `Runtime`, `Loader`, `Security`; Twig's exact wording | deprecations go to a `DeprecationSink` |

Operator precedence [verified]: `?:` 5, `or` 10, `xor` 12, `and` 15, `b-or` 16, `b-xor` 17, `b-and` 18, comparisons/`in`/`not in`/`matches`/`starts with`/`ends with`/`has some`/`has every`/`===`/`!==` 20, `..` 25, `+ -` 30, `~` 40, `* / // %` 60, `**` 200 (right), `??` 300 (right), unary `not` 50, unary `- +` 500. Twig 4 changes: `~` 27, `??` 5, `not` 70.

### Value model

```rust
pub enum Value {
    Null, Bool(bool), Int(i64), Float(f64),
    Str(Arc<str>),            // UTF-8 only
    Array(Arc<Array>),        // one ordered map for sequences and mappings
    Markup(Arc<Markup>),      // string + strategies it is safe for (3.31 per-strategy safety)
    Object(Arc<dyn Object>),  // host structs, DateTime/Interval, closures, enums, JS proxies
}
```

| Part | Decision | Status |
| --- | --- | --- |
| `Array` | one type, `Key::{Int, Str}`, PHP key normalisation, next-index counter, `array_is_list` for `sequence`/`mapping`, copy-on-write; no separate list type (`merge`, `keys`, `sort`, `batch`, `slice`, `column`, `loop` depend on it) | Built; the `IndexMap` in the plan was replaced by `value::ordmap` ([ordmap.md](ordmap.md)) |
| `Object` trait | `get_attr`, `call_method`, `has_attr`, `to_string`, `iter`, `len`, `type_name`, `as_any`; every call goes through one `Access` chokepoint that consults the sandbox | Built |
| Conversion | planned `serde` feature and `#[derive(TwigObject)]` | Superseded by `ToValue` and `#[derive(ToValue, Template)]` ([derive.md](derive.md)); `serde` still open |
| `getAttribute` | array, then property, then `name()`, `getName()`, `isName()`, `hasName()` (`CoreExtension.php:1908`), `strict_variables`, `DateTimeInterface` (`:1882`) | Built |

`php` module, pinned by oracle goldens ([verified] facts to encode):

| Area | Facts |
| --- | --- |
| Truthiness | `"0"` and `-0.0` false; `"0.0"`, `"00"` true; `[]`, `null`, `""`, `0`, `0.0` false |
| Comparison true | `null == false`, `[] == false`, `"" == null`, `1 == "1 "`, `" 1" == 1`, `"1" == "01"`, `"10" == "1e1"`, `100 == "1e2"`, `[1,2] == [1,2]` |
| Comparison false | `"abc" == 0`, `0 == ""`, `0 == "a"`, `0.1+0.2 == 0.3` |
| Spaceship | `null <=> ""` = 0, `true <=> "a"` = 0, `[1,2] <=> [1,3]` = -1, `null < -1` true |
| Arithmetic | `6/3` = `2`, `1/2` = `0.5`, `7//2` = `3`, `-7//2` = `-4`, `7.5//2` = `3`, `-7%3` = `-1`, `7%2.5` = `1` (truncated, PHP deprecation), `2**-1` = `0.5`, `2**63` and `PHP_INT_MAX+1` overflow to `9.2233720368548E+18`, `"5"+3` = `8`, `"5 apples"+3` = `8` (warning), `"abc"+1` is `RuntimeError("Unsupported operand types: string + int")` |
| String conversion | `true ~ ""` = `1`, `false`/`null` empty, `1.0` is `1`, `1.0E+25` stays, `100000000000000000000` is `1.0E+20`, `[1,2] ~ ""` is `Array` with a warning |
| `json_encode` | `0.1+0.2` is `0.3`, `1.5` is `1.5` (shortest round trip) |
| Case | string filters are `mb_*` on code points; `"ß"\|upper` = `SS` (matches Rust `to_uppercase`) |
| `Markup` `same as` string | **[unknown]**: needs `StringLoaderExtension` in the oracle batch (open question 9) |

## Crates

| Path | Published as | Purpose | Note |
| --- | --- | --- | --- |
| `crates/twig` | `twig-rs` (lib `twig_rs`) | core | Planned feature list is superseded: the defaults are `unstable-ast` and `date`; `derive`, `embed` and `serde` are opt-in; charsets live in the crate `twig-encoding` ([decisions.md](decisions.md)) |
| `crates/twig-conformance` | no | `.test` parser, harness, PHP-literal DATA parser, shims, golden loader, ratchet | compiles for wasm32 |
| `crates/twig-wasm` | npm `twig-wasm` | cdylib, wasm-bindgen glue, marshalling, loader/callback bridges | |
| `crates/twig-extra-*` | crates.io | html-extra and string-extra equivalents | M8, not built |
| `vendor/twig` | submodule at `v3.31.1` | fixtures, test ports, oracle | no vendored copy |
| `conformance/golden/` | yes | checked-in PHP-Twig golden fixtures | |

No `twig-lexer`/`twig-parser`/`twig-value` split: the parser depends on the environment registry [verified] and the value type is used everywhere; revisit only if a third party needs the parser alone.

Names: crates.io `twig` is taken (0.1.0, 2015), `twig-rs` free [verified 2026-12-08]; npm `twig` is twig.js, `twig-wasm` free. Decision: `twig-rs` and `twig-wasm`, same version.

## Measuring parity

| Item | Fact |
| --- | --- |
| Fixtures | 488 `.test` files [verified]: autoescape 3, exceptions 14, expressions 55, extensions 2, filters 72, functions 70, macros 30, operators 5, regression 10, tags 195, tests 26, whitespace 6 |
| Markers | `--TEST--`, `--CONDITION--` 15, `--DEPRECATION--` 21, `--TEMPLATE--` 682 templates (147 multi-template files), `--DATA--` 483, `--CONFIG--` 19, `--EXPECT--` 399, `--EXCEPTION--` 103 |
| `--DATA--` is PHP code | at most 395 plain `return [...]`, at least 73 with classes/closures/`$twig->`/`mktime`, 1 other, 19 none [measured by regex, upper bound for "plain"] |
| Test extension | the harness reproduces `tests/IntegrationTest.php` registrations (Debug, Sandbox with a `dump`-only policy, StringLoader, `TwigTestExtension`, stubs); 20 fixtures reference them [measured by grep] |
| Acceptance | per fixture by requirement: an unimplemented built-in is `skip: not-yet(x)`; a milestone is accepted when all non-skipped fixtures pass and its `not-yet` skips are gone |
| Ratchet | `conformance/status.toml` holds the expected result; CI fails if a `pass` regresses or a new pass is not promoted |
| Sandbox gap | no non-legacy sandbox fixture exists (all `.legacy.test`), so sandbox and escaper parity come from PHPUnit ports |

DATA pipeline:

| Step | What |
| --- | --- |
| 1 | Rust PHP-literal subset parser for plain literals (no PHP in `cargo test`); fallback: oracle exports typed JSON to `conformance/golden/data/` |
| 2 | Code-bearing DATA gets shims in `twig-conformance/src/shims/`; inexpressible ones are `skip` with a reason |
| 3 | `--CONDITION--` evaluated as PHP >= 8.1, no xdebug |
| 4 | `--EXCEPTION--` compares `Class: message` |
| 5 | `--DEPRECATION--` compares collected messages; `.legacy.test` runs in a separate non-gating job |

Differential testing used the PHP 8.5/Twig reference. Golden corpora cross operators with a value pool (`null, true, false, 0, 1, -1, 0.0, -0.0, 1.5, "", "0", "0.0", "1e3", " 1", "1 ", "abc", [], [1], {"a":1}`), filters, `date` formats, `format`/`number_format`/`round`/`json_encode` edge cases and escaper tables; each file records PHP version, Twig version, `precision`, `serialize_precision`. Bumping PHP or Twig is an explicit PR with the golden diff. Grammar-driven fuzzing (`proptest`, nightly) was planned for M5 and not built ([gap-analysis.md](gap-analysis.md) section 5).

Planned PHPUnit ports (priority order; outcome in [parity.md](parity.md)): `LexerTest`, `ExpressionParserTest`, `ParserTest`, `TokenStreamTest`, `Extension/CoreTest`, `EscaperTest`, `EscaperRuntimeTest`, `SafeAnalysisTest`, `NodeVisitor/*`, `Sandbox*`, `TemplateTest`, `TemplateEscapeStrategyTest`, `FileExtensionEscapingStrategyTest`, `Loader/*`, `MarkupTest`, `ErrorTest`, `EnvironmentTest`, `Util/*`.

## Scope

| Bucket | Items | Handling |
| --- | --- | --- |
| Core filters | `date date_modify format replace number_format abs round url_encode json_encode convert_encoding title capitalize upper lower striptags trim nl2br spaceless join split sort merge batch column filter map reduce find reverse shuffle length slice first last default keys invoke escape e raw` | port (M3/M5) |
| Core functions | `dump parent block attribute max min range constant cycle random date include include_only source enum_cases enum template_from_string render_sandboxed` | port; `constant`/`enum` via host registries; `dump` in `var_dump` format |
| Core tests | `even odd defined same as none null divisible by constant empty iterable sequence mapping true` | port (M2) |
| Core tags | `apply autoescape block deprecated do embed extends flush for from guard if import include macro sandbox set types use verbatim with` | port; `flush` is a no-op |
| Extras (PHP packages in `extra/`) | html-extra, string-extra, intl-extra, markdown/inky/cssinliner, cache-extra | opt-in; html, string, markdown and an intl subset exist ([gap-analysis.md](gap-analysis.md) section 4) |
| PHP-only | `constant('Class::X')`, PHP enums, method calls on PHP objects, `attribute()`, `dump` of PHP objects, `__call`/`ArrayAccess` on PHP classes | mapped to `Object`/registries where possible, else `skip: php-only`, counted separately |

Release definitions: **0.1.0** = at least 95 % of non-php-only fixtures pass, every skip reasoned in `docs/parity.md` (met: 100 %). **1.0.0** = 100 % of non-php-only fixtures, all golden corpora green, dedicated regression tests for the ten sandbox fixes in the 3.31.1 changelog [verified count] (not assessed here).

## Milestones

Each milestone ends with `conformance/status.toml` ratcheted and `docs/parity.md` updated.

```mermaid
flowchart LR
    M0["M0 Foundations"] --> M1["M1 Front end"] --> M2["M2 Values and expressions"]
    M2 --> M3["M3 Simple tags, escaping"] --> M4["M4 Inheritance, macros"]
    M4 --> M5["M5 Filters, functions"] --> M6["M6 Sandbox, API freeze"]
    M6 --> M7["M7 WASM and npm"] --> M8["M8 Extras"] --> M9["M9 Beyond parity"]
```

| # | Scope | Acceptance | Status | Result |
| --- | --- | --- | --- | --- |
| M0 Foundations | workspace, CI, submodule `vendor/twig@v3.31.1`, `.test` parser, PHP-literal parser, test-extension port, ratchet, podman oracle, `THIRD_PARTY_NOTICES.md` | harness lists all 488 fixtures; oracle round-trips a template | Done | harness, oracle, ratchet in place |
| M1 Front end | lexer, token stream, Pratt parser, core tag parsers, `Error` with Twig wording and "Did you mean", whitespace control, `verbatim`, interpolation, `types`/`guard`/`deprecated` parsing | every fixture parses or fails with its byte-identical `SyntaxError`; lexer/parser ports pass; `exceptions/*` pass | Done | 638 + 44 of 682 templates identical, 0 known mismatches ([parity.md](parity.md)) |
| M2 Values and expressions | `Value`, `Array`, `Object`, `Access` chokepoint, `php` module with goldens, interpreter, operators, core tests, `getAttribute`, `strict_variables`, arrow functions, spread, named args | `expressions/*`, `operators/*`, `tests/*` fixtures not needing later features pass (49/55, 18/26, 5/5 by usage counts) | Done | via final conformance |
| M3 Simple tags and escaping | `set`, `if`, `for`, `with`, `do`, `apply`, `autoescape`, `verbatim`, `flush`; escaper runtime; safe-analysis; `Markup`; escaper ports | `autoescape/*`, `whitespace/*`, listed `tags/*`; escaper tables green | Done | `SafeAnalysisTest`, `NodeVisitor/EscaperTest` not portable |
| M4 Inheritance and macros | `extends`, `block`, `parent()`, `use`, `embed`, `include`, `source`, `macro`/`import`/`from`/`_self`, `guard`, `types`, `template_from_string`, `TemplateWrapper`, loaders | remaining `tags/*`, `macros/*`, `--DEPRECATION--` fixtures, loader and macro ports | Done | 332-case `render-ext.golden`; loaders ported later ([parity.md](parity.md)) |
| M5 Filters and functions | all core filters/functions incl. `date` on `jiff`, `format`, `number_format`, `convert_encoding`, `random`, `dump`; nightly fuzzing | `filters/*`, `functions/*` except php-only; at least 95 % overall | Done, except fuzzing | 479/0/9 then 483/0/5; 629-case `render-m5.golden`; fuzzing not built |
| M6 Sandbox, API freeze, 0.1.0 | `SecurityPolicy`, `{% sandbox %}`, `render_sandboxed`, ten 3.31.1 regression tests, sandbox ports, API freeze, `criterion` vs MiniJinja (within 3x **[assumed target]**), publish | sandbox ports green; docs; published | Partly | sandbox done, matches oracle on 120+ cases; `Extension/SandboxTest` covered by goldens; `SandboxStateChangeTest`/`SandboxDeprecationsTest` N/A. **Not done:** API freeze, MiniJinja benchmark, publish (deferred) |
| M7 WASM and npm | `twig-wasm`, marshalling, proxies, callbacks, loader bridge, `renderAsync`, TS types, size job, conformance on wasm32, publish | same pass set as native; Node 20+, Bun, Vite, Next.js, browser; under budget; provenance publish | Partly | all 488 fixtures give native status through wasm (483/0/5); Node 20/22/24 and Bun run the suites; default 330 KB gzip (budget 350 KB met), `full` 537 KB, `minimal` 275 KB (target 150 KB **not met**, floor about 270 KB, [wasm-size.md](wasm-size.md)). Not verified: Vite, Next.js; not published |
| M8 Extras | `twig-extra-html`, `twig-extra-string` subset, `#[derive(TwigObject)]`, `tracing` feature, cms-rs integration | ported subset of `extra/*/Tests`; cms-rs admin renders on twig-rs | Not started | derive work went to `ToValue`/`Template`; extras open ([gap-analysis.md](gap-analysis.md) section 4); cms-rs integration not verified here |
| M9 Beyond parity | `Dialect::Extended`; `Dialect::Twig4` once 4.0 is final | parity-mode fixture set unchanged | Not started | none |

Order rationale: expressions before tags; the sandbox chokepoint in M2 because retrofitting policy checks into `getAttribute`/`__toString` is how the 3.31.1 bypasses happened; escaping before inheritance because safe-analysis affects every later tag; filters last (many, independent); policy and release together so the API freeze includes the sandbox.

## Risks and decisions

| # | Risk | Decision | Status |
| --- | --- | --- | --- |
| 1 | `date` family is PHP `DateTime` + `strtotime` (`CoreExtension.php:585-622`) | `jiff` for instants/zones/formatting, hand-ported format-character table, hand-written parser for ISO/RFC/`@ts`/common absolute formats plus a documented relative subset; else `RuntimeError("Unsupported date string")` | Built; actual error text is `Failed to parse time string`; grammar in [parity.md](parity.md) |
| 2 | `format` is raw `sprintf` (`:560-562`) | port PHP's spec and its `ValueError`/`ArgumentCountError` messages; golden-tested | Built |
| 3 | `number_format`, `round` (`:702`): half-away-from-zero, `(float)` cast, no negative zero; `round` has `common`/`ceil`/`floor` | golden-tested | Built |
| 4 | Regex dialect: `matches` is `preg_match` with delimiters and flags (`:1182-1197`) | planned: translate to `regex`, `fancy-regex` feature for lookaround | Superseded: the in-house compact matcher is the only engine; `fancy-regex` was removed before 0.1.0 |
| 5 | Bytes vs UTF-8 | UTF-8 inside; `Environment::charset`, per-template loader charset, BOM sniffing, `render_bytes`, `convert_encoding` on `encoding_rs`; unmappable chars become HTML references in HTML contexts and `?` elsewhere; no UTF-16/32 or binary-safe strings | Built; feature is opt-in now |
| 6 | Case mapping | `upper`/`lower` as Rust std (full mapping, `ß` verified); `title` per `MB_CASE_TITLE`; `capitalize` first code point upper; small titlecase table, no ICU | Built, multilingual golden |
| 7 | Escaping is where silent XSS lives | port `EscaperRuntime` literally (js `\uXXXX` with `,._` allow-list, css `\XX `, html_attr entities, url rawurlencode, `html_attr` to `html_attr_relaxed` to `html` aliasing `:28-29`), per-strategy `Markup` safety | Built |
| 8 | PHP-only features | registries and `Object` where possible; else `skip: php-only`, counted separately, never emulated | Active |
| 9 | Error-message parity | suggestions (`levenshtein`, same ranking), nested line numbers, source excerpts; any divergence is a fixture failure | Active |
| 10 | 3.31 deprecations for 4.0; 4.0-beta1 changes `for ... else`, `loop`, `raw`, escape chars, sandbox defaults | `Twig3` = 3.31.1 incl. deprecated paths with identical messages; planned `docs/twig4.md` ledger for `Dialect::Twig4` | Ledger not written |
| 11 | PHP-semantics checks cost more than MiniJinja's design | slot-resolved variables, interned names, `Arc<str>` outputs, ASCII fast paths, no per-call `HashMap`; VM only if profiles show dispatch cost | Measured: [performance.md](performance.md), [benchmark-matrix.md](benchmark-matrix.md) |
| 12 | 3.31.1 lists ten sandbox fixes, all "path reached `__toString`/property access without a policy check" | one `Access` chokepoint for `to_string`, `get_attr`, `call_method`; `Object` methods `#[doc(hidden)]`; regression test per entry | Chokepoint built; per-entry tests not assessed here |
| 13 | `SystemTime::now()` unavailable on `wasm32-unknown-unknown` [assumed from std docs]; `jiff` `js` feature and `tzdb-bundle-always`, `getrandom` 0.4 `wasm_js` [verified] | `Clock`, `Rng`, local timezone as environment hooks wired to JS; harness injects fixed values | Partly: wasm builds take host-supplied tz data; commit `49c671e` fixed a clock trap in the template cache |
| 14 | WASM instance corruption and size | depth limits, no-panic policy, feature gates, CI size budget | Built ([conventions.md](conventions.md)) |
| 15 | Licensing | Twig BSD-3-Clause; submodule carries its `LICENSE`; ported tables acknowledged in `THIRD_PARTY_NOTICES.md` | Done |

## Open questions

| # | Question | Status |
| --- | --- | --- |
| 1 | Crate name | Resolved: `twig-rs` |
| 2 | Async loaders in WASM: is sync contract plus `renderAsync` and `staticDependencies` enough for the CMS editor, or is a dependency pre-walk API needed? | Open |
| 3 | Which relative-date `strtotime` subset must work in practice (needs a list from real templates)? | Open; a documented subset exists ([parity.md](parity.md)) |
| 4 | Is `fancy-regex` enough, or do real templates need more PCRE? | Closed: `fancy-regex` was removed; the compact matcher passes 483/483 |
| 5 | intl-extra: ICU4X (large), JS `Intl` in WASM (free, non-identical), or out of scope? | Resolved: `twig-intl` embeds generated CLDR 48 tables for 33 languages, no ICU dependency; a subset of the filters |
| 6 | Twig 4.0 timing | Resolved: Twig 3 first |
| 7 | Bytes vs UTF-8 | Resolved: UTF-8 internal, charsets at the boundaries |
| 8 | Thread model: `Environment: Send + Sync` with an interior `RwLock` cache, or cheap per-request clones? | Resolved in practice: `Send + Sync` ([parallelism.md](parallelism.md)) |
| 9 | Is a `Markup` `same as` its string in PHP? Unmeasured; affects `Value::Markup` vs a flag on `Str` | Open (`Markup` stayed a separate `Value` variant) |
| 10 | Are 350 KB / 150 KB gzip the right ceilings for client-side rendering? | Open; 350 KB met, 150 KB not met |

Sources (2026-12-08): Twig v3.31.1 source and `tests/`, Twig 4.x `CHANGELOG`, `doc/deprecated.rst`, `doc/sandbox.rst`; crates.io API (`twig`, `minijinja`, `tera`, `wasm-pack`, `wasm-bindgen`, `jiff`, `getrandom`, `regex`); npm (`twig`, `twing`, `twig-wasm`); PHP 8.5.12 via podman; [Twig docs](https://twig.symfony.com/doc/3.x/); [twigphp/Twig](https://github.com/twigphp/Twig); [rust-web/twig](https://github.com/rust-web/twig); [Nercury/twig-rs](https://github.com/Nercury/twig-rs); [oak-twig](https://docs.rs/crate/oak-twig/latest); [minijinja-js](https://app.unpkg.com/minijinja-js@2.14.0/files/README.md); [twing](https://github.com/ericmorand/twing); [Sunsetting the rustwasm GitHub org](https://blog.rust-lang.org/inside-rust/2025/07/21/sunsetting-the-rustwasm-github-org).
