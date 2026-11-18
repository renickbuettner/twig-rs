# PHP oracle

Runs the reference PHP Twig (the `vendor/twig` submodule, v3.31.1) in a container and
returns lexer/parser results as JSON. Requires `podman` and network access for the
`php:8.5-cli` image on first use. `cargo test` never needs PHP or podman: it only reads
the checked-in golden files below.

```
echo '{"templates":{"index.twig":"{{ 1+2 }}"}}' | tools/php-oracle/run.sh
```

## Regenerating the golden files

| Script | Output | Consumed by |
| --- | --- | --- |
| `python3 tools/php-oracle/gen_lexer_golden.py` | `crates/twig/tests/golden/lexer.golden` | `crates/twig/tests/lexer_golden.rs` |
| `python3 tools/php-oracle/gen_parse_golden.py` | `crates/twig/tests/golden/parse.golden` (2265 hand-written cases from `parse_cases*.py`; profiles `default` and `fixtures`) | `crates/twig/tests/parse_golden.rs`, `crates/twig-conformance/tests/parse_cases_fixtures.rs` |
| `python3 tools/php-oracle/gen_parse_fixtures_golden.py` | `conformance/golden/parse-fixtures.golden` (every template of every upstream fixture) | `crates/twig-conformance/tests/parse_fixtures.rs` |

Each parse record holds the normalised AST dump (`ast::dump`), or `Class: message` for a
Twig error, plus the deprecations. After regenerating, run `cargo test --workspace`; any
new difference must be fixed in the parser or listed with a reason in
`crates/twig/tests/golden/parse-known-mismatches.txt` or `conformance/parse-known-mismatches.txt`.
The oracle only reads the submodule; never edit files under `vendor/twig`.
