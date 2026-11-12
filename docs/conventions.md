# Code conventions

- **Domain modules.** Code is organised by domain (`lexer/`, `parser/`, `ast/`, `value/`, `runtime/`, `escaper/`, `sandbox/`, `loader/`, `ext/core/{filters,functions,tests,tags}/`, `error/`), not by technical layer. Each domain is a directory with a small `mod.rs` that re-exports its public surface.
- **Small files.** Target < 300 lines per file, hard limit 500 (CI check `tools/check-file-size.sh`). One filter/function/tag per file in the core extension where practical.
- **Tests and coverage.** Every module ships unit tests next to the code (`#[cfg(test)]`). Parity is additionally measured by the upstream fixtures (`conformance/status.toml`). Coverage is tracked with `cargo llvm-cov`; the gate is >= 90 % line coverage for the engine crate, never lowered silently.
- **No panics in the engine.** `unwrap`/`expect` are denied by clippy outside tests.
- **English only** for code, docs, commits and comments.
