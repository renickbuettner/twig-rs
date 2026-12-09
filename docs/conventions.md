# Code conventions and repo checks

Rules for code and docs, and the checks that enforce them. CI is manual-only (see [decisions.md](decisions.md)), so run the checks locally.

## Rules

| Rule | What | Enforced by |
| --- | --- | --- |
| Domain modules | Code is organised by domain (`lexer/`, `parser/`, `ast/`, `value/`, `runtime/`, `escaper/`, `sandbox/`, `loader/`, `ext/core/{filters,functions,tests,tags}/`, `error/`), not by technical layer. A domain is a directory with a small `mod.rs` that re-exports its public surface. | review |
| Small files | Target < 300 lines per file, hard limit 500. One filter/function/tag per file in the core extension where practical. | `cargo xtask check-file-size` |
| Tests | Unit tests next to the code (`#[cfg(test)]`). Parity is also measured by the upstream fixtures (`conformance/status.toml`). | `cargo test`, conformance |
| Coverage | >= 90 % line coverage for the engine crate, never lowered silently. | `cargo llvm-cov` (manual, not in CI) |
| No panics | `unwrap`/`expect` are denied by clippy outside tests. | clippy `-D warnings` |
| Language | English only for code, docs, commits and comments. | review |

## Checks

| Check | Command | Guards | In CI |
| --- | --- | --- | --- |
| Format | `cargo fmt --all --check` | style | yes |
| Clippy, workspace | `cargo clippy --workspace --all-targets -- -D warnings` | lints, no `unwrap`/`expect` | yes |
| Clippy, feature sets | `cargo clippy -p twig-rs --no-default-features --all-targets -- -D warnings` and the same with `--all-features` | feature-gated code | yes |
| Tests, workspace | `cargo test --workspace` | unit, golden, doc tests | yes |
| Tests, release embed | `cargo test --release -p twig-embed-tests` | `templates!` embedding in release | yes |
| Tests, feature sets of `twig-rs` | `cargo test -p twig-rs`, `... --all-features`, `... --no-default-features` | the real default set (workspace feature unification hides it) | yes |
| Conformance, default | `cargo run -q -p twig-conformance --bin conformance` | 483/483 non-excluded upstream fixtures, ratchet in `conformance/status.toml` | yes |
| Conformance, `pcre-fancy` | `cargo run -q -p twig-conformance --features pcre-fancy --bin conformance` | the alternative `matches` engine | yes |
| wasm32 check | `cargo check -p twig-rs --target wasm32-unknown-unknown` | core builds for wasm | yes |
| File size | `cargo xtask check-file-size` | no `crates/**/*.rs` over 500 lines | yes |
| Rustdoc | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` | rustdoc warnings | yes |
| wasm job | clippy and tests of `twig-wasm` on wasm32, `tools/wasm-build.sh default minimal full conformance tzdata`, `node --test packages/twig-wasm/test/*.test.js` | wasm package | yes (job `wasm`) |
| wasm size | `cargo xtask wasm-size-check` | size regressions | yes (job `wasm`) |
| Coverage | `cargo llvm-cov -p twig-rs` | >= 90 % | no |

## CI feature combinations

| Crate | Combination | Steps |
| --- | --- | --- |
| `twig-rs` | default (`unstable-ast`, `date`) | test |
| `twig-rs` | `--all-features` | test, clippy |
| `twig-rs` | `--no-default-features` | test, clippy |
| `twig-conformance` | default compact matcher | conformance |
| `twig-wasm` | wasm32: `default`, `minimal`, `full`, `conformance`, `tzdata` builds | clippy, test, Node suites, size budget |

Not covered: macOS, Windows, MSRV, the examples and the coverage gate. CI runs `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`; coverage is manual (`cargo llvm-cov -p twig-rs`). CI ran green once on the rewritten history (run 48345162631, 2026-12-09; it is started by hand) ([gap-analysis.md](gap-analysis.md), section 5).
