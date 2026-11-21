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

- `matches` with an invalid regex body (`'/[/'`): PHP reports the PCRE compile error; the Rust port has no PCRE parser yet.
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
| Conformance runner (`cargo run -p twig-conformance --bin conformance`), 488 upstream integration fixtures | 458 pass, 0 fail, 30 skip |
| Oracle render goldens (`conformance/golden/render*.golden`, PHP Twig 3.31.1) | `render-m5.golden` adds 72 escaper cases (js, css, url, html_attr, custom escapers, safe classes, callback autoescape); all match byte for byte |
| DATA fallback (`conformance/golden/data/*.json`) | 24 fixtures whose DATA is PHP code are exported as typed JSON by `tools/php-oracle/data_export.php` and replayed through `phpdata::export` |
| Line coverage of the new M5 files (escaper, date, random, enums, encoding, phpdata export) | at least 93 % per file, except `date/convert.rs` at 88.9 % |

Implemented in M5: escaper strategies js/css/url/html_attr/html_attr_relaxed, custom escapers, file-extension strategy, safe classes; `date`, `date_modify`, `date()`, `DateTime`/`DateInterval`/`DateTimeZone` values on `jiff` (feature `date`, default); `random`/`shuffle` with a PHP-exact MT19937 (`Environment::seed_random`); `enum`/`enum_cases` through `Environment::register_enum`; `convert_encoding` on `encoding_rs` (feature `encoding`, includes GB18030, GBK, Big5 and an ISO-2022-JP encoder); invalid-UTF-8 strings (`InvalidUtf8`) with PHP's "Malformed UTF-8" errors in `reverse`, `split`, `shuffle`, `random` and `matches`.

Skips (30), counted by reason:
- 20 host-class DATA (`TwigTestFoo`, `IteratorAggregateStub`, `MagicCallStub`, `ToStringStub`) or PHP-only DATA syntax (`$` variables, closures, `__DIR__`, `class` constants): shims for these are not written yet (not-yet).
- 5 PHP-only: `xdebug`-dependent dump fixtures (2), `SimpleXMLElement` (2), a PHP-version condition that is false (1).
- 1 PCRE backtracking control verbs (not-yet); `magic_call.test` needs `__call` which a snapshot cannot express (documented skip).

Deviations from PHP:
- Strings are UTF-8 internally; other charsets exist at the boundary only (`convert_encoding`, `InvalidUtf8`). `render_bytes` and loader charset decoding are not implemented.
- The date parser is a documented `strtotime()` subset (ISO/slash/textual dates, times with zones, `@ts`, keywords, `+N unit`, `ago`, weekdays, `first/last day of`); anything else raises `Failed to parse time string`. `modify` and `setTimezone` return copies.
- Exported DATA objects are structural snapshots (public properties, items, count, string value, zero-argument getters).
- PCRE compile-error text and backtrack limits are not reproduced; backrefs/lookaround raise NotImplemented.
- Still open from the M5 scope: sprintf/round/json_encode/number_format edge-case sweeps beyond the upstream fixtures.
