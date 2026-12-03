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

Run by the coordinator on idle cores, not by the author. Baseline is the commit the branch is rebased onto
(main `b6ebf5c`, `foldhash` + `xxhash-rust`), candidate is the branch tip. Both `rust-bench` binaries are built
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

### Results (idle-ish core 2, `bench/hash-gate.py`, thresholds unchanged)

Baseline `b6ebf5c` (main), candidate `hashing` rebased onto it, both built with the same `rust-bench`
features and profile. A/A noise was at most 0.9 % on the micro cells except `iterate` (up to 5 %).

| Cell | Base | Cand | Delta |
| --- | --- | --- | --- |
| hit 4/16/200/2000 | 9.48 / 9.41 / 10.68 / 13.56 | 9.24 / 9.41 / 10.05 / 12.82 | -2.5 / 0.0 / -5.9 / -5.5 % |
| miss 4/16/200/2000 | 7.58 / 7.71 / 7.54 / 12.60 | 8.14 / 7.84 / 7.34 / 12.05 | **+7.5** / +1.7 / -2.6 / -4.4 % |
| build 4/16/200/2000 | 45.88 / 46.17 / 56.22 / 59.84 | 44.96 / 47.44 / 55.46 / 59.49 | -2.0 / +2.8 / -1.4 / -0.6 % |
| push 4/16/200/2000 | 26.83 / 22.09 / 25.96 / 23.42 | 27.86 / 21.60 / 25.20 / 22.73 | +3.8 / -2.2 / -2.9 / -3.0 % |
| iterate 4/16/200/2000 | 1.18 / 0.66 / 0.68 / 0.68 | 1.15 / 0.68 / 0.67 / 0.65 | -2.3 / +2.2 / -1.1 / -5.5 % |
| clone 4/16/200/2000 | 17.94 / 14.67 / 14.32 / 14.25 | 18.16 / 14.64 / 14.21 / 14.27 | +1.2 / -0.3 / -0.8 / +0.1 % |
| e2e warm small/medium/large (ms) | 0.3736 / 3.0410 / 26.581 | 0.3713 / 3.0685 / 26.616 | -0.6 / +0.9 / +0.1 % |

Outcome: **one cell misses the +5 % rule: `miss` at size 4 (+7.5 %, below the +10 % hard limit).** It is not
hashing cost (`hit` at size 4 is faster) but the probe statistics of that single 4-key set: the benchmark looks
up `miss0..miss3` in a table of 8 slots holding `key0..key3`. Simulated with both hashers, the mean probes of
an unsuccessful lookup are 2.5 for `FoldState` and 1.25 for `foldhash`; 2.5 is exactly the textbook value for
a random hash at load 0.5 (`(1 + 1/(1-a)^2)/2`), `foldhash` is lucky on this key set. At 16 keys the numbers are
3.06 vs 2.13 (+1.7 % measured), at 200 and 2000 keys they agree (1.91 vs 1.84 and 2.36 vs 2.32). No constant
was changed to fit this cell; the gate text above is unchanged.

An earlier run reported push +16 % to +62 %. That was a baseline mismatch, not the hasher: the candidate
branch was still based on a commit before main made `encoding` and `pcre-fancy` opt-in, so the two
`rust-bench` binaries differed in features and code layout. The pre-hash commit `4d850a8` built the same way
showed the same slowdown against main, and an identity hash for integer keys did not remove it. After rebasing
onto main the push cells are -3 % to +4 %. Always build base and candidate from the same ancestry.

### Size measurements (baseline `b6ebf5c` vs candidate, same toolchain)

**Withdrawn (2026-12-09):** the table that stood here (default 740532 -> 737317, minimal 634334 -> 631142 bytes) was
measured on wasm builds that trapped on every template load (`SystemTime::now()` in the template cache, fixed in the
commit "fix(wasm): no system clock on wasm32"); the optimiser had removed the render path behind the panic, so those
sizes were too small and the "smaller" claim is void. Real sizes after the fix, measured with
`tools/wasm-build.sh` and `tools/wasm-size-check.sh`: default 748668 raw / 330791 gzip, minimal 642374 / 275564,
full 1163023 / 537747, against 748243 / 329883 and 642273 / 274935 recorded in `docs/wasm-size.md` before the
cache, loader, derive, ordmap and hashing work. That is +0.9 KB gzip for default and +0.6 KB for minimal in total,
not attributable to a single change. The size rule of the gate ("not larger than baseline") was therefore not
verified for the hashing change alone; the budget ceilings still hold.

## Owner decision on the miss-4 outlier

An independent re-run by the coordinator (base `b6ebf5c`, candidate built from the rebased branch, core 2, A/A <= 0.2 %) reproduced one failing cell: `miss` at size 4, +7.6 % against the +5 % rule. The owner accepted it as a documented exception: it is probe luck on a 4-key set (see above), `hit` is faster, 200/2000 entries are equal, end to end is -0.5/+0.8/+0.5 %, and the wasm artifacts are smaller. The thresholds were not changed.
