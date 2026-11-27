# WASM artifact size

Measured with `tools/wasm-build.sh` (profile `wasm`: opt-level z, fat LTO, 1 codegen unit, `panic = "abort"`, then
`wasm-bindgen --target web` and `wasm-opt -Oz`), gzip level 9. `tools/wasm-size-check.sh` enforces regression
ceilings from `tools/wasm-size.budget` in CI; `tools/wasm-analyze.sh [variant]` prints the breakdown below.

| Variant | Features | raw | gzip -9 | plan target | status |
|---|---|---|---|---|---|
| default | `date` (jiff + tz database), `encoding` (encoding_rs) | 2 084 802 B | **871 207 B** | <= 350 KB | **over by 521 KB** |
| minimal | none | 1 571 604 B | **611 279 B** | <= 150 KB | **over by 461 KB** |

Both budgets are **missed**, by a wide margin. Before the rebase onto the PCRE work on main (which moved `matches`,
`preg_*`-style regexes to `fancy-regex` + `regex-syntax`, with full Unicode tables and no lite variant) the same
build measured 533 KB / 274 KB gzip (with a `regex-lite` feature that no longer exists). The regex stack alone now
costs about 340 KB gzip.

What the bytes are (twiggy, shallow sizes, before wasm-opt):

| | default | minimal |
|---|---|---|
| data segments (tz database, encoding tables, Unicode tables, strings) | 808 KB | 438 KB |
| `twig_rs` code (interpreter 76 KB, core filters 39 KB, date, ...) | 365 KB | 328 KB |
| `regex_automata` + `regex_syntax` + `fancy_regex` + `aho_corasick` | 457 KB | 457 KB |
| `core` / `alloc` / `hashbrown` / `std` | ~345 KB | ~330 KB |
| `encoding_rs`, `jiff` code | ~100 KB | 0 |

Tried: `wasm-opt -Oz` (used), opt-level s/3 (larger), `--converge`/`--gufa` (< 1 %), `fancy-regex` without `unicode`/`perf`
(-50 KB gzip only, and it changes PCRE `/u` semantics, so not adopted). Not tried (nightly or semantic changes):
`-Zbuild-std` with `panic_immediate_abort`, `-Zlocation-detail=none`, dropping `Debug` derives, a hand-written
regex subset for wasm, loading the tz data lazily as a side module. Reaching the targets needs a lighter regex
backend for wasm (a decision for the owner of the PCRE layer) and lazy tz/encoding data; tuning alone will not do it.
