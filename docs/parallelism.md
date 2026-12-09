# Parallel rendering: options and measurements

Request-level parallelism works today and scales near-linearly to 8 P-cores (shared `Environment` 79 to 90 %, one per
thread 99 to 100 % of the hardware ceiling). Splitting one page over threads is only an emulated upper bound (about
2.4x at 8 threads); it is not in the engine and the go/no-go is the owner's decision.

| Setup | Value |
|---|---|
| Machine | Intel i7-14700: 8 P-cores with SMT = cpus 0-15, 12 E-cores = cpus 16-27; Linux; shared (load 1-3 from unrelated processes) |
| Method | runs strictly serial, pinned with `taskset`, 3 repeats, 4 s window after 1 s warm-up; medians of 3 stable within about 1 % |
| Correctness | every thread's output hashed against a single-thread golden render: 0 mismatches in all runs |
| Raw data | `bench/results/parallel*.jsonl`, summary `bench/results/parallel.json` (`bench/parallel.sh`, `bench/aggregate-parallel.py`) |

## 1. Decision table

Status labels: **measured** = benchmarked; **emulated** = harness upper bound, not in the engine; **reasoned** = not measured.

| # | Option | Status | Result |
|---|---|---|---|
| 1 | One shared `Environment` for N threads (request-level) | **measured, works today** (`Environment` is `Send + Sync`, `tests/send_sync.rs`) | near-linear to 8 P-cores; at 8 threads 79 % (small), 83 % (medium), 90 % (large) of ceiling |
| 2 | Share-nothing: one `Environment` per thread | measured | equals the ceiling (99-100 %); costs one template cache per thread |
| 3 | mimalloc instead of system allocator | measured (bench binary only) | +6 % single-thread, same scaling ratio |
| 4 | Intra-render parallelism (split one page) | **emulated upper bound**: harness splits the two big loops over a rayon pool; cards output byte-compared, table not; purity check not costed; not implemented in the engine | about 2.4x at 8 threads, 2.9x at 28, medium and large (75 % of render time is splittable) |
| 5 | Parallel template preload (cold start) | measured | 3.4x at 8 threads for 13 templates; saves about 1.1 ms (1.51 -> 0.44 ms) |
| 6 | WASM: N `worker_threads`, one instance each | measured (Node 24) | linear to 8 workers; startup ~70-90 ms per pool, ~30 MB per worker |
| 7 | WASM: real threads (shared memory, atomics) | **reasoned only, not measured** | needs nightly + `build-std` + COOP/COEP headers; not worth it while option 6 scales |
| 8 | PHP Twig, N processes | context only: 2 repeats, mean-based, pinned by inherited affinity of the podman process (not verified inside the container) | 222 /s for 1 process, 1786 /s for 8 |

```mermaid
flowchart TD
    Q{"Need more CPUs?"} --> S["Servers: many requests"]
    Q --> L["One huge page"]
    Q --> C["Cold start"]
    Q --> W["Browser / Node wasm"]
    S --> E["Environment per thread (1-2): best throughput"]
    L --> I["Intra-render (4): opt-in, purity check, only if a use case appears"]
    C --> P["Environment::preload(names), optional rayon feature (5)"]
    W --> K["N worker_threads (6)"]
```

Recommendation:

| Case | Do | Why |
|---|---|---|
| Servers | request-level parallelism (1/2), no engine change | per-thread environments give best throughput; one shared environment costs 10-21 % at 8 threads (section 3) |
| Large loop-dominated pages | intra-render (4) opt-in, only if a use case appears | needs a purity analysis in the engine |
| Cold start | `Environment::preload(names)` behind an optional `rayon` feature | cheap to add |

## 2. Throughput (renders/s, medians)

Pages: small 10 KB data, medium 87 KB (3.3 ms/render), large 848 KB (29 ms/render). Ceiling = N independent
single-thread processes started together (hardware limit without shared state).

| threads (cpus) | medium shared env | medium env per thread | medium ceiling | large shared | large ceiling | small shared | small ceiling |
|---|---|---|---|---|---|---|---|
| 1 | 305 | 303 | 302 | 34 | 34 | 2545 | 2567 |
| 2 | 565 | 610 | 608 | 65 | 69 | 4607 | 5119 |
| 4 | 1062 | 1225 | 1219 | 125 | 136 | 8496 | 10244 |
| 8 (one per P-core) | 2026 | 2446 | 2443 | 241 | 267 | 16103 | 20506 |
| 16 (P-cores with SMT) | 2552 | 2853 | 2897 | 301 | 324 | 20752 | 23629 |
| 28 (+ E-cores) | 3820 | 4517 | 4535 | 447 | 501 | 31312 | 38488 |

| Reading | Number |
|---|---|
| 8 P-cores | 8.0x |
| SMT on top (16 threads) | +19 % |
| E-cores on top | about +55 % of the 16-thread number; "N times" is the wrong ideal beyond 8 threads |
| p99 vs p50, up to 16 threads | within 12 % (shared and per-thread) |
| p99 vs p50, 28 threads | 1.6x (shared) to 2.0x (per-thread), E-cores are slower |
| mimalloc, medium, env per thread (1/2/4/8/16/28 thr) | 322 / 646 / 1292 / 2580 / 3093 / 4636 (+6 %, same scaling) |
| mimalloc, medium, shared env | 324 / 595 / 1103 / 2079 / 2691 / 3908 |

## 3. Why sharing costs 10-21 %

Micro templates (`bench/micro/`, 8 P-core threads, 157 items, `bench/micro.sh`, 3 interleaved runs, medians, renders/s).
`shared` = one `Environment` and one context for all threads; `shared + own ctx` = shared environment, context per
thread; `per thread` = everything per thread. `branch` = `exp/rwlock-cache`.

