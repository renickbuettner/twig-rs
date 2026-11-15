# Parallel rendering: options and measurements

Question: can twig-rs use several CPUs effectively? Everything below was measured on one machine
(Intel i7-14700: 8 P-cores with SMT = cpus 0-15, 12 E-cores = cpus 16-27), Linux, runs strictly
serial and pinned with `taskset`, 3 repeats, 4 s window after 1 s warm-up. Raw data:
`bench/results/parallel*.jsonl`, summary `bench/results/parallel.json`
(`bench/parallel.sh`, `bench/aggregate-parallel.py`). Every thread's output is hashed against a
single-thread golden render: 0 mismatches in all runs. The machine was shared (load 1-3 from
unrelated processes); medians of 3 were stable within about 1 %.

## Verdict

| # | Option | Status | Result |
|---|--------|--------|--------|
| 1 | Share one `Environment` between N threads (request-level parallelism) | **measured, works today** (`Environment` is `Send + Sync`, `tests/send_sync.rs`) | near-linear up to 8 P-cores; 80-90 % of the hardware ceiling |
| 2 | Share-nothing: one `Environment` per thread | measured | equals the ceiling (99-100 %), costs one template cache per thread |
| 3 | Allocator: mimalloc instead of system | measured (bench binary only) | +6 % single-thread, same scaling ratio |
| 4 | Intra-render parallelism (split one page over threads) | **upper bound measured in the harness, not implemented in the engine** | 4.2x at 8 threads for a loop-dominated page, 1.8x for a mixed page |
| 5 | Parallel template preload (cold start) | measured | 3.4x at 8 threads for 13 templates (1.51 ms -> 0.44 ms) |
| 6 | WASM: N `worker_threads`, one instance each | measured (Node 24) | linear to 8 workers; startup ~70-90 ms per pool, ~30 MB per worker |
| 7 | WASM: real threads (shared memory, atomics) | **reasoned only, not measured** | needs nightly + `build-std` + COOP/COEP headers; not worth it while option 6 scales |
| 8 | PHP Twig, N processes (context) | measured (podman, opcache) | 222 /s per process, 8 processes 1786 /s |

Recommendation: request-level parallelism (1/2) is the answer for servers and needs no engine
change. Per-thread environments are the best throughput; one shared environment costs 10-20 %
(see "Why sharing costs"). Intra-render parallelism (4) only pays on large, loop-dominated pages
and needs a purity analysis in the engine; do it opt-in and only if a use case appears. Cold-start
preload (5) is cheap to add as `Environment::preload(names)` behind an optional `rayon` feature.

## Throughput (renders/s, medians)

Pages: small 10 KB data, medium 87 KB (3.3 ms/render), large 848 KB (29 ms/render). "ceiling" = N
independent single-thread processes started together, i.e. what the hardware gives without any
shared state.

| threads (cpus) | medium shared env | medium env per thread | medium ceiling | large shared | large ceiling | small shared | small ceiling |
|---|---|---|---|---|---|---|---|
| 1 | 305 | 303 | 302 | 34 | 34 | 2545 | 2567 |
| 2 | 565 | 610 | 608 | 65 | 69 | 4607 | 5119 |
| 4 | 1062 | 1225 | 1219 | 125 | 136 | 8496 | 10244 |
| 8 (one per P-core) | 2026 | 2446 | 2443 | 241 | 267 | 16103 | 20506 |
| 16 (P-cores with SMT) | 2552 | 2853 | 2897 | 301 | 324 | 20752 | 23629 |
| 28 (+ E-cores) | 3820 | 4517 | 4535 | 447 | 501 | 31312 | 38488 |

Reading it: 8 P-cores give 8.0x; SMT adds only 19 % on top (16 threads); E-cores add roughly
another 55 % of the 16-thread number. "N times" is therefore the wrong ideal beyond 8 threads.
p99 latency stays within 20 % of p50 up to 8 threads for env-per-thread.

mimalloc (medium): env per thread 322 / 646 / 1292 / 2580 / 3093 / 4636 renders/s (+6 % over the
system allocator, same scaling); shared env 324 / 595 / 1103 / 2079 / 2691 / 3908.

## Why sharing costs 10-20 %

