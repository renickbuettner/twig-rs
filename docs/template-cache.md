# Template cache limit

`Environment` caches every compiled template by name. By default that cache is unbounded: fine for
a fixed set of template files, a memory leak for `create_template` with many distinct strings
(the name embeds the hash of the code, so each distinct string is a new entry forever).

```rust
use twig_rs::env::{CacheLimit, EnvironmentOptions};
let env = twig_rs::Environment::with_options(EnvironmentOptions {
    template_cache_limit: Some(CacheLimit::mib(128)), // None (default) = unlimited
    ..Default::default()
});
let stats = env.cache_stats(); // entries, approx_bytes, hits, misses, evictions
env.clear_cache();             // drops everything (also resets the counters' entries/bytes)
```

## Semantics

- `None`: the original `Mutex<HashMap>` code path, byte for byte. Nothing is counted;
  `cache_stats()` still reports `entries` and `approx_bytes` (computed on demand).
- `Some(limit)`: cached templates are charged an estimated heap cost; when an insert would exceed
  the budget, entries are evicted until it fits. A template whose cost alone exceeds the whole
  budget is compiled and returned but never cached.
- **The limit is approximate.** (1) Costs are estimates (below). (2) The cache only drops its own
  `Arc`; a template still used by a running render (or held in a `TemplateRef`, or as a template
  value in a context) stays alive until that finishes, so memory temporarily exceeds the budget
  by the templates in flight. (3) Lazily built per-node data created by the first render (about
  +10-20 % of the parsed size, see the table) is not charged. (4) Allocator overhead and
  fragmentation are not counted; budget RSS at roughly 1.2-1.5x the limit.