| template | main: shared | main: shared + own ctx | main: per thread | branch: shared | branch: per thread |
|---|---|---|---|---|---|
| loop with 3 filters | 34.6k | 43.4k | 45.3k | 32.2k | 46.0k |
| macro call per item | 18.5k | 18.4k | 55.2k | 18.8k | 56.6k |
| `include` per item | 14.9k | 14.8k | 77.3k | 35.7k | 81.4k |

| What the data supports | Number |
|---|---|
| Shared context is **not** the cause for macro and include | shared vs shared + own ctx are equal |
| Loop template | shared context explains most of the gap (34.6k -> 43.4k); run-to-run spread about 20 % (28.9k-35.8k): read as "shared costs about 25 %" |
| Per-call shared-state cost | `include` and macros reach 19 % and 33 % of per-thread speed; full page 79-90 % (diluted) |
| Branch `exp/rwlock-cache` (pushed, **not merged**) | `RwLock` for `Environment.cache` and `merged_globals`, per-render memo of loaded templates and copy of merged globals. `include` 14.9k -> 35.7k /s; macro and loop unchanged; full page about +2 % (medium 2026 -> 2070 /s, small 16103 -> 16400 /s at 8 threads); single-thread speed and conformance (483/483) kept. `RwLock` alone: `include` 29k /s |
| **Hypothesis, not proven** (`perf` not permitted on this machine) | remaining macro gap = atomic refcount traffic on `Arc<Template>`/macro namespaces cloned per call (`Scope::new(.., tpl.clone())`). The loop template has neither macro nor include, so another shared structure is involved and was not identified. Fix = borrow templates in scopes instead of cloning `Arc`s: larger refactor, not attempted |

Practical consequence: environment per thread when throughput matters (costs a template cache per thread; 13 templates
parse in about 1.5 ms), otherwise a shared environment is fine.

## 4. Intra-render upper bound (emulated, not an engine feature)

The harness mirrors the page: card chunks for all non-archived articles (1579 on large, 157 on medium) and a table
chunk for the first 1000 of them, rendered as separate templates and split over K rayon workers. Estimate = serial page
- serial loop work + parallel loop work. Concatenated parallel card output is byte-identical to the serial card render in
every run; table chunks (one header each) were not compared; no purity check was costed: hence an upper bound.

| threads | medium page | large page |
|---|---|---|
| 2 | 1.30x | 1.37x |
| 4 | 1.88x | 1.79x |
| 8 | 2.44x | 2.31x |
| 16 | 2.57x | 2.65x |
| 28 | 2.83x | 2.91x |

| Limit | Detail |
|---|---|
| Splittable share | about 75 % of render time (cards and table); the other 25 % (filter/sort/map over the whole list, rest of the layout) is serial, so Amdahl caps the speedup at 4x |
| Purity needed | no writes to outer variables (they persist across iterations in Twig), no `random`/clock/deprecation-order dependence, no sandbox state, deterministic error order |
| Small pages | 0.4 ms: cannot pay for the dispatch |
| Decision pending (owner) | build in the engine (opt-in, purity check, serial fallback, whole conformance suite run with it forced on) or not; not prototyped |

## 5. Cold path

Parsing all 13 templates of the example: serial 1.51 ms; parallel (rayon, shared env):

| threads | 1 | 2 | 4 | 8 |
|---|---|---|---|---|
| ms | 1.54 | 0.95 | 0.60 | 0.44 |
| vs serial | 0.98x | 1.59x | 2.52x | 3.44x |

## 6. WASM

N `worker_threads`, each with its own default-variant instance (`packages/twig-wasm/bench/workers.mjs`):

| workers | small /s | medium /s | large /s | startup (ms) | RSS medium (MB) |
|---|---|---|---|---|---|
| 1 | 850 | 108 | 13 | 90 | 115 |
| 2 | 1740 | 221 | 25 | 93 | 140 |
| 4 | 3522 | 437 | 50 | 87 | 183 |
| 8 | 7159 | 881 | 100 | 92 | 314 |
| 16 | 8518 | 1026 | 112 | 141 | 404 |
| 28 | 13965 | 1690 | 188 | 179 | 808 |

Linear to 8 workers (97-100 % per worker), same SMT/E-core shape as native; single-instance wasm is 2.8x slower than
native. Real wasm threads were **not measured** (reasoned: needs a nightly toolchain with
`-C target-feature=+atomics,+bulk-memory`, `build-std`, cross-origin isolation in browsers, and gains nothing over
workers for independent renders).

## 7. PHP context

Context only: 2 repeats, throughput = sum of 1/mean per process, pinning through the inherited affinity of the
`podman` process and **not verified inside the container**, so the flat 8 -> 16 result needs a second look.

| Setup (medium page, PHP 8.5 + Twig 3.31.1, opcache) | renders/s | twig-rs shared env (2026 /s at 8 thr) | twig-rs env per thread (2446 /s at 8 thr) |
|---|---|---|---|
| 1 process | 222 | | |
| 8 processes | 1786 | 1.13x | 1.37x |
| 16 processes | 1763 | | |

## 8. Reproduce

```
bench/parallel.sh                      # ~25 min, serial; writes bench/results/parallel.jsonl
python3 bench/aggregate-parallel.py    # -> bench/results/parallel.json
bench/micro.sh BIN_A [BIN_B]           # shared-environment contention micro templates
cd packages/twig-wasm && node bench/workers.mjs --workers 8 --size medium
python3 bench/matrix.py                # regenerates docs/benchmark-matrix.md
```

Quiet machine required; adjust `SETS` for other CPU layouts.
