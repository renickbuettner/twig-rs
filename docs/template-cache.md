# Template cache limit

`Environment` caches every compiled template by name. The cache is unbounded by default; set
`template_cache_limit` to bound it. The limit is approximate (estimated costs, templates in flight
outlive eviction).

| Question | Answer |
|---|---|
| Why a limit? | `create_template` names a template after the hash of its code, so every distinct string is a new entry forever (a leak). A fixed set of files needs no limit. |
| What is limited? | Estimated heap bytes of cached templates (`CacheStats::approx_bytes`). |
| How big? | About 60 to 80 times the source size, up to about 120x for expression-dense code (see [Tuning](#tuning)). |
| What does it cost? | Nothing measurable when lookups are rare, +32 % on the `inc` benchmark (see [Cost](#cost)); 17x slower if the limit is below the working set. |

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

| Setting | Behaviour |
|---|---|
| `None` | The original `Mutex<HashMap>` code path, byte for byte. Nothing is counted; `cache_stats()` still reports `entries` and `approx_bytes` (computed on demand). |
| `Some(limit)` | Cached templates are charged an estimated heap cost. When an insert would exceed the budget, entries are evicted until it fits. |
| One template larger than the whole budget | Compiled and returned, never cached. |
| Concurrent first loads of one name | Compile once (single-flight). Compile errors are neither shared nor cached: waiters of a failed compile retry on their own. |

### Why the limit is approximate

| # | Reason | Effect |
|---|---|---|
| 1 | Costs are estimates (see [Calibration](#calibration)) | Estimate / measured is 0.84x to 1.02x in the calibration runs |
| 2 | The cache drops only its own `Arc`; a template used by a running render, held in a `TemplateRef` or stored as a template value in a context stays alive | Memory exceeds the budget by the templates in flight |
| 3 | Lazily built per-node data created by the first render (about +10-20 % of the parsed size) is not charged | Budget is low by that share |
| 4 | Allocator overhead and fragmentation are not counted | Budget RSS at roughly 1.2-1.5x the limit |

### References between templates

Parents, imports, includes and embeds are looked up **by name at render time**
(`Interp::load_for` -> `Environment::load_template`); a cached template holds no `Arc` to its parent.
The only owned references are the embedded templates of a root template (they live in the root's
table and are charged to the root). Evicting a parent between or during renders is safe: the running
render keeps its own `Arc`, the next lookup recompiles (tested in `env/cache/tests.rs`).

## Lookup flow

```mermaid
flowchart TD
  A["load_template name"] --> B{"entry in cache?"}
  B -->|hit| C{"auto_reload and loader says stale?"}
  C -->|no| D["return the Arc; set referenced flag if not set"]
  C -->|yes| E["remove that entry; count a miss"]
  B -->|miss| F["single-flight: one leader compiles"]
  E --> F
  F --> G{"cost above whole budget?"}
  G -->|yes| H["return, do not cache"]
  G -->|no| I["evict until it fits; insert"]
```

### Concurrent first load (stampede)

```mermaid
sequenceDiagram
  participant A as Thread A
  participant C as Cache
  participant B as Thread B
  A->>C: lookup p.twig, miss
  A->>C: register in-flight cell, A is leader
  B->>C: lookup p.twig, miss
  C-->>B: in-flight cell found, B waits
  A->>A: compile outside the map lock
  A->>C: insert, then leave the in-flight table
  C-->>B: same compiled template
```

### Life of an entry

```mermaid
stateDiagram-v2
  [*] --> Compiling: miss
  Compiling --> Cached: fits the budget
  Compiling --> Uncached: cost above whole budget
  Cached --> Cached: hit sets referenced flag
  Cached --> Compiling: stale hit with auto_reload
  Cached --> Evicted: clock hand finds flag unset
  Cached --> Evicted: clear_cache
  Evicted --> [*]
  Uncached --> [*]
```

## Design

`env/cache/`, std only, no dependency.

| Part | What | Why | Number |
|---|---|---|---|
| Lookup under a read lock | Map and clock ring live in one `RwLock`; hits take only the read lock; writers (insert, evict) are the miss path | Threads sharing an `Environment` do not serialise on the cache (the `Mutex` was a known cost, see [parallelism.md](parallelism.md)) | `inc` +32 % ([Cost](#cost)) |
| No write per hit | CLOCK / second chance: a hit sets `referenced` only if it is not set yet (a load first, a store at most once per clock sweep); the hand clears flags and evicts the first unreferenced entry | True LRU needs a write lock or a per-hit atomic RMW on a shared cache line, which is the contention to avoid | hot entry is read-only |
| Striped counters | `hits` is striped over 16 cache lines (thread -> stripe); `misses` and `evictions` are written only on the locked miss path; all counters are relaxed atomics; `cache_stats()` takes the read lock briefly for `entries`/`bytes`, no lock for counters | Statistics do not bounce one line between cores | 16 stripes |
| Single-flight | A miss registers a per-key `Arc<OnceLock<..>>`; the leader compiles outside the map lock, others block on the cell. The key leaves the in-flight table only after the leader inserted, and a second lookup happens under the in-flight lock | A finished compile is never repeated | 1 compile per name |
| Cost model | `Template::heap_bytes()` walks the node tree summing `size_of` of every node slot and attribute plus string capacities; adds source (code, name, path), names, deprecations and embedded templates; +1/8 for spare `Vec` capacity; plus 128 B per entry for map and slab slots. Resolved filters/functions/tests are `Arc`s shared with the registry and cost nothing | Predictable, no allocator hook | 128 B per entry |

## `auto_reload` in the cache

| Aspect | Behaviour |
|---|---|
| Validation | A hit is validated with `Loader::is_fresh(name, loaded_at)` |
| Where the load time lives | In the cache entry itself, so it disappears with the entry (eviction, `clear_cache`); no side table can grow |
| Stale hit | Removes exactly that entry (only if it is still the same `Arc`, so a newer entry loaded by another thread is kept), then goes through single-flight: concurrent readers of a changed file recompile it once |
| Statistics | A stale hit counts as a miss, not an eviction |

Option details and the `FilesystemLoader` rules are in [loaders.md](loaders.md#auto_reload).

## Calibration

`crates/twig/tests/cache_calibration.rs` (own test binary, counting `#[global_allocator]`) parses
template sets into a cache and compares `CacheStats::approx_bytes` with the live heap delta. Release
build; asserted tolerance 0.6x..1.6x for parsed, 0.4x..1.6x after one render.

| Set | Source | Measured heap | Estimate | Estimate / measured |
|---|---|---|---|---|
| complex-layout (13 templates) | 10.3 KB | 799 KB | 814 KB | 1.02 |
| text-heavy (20 x 27 KB, 8000 print nodes) | 548 KB | 23.3 MB | 21.6 MB | 0.93 |
| expression-heavy (20 x 18 KB) | 360 KB | 45.3 MB | 44.6 MB | 0.99 |
| text-heavy, after one render | 548 KB | 25.8 MB | 21.6 MB | 0.84 |
| expression-heavy, after one render | 360 KB | 52.0 MB | 44.6 MB | 0.86 |

The heap is 40-125x the source size and depends strongly on the template shape, which is why a
`source.len() * k` estimate was rejected. `bench/rust-bench mem` reports ~213 KB
(`heap_templates_loaded`) for the entry template alone and ~829 KB retained after rendering the page
that pulls in all 13 templates; this agrees with the 799 KB here.

## Tuning

Typical cost is 60 KB per template of ~800 bytes of source with mixed markup (complex-layout), and
up to 1-2 KB heap per tag/expression-dense source line. Rule of thumb: **about 60-80 times the
source size**, up to ~120x for expression-dense code.

| Limit | Templates of ~1 KB source (~70 KB) | of ~10 KB source (~0.7 MB) |
|---|---|---|
| 64 MiB | ~900 | ~90 |
| 128 MiB | ~1 800 | ~180 |
| 256 MiB | ~3 600 | ~360 |

| Symptom | Meaning | Action |
|---|---|---|
| `evictions` near 0 in steady state | Limit is above the working set | Keep; string templates churn in the remainder |
| `evictions` grows steadily while `hits` is low | Constant recompiling | Raise the limit, or stop using `create_template` for hot strings |
| RSS above the limit | In-flight renders and untracked memory (rows 2 to 4 above) | Add the render-time memory of in-flight requests on top |

## Cost

`bench/micro.sh`-style runs: shared `Environment`, 8 threads on P-cores 0,2,...,14, renders/s, median
of 5 x 2.5 s. `TWIG_CACHE_LIMIT_BYTES` in `rust-bench` sets the limit. The `inc` template does one
cache lookup per article, `loop` and `macro` one per render. `main` is the pre-change binary (two
interleaved runs); `None` equals it within noise of about +-5 %.

| Template | main | limit `None` | 256 MiB | 7 000 B (one template fits) | 1 000 B (nothing fits) |
|---|---|---|---|---|---|
| loop | 31 450 / 30 774 | 33 369 | 31 570 | 30 396 | 30 073 |
| macro | 17 720 / 18 210 | 18 955 | 18 997 | 21 200 | 21 912 |
| inc | 15 402 / 16 655 | 16 317 | 21 592 | 16 756 | 954 |

Re-run after merging `names-loader` and `embed` (main fe07ff9 vs this branch, limit `None`,
interleaved, 5 repeats, medians), renders/s:

| Template | Shared env, main | Shared env, this branch | Own env (two values as first reported) |
|---|---|---|---|
| loop | 31 953 | 34 543 | 45.1k / 45.5k |
| macro | 19 032 | 19 015 | 54.7k / 55.9k |
| inc | 16 735 | 17 110 | 76.9k / 77.2k |

No regression.

| Finding | Number |
|---|---|
| Limit large enough for everything | Nothing measurable where lookups are rare; `inc` +32 % (read lock instead of a mutex) |
| Budget smaller than any template (`inc`) | `p.twig` recompiled on every include: 17x slower |
| Budget for one of the two templates (`inc`) | Unlimited speed, because the include template is a cheap compile |
| `macro` / `loop` differences between columns | Run-to-run noise; no mechanism by which a smaller limit speeds them up |

Size the limit to the working set rather than relying on eviction for hot paths.
