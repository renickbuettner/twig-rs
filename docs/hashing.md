# In-house hashing: `crates/twig/src/hash/`

The engine crate has **no third-party runtime dependency** (the optional feature crates `jiff`,
`encoding_rs`, `fancy-regex`, `regex-syntax` stay behind their flags). Two hash functions that used to
come from crates are now in-house, plus one place where std's default hasher is enough.

| Use | Before | Now |
| --- | --- | --- |
| `Array` key hashing (`value::ordmap`) | `foldhash::fast::FixedState` | `hash::FoldState` (`hash/fold.rs`, about 200 lines, safe Rust) |
| `__string_template__<hash>` name (`runtime/api.rs`) and `EmbeddedLoader::cache_key` | `xxhash_rust::xxh3` | `hash::xxh3::{xxh3_64, xxh3_128}` (`hash/xxh3/`, scalar, safe Rust) |
| Native lookup tables (`runtime/natives.rs`) | `foldhash` | `std::collections::HashMap` default hasher (the tables are looked up by name, never iterated, and are not hot) |

## `FoldState`

A folded-multiply hasher: the structure (128-bit sponge for integer writes, one 64x64 -> 128 multiply
whose halves are xored, a length-dependent short path, two lanes for inputs above 16 bytes) is derived from
`foldhash` (Zlib), the code is not byte-compatible with it. Differences:

- Zero-sized state (no seed field), so `Array` shrinks from 72 to 64 bytes. Fixed constants (digits of pi).
  Not DoS-resistant, like the fixed-seed `foldhash` it replaces.
- Two multiply flavours selected by `cfg` exactly like `foldhash` decides: the wide `u128` product where a
  128-bit multiply is cheap (64-bit targets, wasm with `wide-arithmetic`), and a four-product 32-bit
  approximation elsewhere (`wasm32`). Both are unit-tested on every host (`Build<const W: bool>`).
- The multiplier derived from the integer sponge is forced odd. Without it a run of 2000 consecutive negative
  integers had a mean probe length of 2.9 against 1.4 for SipHash (the even multiplier loses entropy in the
  low product bits, which the ordered map's table index uses). This was found by the distribution probe
  below, not by tuning to a benchmark size.
- FxHash and FNV were evaluated and rejected: Fx degenerates on strided integer keys (step 4096: mean probe
  length 1000 at 2000 keys), FNV is byte-at-a-time.

The table in `value::ordmap` indexes with `hash as usize & mask` and probes linearly, so low-bit quality
matters. `hash/fold_probe_tests.rs` simulates that table (load factor 0.7) for seven key families (short and
long strings, sequential, step-4096, step-64k and negative integers, mixed) at 200, 2000 and 20000 keys and
requires a mean probe length of at most 2x std's SipHash on the same keys and never above 10. At the time of
writing every cell is within 16 % of the SipHash figure or better (worst: long strings at 200 keys,
1.50 vs 1.31; the integer families are clearly better than SipHash).

## `xxh3`

A scalar port of XXH3 (64 and 128 bit, seed 0, default 192-byte secret, one-shot) following the xxHash
reference algorithm (BSD-2-Clause) and cross-checked against `xxhash-rust` 0.8.21 (BSL-1.0). It only has to
equal PHP's `xxh128`, because the hash is part of the visible template name (`createTemplate` and the
embedded cache key; the naming scheme is unchanged). `hash/xxh3/tests.rs` holds 37 literal vectors
(lengths 0 to 5000 including 16/17, 128/129, 240/241, 1024/1025 and multi-block inputs), the fixture
`template_from_string_error.test` (`85e7b092afbbcd36f11981c2ef8f1569`) and `{{ 1 + 1 }}`
(`7315828a695cbbeefbadfe3910c8012d`). No dev-dependency is needed; to regenerate vectors temporarily add
`xxhash-rust` with feature `xxh3` and print `xxh3_64`/`xxh3_128` of the pattern `byte[i] = (i * 7 + 3) as u8`.

## Licences

Recorded in `THIRD_PARTY_NOTICES.md`: Zlib (foldhash), BSD-2-Clause (xxHash), BSL-1.0 (xxhash-rust).

## Performance gate (thresholds fixed before measuring)

Run by the coordinator on idle cores, not by the author. Baseline is the parent commit of this branch
(`4d850a8`, `foldhash` + `xxhash-rust`), candidate is the branch tip. Both `rust-bench` binaries are built
with `cd bench/rust-bench && cargo build --release` in the respective checkout. The driver is
`bench/hash-gate.py`:

```sh
python3 bench/hash-gate.py --base /path/base/rust-bench --cand /path/cand/rust-bench --cpu 2
```

It pins to one core with `taskset`, runs the binaries interleaved (base, base again as the A/A noise
measure, candidate) for 5 rounds and takes the median of the 5 medians per cell.

1. **Micro cells** (`rust-bench map`, ops `hit miss build push iterate clone` at sizes 4, 16, 200, 2000;
   ns per element = `median_ns / ops_per_sample`): candidate <= baseline x 1.05, or within the measured A/A
   noise of that cell if that is larger. Integer-key and long-key cells (the prototype's `int-hit`,
   `int-miss`, `long-hit`) are not in this repository's `map` mode and are covered by the probe test.
2. **No cell above baseline x 1.10**, unless the probe statistics for that key family explain it (then the
   explanation goes into the report; it is not waved through).
3. **End to end** (`rust-bench bench --mode warm` on `examples/complex-layout`, small/medium/large with
   3000/600/80 iterations, median of 5 interleaved rounds): candidate <= baseline x 1.03 for each size.
4. **Wasm**: `tools/wasm-build.sh default minimal` then `tools/wasm-size-check.sh`; the candidate artifacts
   are not larger than the baseline (gzip -9 and raw).

Not part of the timing gate and already checked: bit-exactness of xxh3 (unit tests), probe statistics
(unit test), conformance 483/483.

### Size measurements already taken (baseline vs candidate, same toolchain)

| Variant | Baseline raw / gzip | Candidate raw / gzip |
| --- | --- | --- |
| default | 740068 / 326160 | 736867 / 325291 |
| minimal | 633862 / 271082 | 630692 / 269935 |
