# In-house hashing: `crates/twig/src/hash/`

The engine crate has no third-party runtime dependency: two hash functions that came from crates are now in-house
(`FoldState`, `xxh3`). Performance gate: one micro cell failed (+7.6 % `miss` at 4 keys), accepted by the owner as a
documented exception; end to end is -0.6 / +0.9 / +0.1 % (small / medium / large). The optional crates of that time (`jiff`,
`encoding_rs`, `fancy-regex`, `regex-syntax`) have since left `twig-rs`: dates and `matches` are in-house, and
`encoding_rs` belongs to the crate `twig-encoding`.

| Use | Before | Now |
|---|---|---|
| `Array` key hashing (`value::ordmap`) | `foldhash::fast::FixedState` | `hash::FoldState` (`hash/fold.rs`, about 200 lines, safe Rust) |
| `__string_template__<hash>` name (`runtime/api.rs`) and `EmbeddedLoader::cache_key` | `xxhash_rust::xxh3` | `hash::xxh3::{xxh3_64, xxh3_128}` (`hash/xxh3/`, scalar, safe Rust) |
| Native lookup tables (`runtime/natives.rs`) | `foldhash` | `std::collections::HashMap` default hasher (looked up by name, never iterated, not hot) |

```mermaid
flowchart LR
    K["Key (str / int)"] --> F["FoldState"] --> O["OrdMap: hash & mask -> table slot"]
    T["template source"] --> X["xxh3_128"] --> N["__string_template__ name, embedded cache key"]
    L["native name"] --> S["std HashMap (default hasher)"]
```

## 1. `FoldState`

A folded-multiply hasher: 128-bit sponge for integer writes, one 64x64 -> 128 multiply whose halves are xored, a
length-dependent short path, two lanes for inputs above 16 bytes. Derived from `foldhash` (Zlib); not byte-compatible.

