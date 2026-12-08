# `value::ordmap`: the in-house ordered map

`Array` (PHP `array`) stores its entries in `OrdMap<Value, FoldState>` (`crates/twig/src/value/ordmap/`),
which replaces the `indexmap` crate (and its dependencies `hashbrown` and `equivalent`). The hasher is the
in-house `hash::FoldState` (zero-sized, safe Rust; formerly `foldhash`), and `xxhash-rust` is replaced by an
in-house XXH3 as well: the core crate has no third-party runtime dependency, only optional feature crates.
See `docs/hashing.md` for the hasher, the probe-length tests and the performance gate of that step.

## Design

- `entries: Vec<Entry { hash: u64, key: Key, value: V }>` in insertion order. All ordered operations
  (`iter`, `get_index`, `first`, `last`, `truncate`, `retain`) work on this vector directly.
- `table: Vec<u32>` (`table.rs`): open addressing, linear probing, power-of-two slot count, `EMPTY = u32::MAX`.
  A slot holds an entry index; the slot of a key starts at `hash & mask`. Load factor is at most 0.7
  (4 slots hold 2 entries, the 3rd triggers a doubling). No allocation for an empty map.
- The hash is stored in the entry, so growth and removal never rehash a key (string keys are not re-read).
  A lookup compares the stored 64-bit hash first and only then the key.
- No tombstones. `shift_remove` deletes the slot with backward-shift deletion, then decrements every table
  index greater than the removed position and removes the entry from the vector (O(n), like `indexmap`).
  `truncate` and `retain` rebuild the table from the stored hashes (O(n), no key hashing).
- `Clone` clones the two vectors (`Vec<u32>` is a memcpy; entries clone their `Arc<str>` keys), it does not
  re-insert. The context `Array` is cloned on every render when globals are merged, so this matters.
- Borrowed lookup: a private trait `Equivalent` (`fn equivalent(&self, &Key) -> bool`) implemented for `Key` and
  for `KeyRef` (`value/key.rs`). `Key` and `KeyRef` hash identically (same bytes written to the hasher), which is
  asserted in the unit tests. `Array::get_str`/`insert_str`/`remove_str` therefore do not allocate.
- Public API: `OrdMap` is `pub(crate)`. `Array::iter`/`keys`/`values` return `impl Iterator` (the old signatures
  returned `impl DoubleEndedIterator`/`impl Iterator`, unchanged), so no `indexmap` type leaked from any
  crate (`grep` over `crates/*`, `bench/`, `examples/`: only `array.rs` and `key.rs` used it). The named iterator
  types in `iter.rs` are crate-private in practice.
- The map holds at most `u32::MAX - 1` entries; a new key beyond that is dropped (unreachable: that is more than
  150 GB of entries).

## Why no `unsafe`

`hashbrown` is fast because of SIMD group probing and raw table memory. A safe `Vec<u32>` table needs a bounds
checked access per probe step and no SIMD, but the typical PHP-array workload is small maps (template contexts, JSON
objects) where the cost is dominated by hashing the key and one cache miss. Safe Rust keeps the engine crate
`unsafe`-free (convention: no panics, easy to audit); whether the speed is enough is exactly what the gate below
decides. All indexing in the module uses `get`/`get_mut`, there is no `unwrap`, `expect` or `panic` outside tests.

## Tests

- `tests.rs`: every operation, empty-map behaviour (no allocation), borrowed lookup, int/string key distinction,
  growth at the exact load-factor boundary, `with_capacity` (no growth), full collisions with a constant hasher
  (hash `0`, `u64::MAX` to force probe wrap-around, and `3`), clone independence, `Debug` format. A `check()`
  helper verifies after most steps that every entry is reachable through its stored hash, the table holds each
  index exactly once and the load factor holds.
- `tests_model.rs`: the oracle test. A `Vec<(Key, i64)>` with linear scans is driven by a deterministic
  xorshift64* PRNG over random operation sequences (insert/replace, push, `shift_remove`, `retain`, `truncate`,
  `get_index`/`get_index_mut`, clone then mutate the original). After EVERY step the map and the oracle are compared:
  length, full iteration order, first/last, and for every key of the key space `get`, `get_index_of` and the
  borrowed lookup. It runs with the real hasher over several seeds and key-space sizes, with constant (colliding)
  hashers, and with a 3000-step run over 700 keys. A mutation test (changing the backward-shift condition) was
  confirmed to fail it.
- Conformance stays at 483/483.

## Running the gate

The micro-benchmark uses only `Array`'s public API, so the same source builds against `main` (indexmap) and
this branch:

```sh
cd bench/rust-bench && cargo build --release
./target/release/rust-bench map --size 200 --op hit --iters 60
```

Ops: `hit` (string-key lookups), `miss`, `push`, `iterate`, `clone`, `shift-remove` (clone, then remove every
4th key; subtract the `clone` figure), `build` (JSON-like `insert_str` into a fresh `Array`, no capacity hint).
Sizes of interest: 4, 16, 200, 2000. The record is the usual JSON line plus `size`, `op`, `ops_per_sample`; ns per
element is `median_ns / ops_per_sample`. To compare, copy `src/mapbench.rs` and `src/main.rs` into a checkout of
`main` (a worktree at the parent commit works) and run both binaries alternately on an idle machine. The end-to-end
check is the existing `bench/run.sh` / `rust-bench bench --mode warm` on the complex-layout example.
`--features alloc-count` and `--features heap-track` still build (`map` runs under them too, allocation counts
are printed only by the render modes).

A quick, noisy run on a busy shared machine showed no consistent winner (new faster on push, build, clone,
small hits; slower on 2000-key hit/miss and `shift-remove` at 2000). It is not the gate.

## What is not measured

- Hit/miss at large sizes: the new layout has one more dependent load (table, then entry, then the key's
  `Arc<str>`); `hashbrown` also needs the entry load but not the extra table-width effects.
- End-to-end renders (cold, warm, parallel) and wasm speed and size (hashbrown's 29 KB in
  `docs/wasm-size.md` should disappear; not re-measured in isolation: total wasm size over all recent work is +0.9 KB gzip, see `docs/hashing.md`).
- Memory: entries now carry an 8-byte hash and the table is a `u32` per slot at up to 2x entries; heap-track
  numbers for the example were not re-collected.
- Behaviour under adversarial keys (hash flooding): `FoldState` has no seed (as the fixed-seed `foldhash` it replaced); linear probing
  degrades faster than `hashbrown` under heavy clustering.
- Miri / sanitizers are not needed (no `unsafe`) and were not run.
