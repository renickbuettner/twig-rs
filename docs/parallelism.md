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
| 1 | Share one `Environment` between N threads (request-level parallelism) | **measured, works today** (`Environment` is `Send + Sync`, `tests/send_sync.rs`) | near-linear up to 8 P-cores; at 8 threads 79 % (small), 83 % (medium), 90 % (large) of the hardware ceiling |
| 2 | Share-nothing: one `Environment` per thread | measured | equals the ceiling (99-100 %), costs one template cache per thread |
| 3 | Allocator: mimalloc instead of system | measured (bench binary only) | +6 % single-thread, same scaling ratio |
| 4 | Intra-render parallelism (split one page over threads) | **emulated upper bound** (harness splits the two big loops over a rayon pool; cards output byte-compared, table not; purity check not costed; not implemented in the engine) | about 2.4x at 8 threads, 2.9x at 28, for both medium and large page (75 % of the render time is in the splittable loops) |
| 5 | Parallel template preload (cold start) | measured | 3.4x at 8 threads for 13 templates, an absolute saving of about 1.1 ms (1.51 ms -> 0.44 ms) |
| 6 | WASM: N `worker_threads`, one instance each | measured (Node 24) | linear to 8 workers; startup ~70-90 ms per pool, ~30 MB per worker |
| 7 | WASM: real threads (shared memory, atomics) | **reasoned only, not measured** | needs nightly + `build-std` + COOP/COEP headers; not worth it while option 6 scales |
| 8 | PHP Twig, N processes | context only: 2 repeats, mean-based, pinned by inherited affinity of the podman process (not verified inside the container) | 222 /s for 1 process, 1786 /s for 8 |

Recommendation: request-level parallelism (1/2) is the answer for servers and needs no engine
change. Per-thread environments are the best throughput; one shared environment costs 10-21 %
at 8 threads (see "Why sharing costs"). Intra-render parallelism (4) only pays on large, loop-dominated pages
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
p99 stays within 12 % of p50 up to 16 threads (both shared and per-thread); with the E-cores (28 threads) p99 is 1.6x (shared) to 2.0x (per-thread) of p50 because E-cores are slower.

mimalloc (medium): env per thread 322 / 646 / 1292 / 2580 / 3093 / 4636 renders/s (+6 % over the
system allocator, same scaling); shared env 324 / 595 / 1103 / 2079 / 2691 / 3908.

## Why sharing costs 10-21 %

Micro templates (`bench/micro/`, 8 P-core threads, 157 items, `bench/micro.sh`, 3 interleaved runs, medians,
renders/s). `shared` = one `Environment` and one context for all threads, `shared + own ctx` = shared
environment, context per thread, `per thread` = everything per thread. `branch` = `exp/rwlock-cache` (below).

| template | main: shared | main: shared + own ctx | main: per thread | branch: shared | branch: per thread |
|---|---|---|---|---|---|
| loop with 3 filters | 34.6k | 43.4k | 45.3k | 32.2k | 46.0k |
| macro call per item | 18.5k | 18.4k | 55.2k | 18.8k | 56.6k |
| `include` per item | 14.9k | 14.8k | 77.3k | 35.7k | 81.4k |

What the data supports:

- The shared context is **not** the cause for macro and include (shared vs shared + own ctx are
  equal); for the loop template it explains most of the gap (34.6k -> 43.4k), run-to-run spread there is
  about 20 % (28.9k-35.8k), so treat that row as roughly "shared costs 25 %".
- Per-call cost on shared state matters a lot for `include` and macros (19 % and 33 % of per-thread
  speed) and little on the full page (79-90 %, which dilutes it).
- Branch `exp/rwlock-cache` (pushed, **not merged**): `RwLock` for `Environment.cache` and
  `merged_globals`, a per-render memo of loaded templates and a per-render copy of the merged globals.
  It lifts `include` from 14.9k to 35.7k /s, leaves macro and loop unchanged, gains about 2 % on the
  full page (medium 2026 -> 2070 /s, small 16103 -> 16400 /s at 8 threads), keeps single-thread
  speed and conformance (483/483). `RwLock` alone gave `include` only 29k /s.
- **Hypothesis, not proven** (`perf` is not permitted on this machine): the remaining gap for macros is
  atomic refcount traffic on `Arc<Template>`/macro namespaces cloned per call (`Scope::new(.., tpl.clone())`);
  the loop template has neither macro nor include, so another shared structure is involved there and was
  not identified. Fixing the macro case means borrowing templates in scopes instead of cloning `Arc`s,
  a larger refactor that was not attempted.

Practical consequence: use an environment per thread when throughput matters (it costs a template
cache per thread, 13 templates parse in ~1.5 ms), otherwise a shared environment is fine.

## Intra-render upper bound (emulated, not an engine feature)

The harness mirrors the page: card chunks for all non-archived articles (1579 on large, 157 on
medium) and a table chunk for the first 1000 of them, rendered as separate templates and split over K
rayon workers; estimate = serial page - serial loop work + parallel loop work. The concatenated parallel
card output is byte-identical to the serial card render in every run; the table chunks (one header each)
were not compared, and no purity check was costed, so this is an upper bound.

| threads | medium page | large page |
|---|---|---|
| 2 | 1.30x | 1.37x |
| 4 | 1.88x | 1.79x |
| 8 | 2.44x | 2.31x |
| 16 | 2.57x | 2.65x |
| 28 | 2.83x | 2.91x |

About 75 % of the render time (cards and table) can be split; the other 25 % (filter/sort/map over the
whole list, the rest of the layout) is serial, so Amdahl caps the speedup at 4x. A real implementation needs the loop body to be pure: no
writes to outer variables (they persist across iterations in Twig), no `random`/clock/deprecation-order
dependence, no sandbox state, deterministic error order. Small pages (0.4 ms) cannot pay for the dispatch.
Whether to build this in the engine (opt-in, with a purity check and serial fallback, gated by
running the whole conformance suite with it forced on) is a decision for the project owner; it was not prototyped.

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

Context only (2 repeats, throughput = sum of 1/mean per process, pinning through the inherited
affinity of the `podman` process and not verified inside the container, so the flat 8 -> 16 result
needs a second look): PHP 8.5 + Twig 3.31.1, opcache, medium page, 222 /s with 1 process, 1786 /s with 8, 1763 /s with 16. Native twig-rs with a
shared environment does 2026 /s at 8 threads (1.13x), with an environment per thread 2446 /s (1.37x).

## Reproduce

```
bench/parallel.sh                      # ~25 min, serial; writes bench/results/parallel.jsonl
python3 bench/aggregate-parallel.py    # -> bench/results/parallel.json
bench/micro.sh BIN_A [BIN_B]           # shared-environment contention micro templates
cd packages/twig-wasm && node bench/workers.mjs --workers 8 --size medium
python3 bench/matrix.py                # regenerates docs/benchmark-matrix.md
```
Quiet machine required; adjust `SETS` for other CPU layouts.
