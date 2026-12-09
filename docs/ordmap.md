# `value::ordmap`: the in-house ordered map

`Array` (PHP `array`) stores its entries in `OrdMap<Value, FoldState>` (`crates/twig/src/value/ordmap/`): an
insertion-ordered `Vec` of entries plus a `u32` open-addressing index table, safe Rust, no `unsafe`. It replaces the
`indexmap` crate (and its dependencies `hashbrown`, `equivalent`). Large-size speed, memory and wasm size effects are
**not re-measured** (section 5).

| Item | Value |
|---|---|
| Hasher | in-house `hash::FoldState` (zero-sized, safe Rust; formerly `foldhash`); `xxhash-rust` also replaced by in-house XXH3: the core crate has no third-party runtime dependency, only optional feature crates. See [hashing.md](hashing.md) |
| Conformance | 483/483 |
| Public API | `OrdMap` is `pub(crate)`; `Array::iter`/`keys`/`values` return `impl Iterator` (old signatures returned `impl DoubleEndedIterator`/`impl Iterator`, unchanged); no `indexmap` type leaked from any crate (`grep` over `crates/*`, `bench/`, `examples/`: only `array.rs` and `key.rs` used it); named iterator types in `iter.rs` are crate-private in practice |
| Capacity limit | at most `u32::MAX - 1` entries; a new key beyond that is dropped (unreachable: more than 150 GB of entries) |

## 1. Layout

```mermaid
flowchart LR
    subgraph tbl ["table: u32 slots (power of two), EMPTY = u32::MAX"]
        S0["slot 0: EMPTY"]
        S1["slot 1: 0"]
        S2["slot 2: 2"]
        S3["slot 3: 1"]
    end
    subgraph ent ["entries: insertion order"]
        E0["0: hash, key a, value"]
        E1["1: hash, key b, value"]
        E2["2: hash, key c, value"]
    end
    S1 --> E0
    S3 --> E1
    S2 --> E2
```

Illustrative content (3 entries, 4 slots). Lookup: slot = `hash & mask`, linear probe; compare stored 64-bit hash first, then the key.

## 2. Design

| Decision | Detail |
|---|---|
| `entries: Vec<Entry { hash: u64, key: Key, value: V }>` | insertion order; all ordered operations (`iter`, `get_index`, `first`, `last`, `truncate`, `retain`) work on this vector directly |
| `table: Vec<u32>` (`table.rs`) | open addressing, linear probing, power-of-two slot count, `EMPTY = u32::MAX`; a slot holds an entry index, starting at `hash & mask`; load factor at most 0.7 (4 slots hold 2 entries, the 3rd triggers a doubling); no allocation for an empty map |
| Hash stored in the entry | growth and removal never rehash a key (string keys are not re-read); lookup compares the 64-bit hash first, then the key |
| No tombstones | `shift_remove`: backward-shift deletion of the slot, decrement every table index greater than the removed position, remove the entry from the vector (O(n), like `indexmap`). `truncate` and `retain` rebuild the table from stored hashes (O(n), no key hashing) |
| `Clone` | clones the two vectors (`Vec<u32>` is a memcpy; entries clone their `Arc<str>` keys), no re-insert. The context `Array` is cloned on every render when globals are merged, so this matters |
| Borrowed lookup | private trait `Equivalent` (`fn equivalent(&self, &Key) -> bool`) for `Key` and `KeyRef` (`value/key.rs`); both hash identically (same bytes written to the hasher; asserted in unit tests), so `Array::get_str`/`insert_str`/`remove_str` do not allocate |

## 3. Why no `unsafe`

| Trade-off | Detail |
|---|---|
| Cost | `hashbrown` is fast through SIMD group probing and raw table memory; a safe `Vec<u32>` table needs a bounds-checked access per probe step and no SIMD |
| Why acceptable | typical PHP-array workload is small maps (template contexts, JSON objects); cost is dominated by hashing the key and one cache miss |
| Benefit | engine crate stays `unsafe`-free (convention: no panics, easy to audit); all indexing uses `get`/`get_mut`; no `unwrap`, `expect` or `panic` outside tests |
| Whether the speed is enough | decided by the gate (section 4) |

## 4. Tests and gate

| Test | What it covers |
|---|---|
| `tests.rs` | every operation; empty-map behaviour (no allocation); borrowed lookup; int/string key distinction; growth at the exact load-factor boundary; `with_capacity` (no growth); full collisions with a constant hasher (hash `0`, `u64::MAX` to force probe wrap-around, and `3`); clone independence; `Debug` format. A `check()` helper verifies after most steps that every entry is reachable through its stored hash, the table holds each index exactly once and the load factor holds |
| `tests_model.rs` (oracle) | `Vec<(Key, i64)>` with linear scans driven by a deterministic xorshift64* PRNG over random sequences (insert/replace, push, `shift_remove`, `retain`, `truncate`, `get_index`/`get_index_mut`, clone then mutate the original). After EVERY step compared: length, full iteration order, first/last, and per key `get`, `get_index_of`, borrowed lookup. Runs with the real hasher over several seeds and key-space sizes, with constant (colliding) hashers, and a 3000-step run over 700 keys. A mutation test (changed backward-shift condition) was confirmed to fail it |

The micro-benchmark uses only `Array`'s public API, so the same source builds against `main` (indexmap) and this branch:

```sh
cd bench/rust-bench && cargo build --release
./target/release/rust-bench map --size 200 --op hit --iters 60
```

| Gate item | Detail |
|---|---|
| Ops | `hit` (string-key lookups), `miss`, `push`, `iterate`, `clone`, `shift-remove` (clone, then remove every 4th key; subtract the `clone` figure), `build` (JSON-like `insert_str` into a fresh `Array`, no capacity hint) |
| Sizes | 4, 16, 200, 2000 |
| Record | usual JSON line plus `size`, `op`, `ops_per_sample`; ns per element = `median_ns / ops_per_sample` |
| Comparison | copy `src/mapbench.rs` and `src/main.rs` into a checkout of `main` (a worktree at the parent commit works); run both binaries alternately on an idle machine |
| End to end | existing `bench/run.sh` / `rust-bench bench --mode warm` on complex-layout |
| Features | `--features alloc-count` and `--features heap-track` still build (`map` runs under them; allocation counts printed only by the render modes) |
| Quick noisy run (busy shared machine) | no consistent winner: new faster on push, build, clone, small hits; slower on 2000-key hit/miss and `shift-remove` at 2000. **Not the gate** |

## 5. What is not measured

| Not measured | Note |
|---|---|
| Hit/miss at large sizes | the new layout has one more dependent load (table, then entry, then the key's `Arc<str>`); `hashbrown` also needs the entry load but not the extra table-width effects |
| End-to-end renders (cold, warm, parallel), wasm speed and size | hashbrown's 29 KB in [wasm-size.md](wasm-size.md) should disappear; not re-measured in isolation; total wasm size over all recent work is +0.9 KB gzip ([hashing.md](hashing.md)) |
| Memory | entries now carry an 8-byte hash and the table is a `u32` per slot at up to 2x entries; heap-track numbers were not re-collected |
| Adversarial keys (hash flooding) | `FoldState` has no seed (as the fixed-seed `foldhash` it replaced); linear probing degrades faster than `hashbrown` under heavy clustering |
| Miri / sanitizers | not needed (no `unsafe`), not run |
