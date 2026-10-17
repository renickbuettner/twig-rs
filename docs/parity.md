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

`cargo test --workspace`: 284 unit tests in `twig-rs` (2 ignored, see above), plus lexer/parser golden tests and the fixture tests.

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