- Parents, imports, includes and embeds are looked up **by name at render time**
  (`Interp::load_for` -> `Environment::load_template`); a cached template holds no `Arc` to its
  parent. The only owned references are the embedded templates of a root template (they live in the
  root's table and are charged to the root). Evicting a parent between or during renders is safe:
  the running render keeps its own `Arc`, the next lookup recompiles (tested in
  `env/cache/tests.rs`).
- Concurrent first loads of one name compile once (single-flight). Compile errors are neither
  shared nor cached: waiters of a failed compile retry on their own.

## Design

`env/cache/` (std only, no dependency):

- **Lookup under a read lock.** The map and the clock ring live in one `RwLock`; hits only take the
  read lock, so threads sharing an `Environment` do not serialise on the cache (the `Mutex` was a
  known cost, see `docs/parallelism.md`). Writers (insert, evict) are the miss path.
- **No write per hit.** Eviction is CLOCK / second chance: each entry has a `referenced` flag; a
  hit sets it *only if it is not set yet* (a load first, a store at most once per clock sweep), so
  a hot entry is read-only. The clock hand clears flags and evicts the first unreferenced entry.
  Moving entries on every hit (true LRU) would need a write lock or a per-hit atomic RMW on a
  shared cache line, which is exactly the contention to avoid.
- **Striped counters.** `hits` is a counter striped over 16 cache lines (thread -> stripe), so the
  statistics do not bounce one line between cores. `misses` and `evictions` are only written on
  the (already locked, expensive) miss path. All counters are relaxed atomics; `cache_stats()`
  takes the read lock briefly for `entries`/`bytes` and no lock for the counters.
- **Single-flight.** A miss registers a per-key `Arc<OnceLock<..>>`; the leader compiles *outside*
  the map lock, others block on the cell. The key leaves the in-flight table only after the leader
  inserted, and a second lookup happens under the in-flight lock, so a finished compile is never
  repeated.
- **Cost model.** `Template::heap_bytes()` walks the node tree summing `size_of` of every node
  slot and attribute plus string capacities, adds the source (code, name, path), names,
  deprecations and embedded templates, +1/8 for spare `Vec` capacity, plus 128 B per entry for
  the map and slab slots. Resolved filters/functions/tests are `Arc`s shared with the registry
  and cost nothing.

## `auto_reload`

With `auto_reload` a hit is validated with `Loader::is_fresh(name, loaded_at)`. The load time is
stored in the cache entry itself, so it disappears with the entry (eviction, `clear_cache`)
and no side table can grow. A stale hit removes exactly that entry (only if it is still the same
`Arc`, so a newer entry loaded by another thread is kept) and goes through the single-flight path:
concurrent readers of a changed file recompile it once. A stale hit counts as a miss, not an
eviction.

## Calibration

`crates/twig/tests/cache_calibration.rs` (own test binary, counting `#[global_allocator]`) parses
template sets into a cache and compares `CacheStats::approx_bytes` with the live heap delta
(release build, tolerance asserted 0.6x..1.6x for parsed, 0.4x..1.6x after one render):

| Set | Source | Measured heap | Estimate | Estimate / measured |
|---|---|---|---|---|
| complex-layout (13 templates) | 10.3 KB | 799 KB | 814 KB | 1.02 |
| text-heavy (20 x 27 KB, 8000 print nodes) | 548 KB | 23.3 MB | 21.6 MB | 0.93 |
| expression-heavy (20 x 18 KB) | 360 KB | 45.3 MB | 44.6 MB | 0.99 |
| text-heavy, after one render | 548 KB | 25.8 MB | 21.6 MB | 0.84 |
| expression-heavy, after one render | 360 KB | 52.0 MB | 44.6 MB | 0.86 |

The heap is 40-125x the source size and depends strongly on the template shape, which is why a
`source.len() * k` estimate was rejected. (`bench/rust-bench mem` reports ~213 KB (`heap_templates_loaded`) for the entry
template alone and ~829 KB retained after rendering the page that pulls in all 13 templates; this
agrees with the 799 KB here.)

## Tuning

Typical cost is 60 KB per template of ~800 bytes of source with mixed markup (complex-layout), and
up to 1-2 KB heap per tag/expression-dense source line. Rule of thumb: **about 60-80 times the
source size**, up to ~120x for expression-dense code.

| Limit | Templates of ~1 KB source (~70 KB) | of ~10 KB source (~0.7 MB) |
|---|---|---|
| 64 MiB | ~900 | ~90 |
| 128 MiB | ~1 800 | ~180 |
| 256 MiB | ~3 600 | ~360 |

Pick the limit above the working set of your file templates (check `cache_stats().evictions`
stays near 0 in steady state), and let string templates churn in the remainder. If `evictions` grows
steadily while `hits` is low you are recompiling constantly: raise the limit or stop using
`create_template` for hot strings. Remember the render-time memory of in-flight requests on top.

## Cost

`bench/micro.sh`-style runs, shared `Environment`, 8 threads on P-cores 0,2,...,14, renders/s,
median of 5 x 2.5 s (`TWIG_CACHE_LIMIT_BYTES` in `rust-bench` sets the limit; the `inc` template
does one cache lookup per article, `loop` and `macro` one per render):

| Template | main | limit `None` | 256 MiB | 7 000 B (one template fits) | 1 000 B (nothing fits) |
|---|---|---|---|---|---|
| loop | 31 450 / 30 774 | 33 369 | 31 570 | 30 396 | 30 073 |
| macro | 17 720 / 18 210 | 18 955 | 18 997 | 21 200 | 21 912 |
| inc | 15 402 / 16 655 | 16 317 | 21 592 | 16 756 | 954 |

Re-run after merging `names-loader` and `embed` (main fe07ff9 vs this branch, limit `None`, interleaved, 5 repeats, medians): loop 31 953 vs 34 543, macro 19 032 vs 19 015, inc 16 735 vs 17 110 renders/s (shared-env), i.e. no regression; own-env 45.1k/45.5k, 54.7k/55.9k, 76.9k/77.2k.

(`main` below is the pre-change binary, two interleaved runs; `None` equals it within noise of about
+-5 %.) A limit large enough for everything costs nothing measurable where lookups are rare and is
a clear win where they are frequent (`inc` +32 %: read lock instead of a mutex). Eviction churn
only hurts when the budget is below the working set: `inc` with a budget smaller than any template
recompiles `p.twig` on every include (17x slower); with a budget for one of the two templates it
runs at the unlimited speed because the include template is a cheap compile. Size the limit to the
working set rather than relying on eviction for hot paths. (The `macro`/`loop` differences between
columns are run-to-run noise; there is no mechanism by which a smaller limit speeds them up.)