Measured with micro templates (8 P-core threads, 1 page = 2000 items), shared env vs env per thread:

| template | shared | per thread | shared / per-thread |
|---|---|---|---|
| loop with 3 filters | 30.7k /s | 45.4k /s | 68 % |
| macro call per item | 19.2k /s | 55.6k /s | 35 % |
| `include` per item | 14.9k /s | 78.1k /s | 19 % |

The full page dilutes this (80-90 %) but the cause is cache-line contention on shared state touched
per call, not locking: a shared context (own copy per thread) and a shared template handle made no
difference. Findings from the experiments in branch `exp/rwlock-cache` (not merged):

- `Environment.cache` and `merged_globals` are `Mutex`es taken on every include and macro call.
  `RwLock` alone did not help the full page; a per-render memo of loaded templates plus a per-render
  copy of the merged globals lifted the `include` micro case from 14.9k to ~37k /s.
- On the full page that branch gains only ~2 % (medium 2026 -> 2070 /s at 8 threads, small 16103 ->
  16400), single-thread speed unchanged, conformance still 483/483.
- What remains is atomic refcount traffic on `Arc<Template>` clones (`Scope::new(.., tpl.clone())`
  per macro/include call). Removing it means borrowing templates in scopes instead of cloning
  `Arc`s: a larger refactor, not done. Until then prefer env per thread when throughput matters.

## Intra-render upper bound (emulated, not an engine feature)

The two big loops of the page (article cards, overview table) were rendered as separate chunk
templates and split over K rayon workers; estimate = serial rest + parallel part.

| threads | medium page (94 % in the loops) | large page (54 % in the loops) |
|---|---|---|
| 2 | 1.64x | 1.30x |
| 4 | 2.77x | 1.58x |
| 8 | 4.17x | 1.81x |
| 16 | 4.63x | 1.86x |
| 28 | 5.02x | 1.83x |

Amdahl applies: the large page spends 46 % in `filter`/`sort`/`map` over the whole list, which does
not split. A real implementation needs the loop body to be pure: no writes to outer variables
(they persist across iterations in Twig), no `random`/clock/deprecation-order dependence, no
sandbox state, deterministic error order. Small pages (0.4 ms) cannot pay for the dispatch.
Not prototyped in the engine; the conformance suite (forced on) would be the gate.

## Cold path

Parsing all 13 templates of the example: serial 1.51 ms; parallel (rayon, shared env) 1.54 /
0.95 / 0.60 / 0.44 ms for 1 / 2 / 4 / 8 threads (0.98x / 1.59x / 2.52x / 3.44x).

## WASM

N `worker_threads`, each with its own default-variant instance (`packages/twig-wasm/bench/workers.mjs`):

| workers | small /s | medium /s | large /s | startup (ms) | RSS medium (MB) |
|---|---|---|---|---|---|
| 1 | 850 | 108 | 13 | 90 | 115 |
| 2 | 1740 | 221 | 25 | 93 | 140 |
| 4 | 3522 | 437 | 50 | 87 | 183 |
| 8 | 7159 | 881 | 100 | 92 | 314 |
| 16 | 8518 | 1026 | 112 | 141 | 404 |
| 28 | 13965 | 1690 | 188 | 179 | 808 |

Linear to 8 workers (97-100 % per worker), same SMT/E-core shape as native. Single-instance wasm is
2.8x slower than native. Real wasm threads were not measured (reasoned: needs a nightly toolchain
with `-C target-feature=+atomics,+bulk-memory`, `build-std`, cross-origin isolation in browsers, and
gains nothing over workers for independent renders).

## PHP context

PHP 8.5 + Twig 3.31.1, opcache, medium page, one container process pinned per cpu: 222 /s with 1
process, 1786 /s with 8, 1763 /s with 16 (SMT adds nothing for PHP here). Native twig-rs with a
shared environment does 2026 /s at 8 threads (1.13x), with an environment per thread 2446 /s (1.37x).

## Reproduce

```
bench/parallel.sh                      # ~25 min, serial; writes bench/results/parallel.jsonl
python3 bench/aggregate-parallel.py    # -> bench/results/parallel.json
cd packages/twig-wasm && node bench/workers.mjs --workers 8 --size medium
```
Quiet machine required; adjust `SETS` for other CPU layouts.