| Difference from `foldhash` | Why / number |
|---|---|
| Zero-sized state (no seed), fixed constants (digits of pi) | `Array` shrinks from 72 to 64 bytes; not DoS-resistant, like the fixed-seed `foldhash` it replaces |
| Two multiply flavours selected by `cfg` | wide `u128` product where cheap (64-bit targets, wasm with `wide-arithmetic`); four-product 32-bit approximation elsewhere (`wasm32`); both unit-tested on every host (`Build<const W: bool>`) |
| Multiplier from the integer sponge forced odd | without it, 2000 consecutive negative integers had mean probe length 2.9 vs 1.4 for SipHash (even multiplier loses low-bit entropy, which the ordered map's table index uses). Found by the distribution probe, not by tuning to a benchmark size |

Rejected: FxHash (degenerates on strided integer keys: step 4096 gives mean probe length 1000 at 2000 keys), FNV
(byte-at-a-time).

Probe test (`hash/fold_probe_tests.rs`): the table in `value::ordmap` indexes with `hash as usize & mask` and probes
linearly, so low-bit quality matters. The test simulates that table (load factor 0.7).

| Probe test parameter | Value |
|---|---|
| Key families | 7: short and long strings; sequential, step-4096, step-64k and negative integers; mixed |
| Key counts | 200, 2000, 20000 |
| Requirement | mean probe length <= 2x std's SipHash on the same keys, never above 10 |
| Result at time of writing | every cell within 16 % of SipHash or better; worst: long strings at 200 keys, 1.50 vs 1.31; integer families clearly better |

## 2. `xxh3`

Scalar port of XXH3 (64 and 128 bit, seed 0, default 192-byte secret, one-shot) following the xxHash reference
algorithm (BSD-2-Clause), cross-checked against `xxhash-rust` 0.8.21 (BSL-1.0). It only has to equal PHP's `xxh128`,
because the hash is part of the visible template name (`createTemplate`, embedded cache key); naming scheme unchanged.

| Test | Detail |
|---|---|
| `hash/xxh3/tests.rs` | 37 literal vectors, lengths 0 to 5000 incl. 16/17, 128/129, 240/241, 1024/1025 and multi-block inputs |
| Fixture `template_from_string_error.test` | `85e7b092afbbcd36f11981c2ef8f1569` |
| `{{ 1 + 1 }}` | `7315828a695cbbeefbadfe3910c8012d` |
| Regenerating vectors | no dev-dependency needed; temporarily add `xxhash-rust` with feature `xxh3` and print `xxh3_64`/`xxh3_128` of the pattern `byte[i] = (i * 7 + 3) as u8` |

Licences (`THIRD_PARTY_NOTICES.md`): Zlib (foldhash), BSD-2-Clause (xxHash), BSL-1.0 (xxhash-rust).

## 3. Performance gate (thresholds fixed before measuring)

Run by the coordinator on idle cores, not by the author. Baseline = commit the branch is rebased onto (main
`b6ebf5c`, `foldhash` + `xxhash-rust`); candidate = branch tip. Both `rust-bench` binaries built with
Build both `rust-bench` binaries with `cd bench/rust-bench && cargo build --release` in the respective checkout. Run interleaved measurements on a pinned core and compare medians of repeated rounds.

It pins to one core with `taskset`, runs binaries interleaved (base, base again as A/A noise measure, candidate) for 5
rounds and takes the median of the 5 medians per cell.

| # | Rule | Threshold |
|---|---|---|
| 1 | Micro cells (`rust-bench map`, ops `hit miss build push iterate clone`, sizes 4, 16, 200, 2000; ns/element = `median_ns / ops_per_sample`) | candidate <= baseline x 1.05, or within the A/A noise of that cell if larger. Integer-key and long-key cells (`int-hit`, `int-miss`, `long-hit` of the prototype) are not in this repo's `map` mode; covered by the probe test |
| 2 | No cell above | baseline x 1.10, unless the probe statistics for that key family explain it (then the explanation goes into the report) |
| 3 | End to end (`rust-bench bench --mode warm`, complex-layout, small/medium/large 3000/600/80 iterations, median of 5 interleaved rounds) | candidate <= baseline x 1.03 per size |
| 4 | Wasm (`tools/wasm-build.sh default minimal`, `cargo xtask wasm-size-check`) | candidate artifacts not larger than baseline (gzip -9 and raw) |

Not part of the timing gate, already checked: xxh3 bit-exactness (unit tests), probe statistics (unit test), conformance 483/483.

### Results (core 2, thresholds unchanged)

Baseline `b6ebf5c` (main), candidate `hashing` rebased onto it, same `rust-bench` features and profile. A/A noise at most
0.9 % on micro cells except `iterate` (up to 5 %). Values are ns per element (e2e: ms).

| Cell | Base | Cand | Delta |
| --- | --- | --- | --- |
| hit 4/16/200/2000 | 9.48 / 9.41 / 10.68 / 13.56 | 9.24 / 9.41 / 10.05 / 12.82 | -2.5 / 0.0 / -5.9 / -5.5 % |
| miss 4/16/200/2000 | 7.58 / 7.71 / 7.54 / 12.60 | 8.14 / 7.84 / 7.34 / 12.05 | **+7.5** / +1.7 / -2.6 / -4.4 % |
| build 4/16/200/2000 | 45.88 / 46.17 / 56.22 / 59.84 | 44.96 / 47.44 / 55.46 / 59.49 | -2.0 / +2.8 / -1.4 / -0.6 % |
| push 4/16/200/2000 | 26.83 / 22.09 / 25.96 / 23.42 | 27.86 / 21.60 / 25.20 / 22.73 | +3.8 / -2.2 / -2.9 / -3.0 % |
| iterate 4/16/200/2000 | 1.18 / 0.66 / 0.68 / 0.68 | 1.15 / 0.68 / 0.67 / 0.65 | -2.3 / +2.2 / -1.1 / -5.5 % |
| clone 4/16/200/2000 | 17.94 / 14.67 / 14.32 / 14.25 | 18.16 / 14.64 / 14.21 / 14.27 | +1.2 / -0.3 / -0.8 / +0.1 % |
| e2e warm small/medium/large (ms) | 0.3736 / 3.0410 / 26.581 | 0.3713 / 3.0685 / 26.616 | -0.6 / +0.9 / +0.1 % |

### The miss-4 outlier

One cell misses the +5 % rule: `miss` at size 4 (+7.5 %, below the +10 % hard limit). Not hashing cost (`hit` at size 4
is faster) but the probe statistics of that single 4-key set: the benchmark looks up `miss0..miss3` in a table of 8 slots
holding `key0..key3`.

| Keys | Mean probes, unsuccessful lookup: `FoldState` vs `foldhash` | Measured |
|---|---|---|
| 4 | 2.5 vs 1.25 (2.5 = textbook value for a random hash at load 0.5, `(1 + 1/(1-a)^2)/2`; `foldhash` is lucky on this set) | +7.5 % |
| 16 | 3.06 vs 2.13 | +1.7 % |
| 200 | 1.91 vs 1.84 | -2.6 % |
| 2000 | 2.36 vs 2.32 | -4.4 % |

No constant was changed to fit this cell; the gate text is unchanged.

**Owner decision:** an independent re-run by the coordinator (base `b6ebf5c`, candidate from the rebased branch, core 2,
A/A <= 0.2 %) reproduced the one failing cell: `miss` at size 4, **+7.6 %** against the +5 % rule. The owner accepted it as a
documented exception: probe luck on a 4-key set, `hit` is faster, 200/2000 entries equal, end to end -0.5 / +0.8 / +0.5 %.
The wasm-artifact part of that acceptance ("smaller") is void, see the withdrawn size claim below. Thresholds not changed.

### Earlier push +16 % to +62 % was a baseline mismatch

| Fact | Detail |
|---|---|
| Cause | the candidate branch was still based on a commit before main made `encoding` and `pcre-fancy` opt-in, so the two `rust-bench` binaries differed in features and code layout |
| Check | pre-hash commit `4d850a8` built the same way showed the same slowdown against main; an identity hash for integer keys did not remove it |
| After rebase onto main | push cells -3 % to +4 % |
| Rule | always build base and candidate from the same ancestry |

### Size measurements: earlier claim withdrawn (2026-12-09)

The table that stood here (default 740532 -> 737317, minimal 634334 -> 631142 bytes) was measured on wasm builds that
trapped on every template load (`SystemTime::now()` in the template cache, fixed in the commit "fix(wasm): no system
clock on wasm32"). The optimiser had removed the render path behind the panic, so those sizes were too small and the
"smaller" claim is void.

Real sizes after the fix (`tools/wasm-build.sh`, `cargo xtask wasm-size-check`), bytes:

| Variant | raw now | gzip now | raw before (see [wasm-size.md](wasm-size.md)) | gzip before | gzip delta |
|---|---|---|---|---|---|
| default | 748668 | 330791 | 748243 | 329883 | +908 (+0.9 KB) |
| minimal | 642374 | 275564 | 642273 | 274935 | +629 (+0.6 KB) |
| full | 1163023 | 537747 | 1162785 | 536516 | +1231 (+1.2 KB) |

"Before" = recorded in `docs/wasm-size.md` before the cache, loader, derive, ordmap and hashing work. The delta is
not attributable to a single change. The size rule of the gate ("not larger than baseline") was therefore **not verified
for the hashing change alone**; the budget ceilings still hold.
