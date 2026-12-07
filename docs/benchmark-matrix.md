# Benchmark matrix

twig-rs warm render is 1.38x to 1.48x faster than PHP opcache (small to large); wasm in a JavaScript runtime is 2.6x to 8.7x slower than native (table 2); throughput scales near-linearly to 8 P-cores (table 3).
Generated from the checked-in benchmark results. Methodology and caveats: [benchmarks.md](benchmarks.md); memory: [memory.md](memory.md).

| Item | Value |
|---|---|
| Workload | `examples/complex-layout` (4-level inheritance, embed, include, macros, loops, filters); output verified byte-identical between PHP and twig-rs |
| Machine | Intel(R) Core(TM) i7-14700, 28 logical CPUs, 30 GiB, governor `powersave`, shared developer machine (differences under ~10 % are noise) |
| Versions | PHP 8.5.12 (`docker.io/library/php:8.5-cli`, podman), Twig 3.31.1, Rust 1.99.1, profile `release (opt-level=3, lto=thin, codegen-units=1)` |
| Sizes | small = 10 KB data / 16 KB output, medium = 87 KB / 141 KB, large = 848 KB / 1.2 MB |

```mermaid
flowchart LR
    V["verify: byte-identical output"] --> P["pin cores"] --> I["interleave runs"] --> M["median"] --> J["results/*.json(l)"] --> D["documented results"]
```

## 1. twig-rs (native) vs PHP Twig

Cells: median ms (PHP time / twig-rs time; above 1x = twig-rs faster).

**Warm render (template already loaded)**

| | small | medium | large |
|---|---|---|---|
| **twig-rs (native)** | 0.38 | 3.22 | 28.11 |
| PHP plain | 0.56 (1.47x) | 4.71 (1.46x) | 44.17 (1.57x) |
| PHP opcache | 0.53 (1.40x) | 4.45 (1.38x) | 41.57 (1.48x) |
| PHP opcache+JIT | 0.45 (1.18x) | 3.67 (1.14x) | 34.22 (1.22x) |

**Cold, Twig cache off (new process: PHP compiles the templates)**

| | small | medium | large |
|---|---|---|---|
| **twig-rs (native)** | 2.40 | 5.27 | 30.15 |
| PHP plain | 15.72 (6.56x) | 19.76 (3.75x) | 59.84 (1.98x) |
| PHP opcache | 14.26 (5.95x) | 18.27 (3.47x) | 56.46 (1.87x) |
| PHP opcache+JIT | 44.01 (18.38x) | 45.39 (8.61x) | 76.51 (2.54x) |

**Cold, PHP Twig cache on tmpfs (pre-compiled classes, the production setup)**

| | small | medium | large |
|---|---|---|---|
| **twig-rs (native)** | 2.40 | 5.27 | 30.15 |
| PHP plain | 2.81 (1.17x) | 7.02 (1.33x) | 47.27 (1.57x) |
| PHP opcache | 2.91 (1.21x) | 10.15 (1.93x) | 47.72 (1.58x) |
| PHP opcache+JIT | 10.31 (4.31x) | 16.43 (3.12x) | 47.58 (1.58x) |

## 2. twig-wasm across JavaScript runtimes

| Setting | Value |
|---|---|
| Artifact | npm package, default variant (330 KB gzip), `bench/wasm-runtimes/` |
| Runtimes | Node and Bun on the host; Chrome, Firefox, WebKit (headless, Playwright 1.64.1, official podman image, `bench/wasm-runtimes/podman.sh`); Ladybird (built from source in podman) |
| Run | 4 pinned P-cores, median of 3 runs, 3 s per size, batched timing (coarse browser timers do not matter) |
| `init` | wasm compile + instantiate (ms) |
| Output | same digest in every runtime; wasm numbers include JSON-to-value conversion of the context on each call |
| Cells | median ms; in brackets wasm time / native time |

| Runtime (engine) | init ms | small warm | medium warm | large warm | small cold | medium cold | large cold |
|---|---|---|---|---|---|---|---|
| twig-rs native (reference) | - | 0.38 | 3.22 | 28.11 | 2.40 | 5.27 | 30.15 |
| node 24.22.1 (V8) | 21 | 1.12 (3.0x) | 8.88 (2.8x) | 76.78 (2.7x) | 4.77 | 12.50 | 80.34 |
| bun 1.4.2 (JavaScriptCore) | 8 | 1.08 (2.8x) | 8.37 (2.6x) | 73.15 (2.6x) | 4.83 | 11.79 | 77.52 |
| chrome 156.0.8078.80 (V8) | 28 | 1.08 (2.9x) | 8.42 (2.6x) | 73.20 (2.6x) | 4.80 | 11.90 | 77.40 |
| firefox 157.0 (SpiderMonkey) | 17 | 1.23 (3.2x) | 9.50 (2.9x) | 85.00 (3.0x) | 5.00 | 13.00 | 88.00 |
| webkit 27.2 (JavaScriptCore) | 26 | 1.12 (3.0x) | 8.75 (2.7x) | 76.00 (2.7x) | 5.00 | 12.00 | 80.00 |
| ladybird 2026.50.0 (browserVersion 0.1.0) (LibJS) | 13 | 3.29 (8.7x) | 25.73 (8.0x) | 236.4 (8.4x) | 8.80 | 30.00 | 237.2 |

PHP opcache warm for comparison (ms): small 0.53, medium 4.45, large 41.57.

| Note | Detail |
|---|---|
| Ladybird 2026.50.0 (alpha, LibJS) | no prebuilt Linux binary: built from source in a podman image (about 23 minutes, 11.6 GB), driven over WebDriver; identical output; about 8x slower than native, 3x slower than the other browsers |
| Bun | JavaScriptCore data point |
| WebKit row | Playwright's WebKit build (the engine Safari uses, not Safari itself) |
| Firefox and WebKit timers | rounded to 1 ms, so cold values (one render per sample) are whole milliseconds; warm values are batched and unaffected |

## 3. Multi-threaded throughput (renders per second)

Many renders in parallel (request-level parallelism). Threads pinned to P-cores for 1/2/4/8; 16 = P-cores with SMT; 28 = plus E-cores. Details and caveats: [parallelism.md](parallelism.md).

| medium page | 1 thr | 2 thr | 4 thr | 8 thr | 16 thr | 28 thr |
|---|---|---|---|---|---|---|
| twig-rs, one shared Environment | 305 | 565 | 1062 | 2026 | 2552 | 3820 |
| twig-rs, Environment per thread | 303 | 610 | 1225 | 2446 | 2853 | 4517 |
| twig-rs, Environment per thread, mimalloc | 322 | 646 | 1292 | 2580 | 3093 | 4636 |
| hardware ceiling (N separate processes) | 302 | 608 | 1219 | 2443 | 2897 | 4535 |
| PHP opcache, N processes (context) | 222 | - | - | 1786 | 1763 | - |
| twig-wasm in Node, N worker_threads | 108 | 221 | 437 | 881 | 1026 | 1690 |

