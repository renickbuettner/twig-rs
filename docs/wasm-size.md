# WASM artifact size

Measured with `tools/wasm-build.sh` (profile `wasm`: opt-level z, fat LTO, 1 codegen unit, `panic = "abort"`, then
`wasm-bindgen --target web` and `wasm-opt -Oz`), gzip level 9. `tools/wasm-size-check.sh` enforces regression
ceilings from `tools/wasm-size.budget` in CI; `tools/wasm-analyze.sh [variant]` prints the breakdown below.

| Variant | Features | raw | gzip -9 | plan target | status |
|---|---|---|---|---|---|
| default | `date` (jiff + tz database), `encoding` (encoding_rs) | 1 157 311 B | **533 073 B** | <= 350 KB | **over by 183 KB** |
| minimal | none | 642 465 B | **274 066 B** | <= 150 KB | **over by 124 KB** |
| (measurement) minimal + `date` | | 952 868 B | 387 861 B | | |
| (measurement) minimal + `encoding` | | 837 327 B | 414 875 B | | |

Both budgets are **missed**. What the bytes are (twiggy, shallow sizes, default variant, before wasm-opt):

* `data segments` ~449 KB: the tz database bundle (jiff-tzdb, 204 KB concatenated TZif), encoding_rs tables, string literals (error messages).
* `twig_rs` ~338 KB code, spread over ~6 000 small functions (interpreter 64 KB, core filters 41 KB, date 34 KB); no single outlier to remove. This is the engine itself: roughly 270 KB gzip with nothing optional.
* `core`/`alloc`/`hashbrown`/`std` ~220 KB (formatting, float printing, collections).
* `encoding_rs` 62 KB code + its tables; `jiff` 38 KB code + the tz bundle; `regex_lite` 26 KB.

Measures already taken: `regex` replaced by `regex-lite` for the `matches` operator in the wasm builds (feature `lite-regex`; it saved 380 KB gzip: 785 KB to 531 KB default, 524 KB to 272 KB minimal; the 488 upstream fixtures give the same result with it), `wasm-opt -Oz`. Tried without gain: opt-level s/3 (+17 %/+46 %), `wasm-opt --converge` / `--gufa` (< 1 %), `-O3`. Not tried because they need nightly or semantic changes: `-Zbuild-std` with `panic_immediate_abort` and `-Zlocation-detail=none`, dropping `Debug` derives, compressing the tz bundle, splitting `date`/`encoding` into lazily fetched side modules. To reach the minimal target the engine itself would have to shrink by about 45 %, which needs structural work (e.g. fewer monomorphised closures in the core extension), not tuning.

`matches` on wasm uses `regex-lite` (ASCII `\w \d \s \b`, no `\p{..}`); native keeps `regex` (feature `unicode-regex`, default).
