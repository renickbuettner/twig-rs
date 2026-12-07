# Memory usage

Medium page, total process memory: twig-rs native 8.0 MB (mimalloc 18.4), PHP opcache 32.9 MB, twig-wasm in Node 85.3 MB; browsers 265 to 521 MB (mostly the browser itself).
Native heap per render is flat (0 B growth over 200 renders); the engine's own share is single-digit MB.

Workload and machine: [benchmark-matrix.md](benchmark-matrix.md).

| Setting | Value |
|---|---|
| Runs | medians of 2-3 runs, each in a fresh process (or fresh page) |
| Unit | MB = 10^6 bytes; RSS (resident set) unless stated |
| Browsers | PSS (shared pages divided between processes), summed over all of the browser's processes |

## 1. twig-rs native: where the memory goes

Exact heap bytes from a counting allocator (`--features heap-track`), one thread, `bench/rust-bench mem`. 200 renders after the first one; "growth" is the change in live heap over those 200 renders (0 = no leak, no cache growth).

| Page | Context (data) | Entry template parsed (`heap_templates_loaded`) | Extra heap peak during one render | Bytes allocated per render (total) | Growth over 200 renders |
|---|---|---|---|---|---|
| small | 62 KB | 213 KB | 840 KB | 2.4 MB | 0 B |
| medium | 465 KB | 213 KB | 1051 KB | 4.3 MB | 0 B |
| large | 4552 KB | 213 KB | 3134 KB | 21.1 MB | 0 B |

| Note | Detail |
|---|---|
| `heap_templates_loaded` | measured after loading the entry template only (`pages/articles.twig`, about 210 KB); parent, includes and macros are parsed lazily during the first render |
| All 13 templates | 10 KB of source, about 800 KB once rendered (`tests/cache_calibration.rs`; `heap_retained_after_render` about 830 KB) |
| Page size | parsed size does not depend on it |
| Transient peak | scales with the page (output string, intermediate values) and is freed again |
| Allocator | the engine allocates far more over a render than its peak, so allocator choice matters: mimalloc gives about +6 % throughput for about twice the resident memory (section 2) |

## 2. Process memory while rendering, all runtimes

One process (or one page) renders the page once, then 200 times.

| Column | Meaning |
|---|---|
| Total | resident memory at the end of the run (browser: whole process tree) |
| Over empty runtime | peak minus the same process after the context data was loaded and before the engine was set up: data not counted for native, PHP, Node, Bun; browsers receive the data inside the page, so their figure includes one copy of it |
| Empty runtime | that baseline |

| Page | Runtime | Total MB | Over empty runtime MB | Empty runtime MB |
|---|---|---|---|---|
| small | twig-rs native (system malloc) | 7.4 | 2.5 | 4.8 |
| small | twig-rs native (mimalloc) | 14.2 | 5.1 | 9.1 |
| small | PHP 8.5, no opcache | 29.0 | 4.5 | 24.5 |
| small | PHP 8.5, opcache | 32.2 | 4.9 | 27.3 |
| small | PHP 8.5, opcache + JIT | 37.3 | 8.8 | 28.4 |
| small | twig-wasm in node 24.22.1 | 80.8 | 31.6 | 49.2 |
| small | twig-wasm in bun 1.4.2 | 76.5 | 52.1 | 24.4 |
| small | twig-wasm in chrome 156.0.8078.80 (PSS, all processes) | 385.7 | 32.2 | 355.8 |
| small | twig-wasm in firefox 157.0 (PSS, all processes) | 511.2 | 82.5 | 429.7 |
| small | twig-wasm in webkit 27.2 (PSS, all processes) | 386.3 | 121.6 | 315.6 |
| small | twig-wasm in ladybird 2026.50.0 (browserVersion 0.1.0) (PSS, all processes) | 186.9 | 44.4 | 142.3 |
| medium | twig-rs native (system malloc) | 8.0 | 1.9 | 6.1 |
| medium | twig-rs native (mimalloc) | 18.4 | 5.2 | 13.2 |
| medium | PHP 8.5, no opcache | 29.7 | 4.9 | 24.8 |
| medium | PHP 8.5, opcache | 32.9 | 5.3 | 27.6 |
| medium | PHP 8.5, opcache + JIT | 37.6 | 8.7 | 28.9 |
| medium | twig-wasm in node 24.22.1 | 85.3 | 34.5 | 50.7 |
| medium | twig-wasm in bun 1.4.2 | 81.8 | 57.1 | 24.7 |
| medium | twig-wasm in chrome 156.0.8078.80 (PSS, all processes) | 392.2 | 50.6 | 358.7 |
| medium | twig-wasm in firefox 157.0 (PSS, all processes) | 520.8 | 88.5 | 431.5 |
| medium | twig-wasm in webkit 27.2 (PSS, all processes) | 387.5 | 139.7 | 319.3 |
| medium | twig-wasm in ladybird 2026.50.0 (browserVersion 0.1.0) (PSS, all processes) | 265.0 | 121.0 | 143.5 |
| large | twig-rs native (system malloc) | 17.1 | 1.0 | 16.2 |
| large | twig-rs native (mimalloc) | 32.9 | 6.9 | 25.9 |
| large | PHP 8.5, no opcache | 37.4 | 8.0 | 29.5 |
| large | PHP 8.5, opcache | 39.7 | 7.4 | 32.4 |
| large | PHP 8.5, opcache + JIT | 44.4 | 10.9 | 33.5 |
| large | twig-wasm in node 24.22.1 | 176.5 | 124.1 | 52.4 |
| large | twig-wasm in bun 1.4.2 | 131.0 | 104.4 | 26.6 |
| large | twig-wasm in chrome 156.0.8078.80 (PSS, all processes) | 395.2 | 44.0 | 359.6 |
| large | twig-wasm in firefox 157.0 (PSS, all processes) | 449.2 | 101.4 | 430.3 |
| large | twig-wasm in webkit 27.2 (PSS, all processes) | 366.2 | 157.7 | 319.4 |
| large | twig-wasm in ladybird 2026.50.0 (browserVersion 0.1.0) (PSS, all processes) | 272.8 | 132.7 | 141.6 |

| Note | Detail |
|---|---|
| Native engine | single-digit MB for the engine itself; the process total is dominated by what the host language or browser brings |
| wasm | module (about 1 MB of linear memory at start, 330 KB gzip download) plus a JavaScript-side copy of the context and output per call: the engine's own share is larger than native and grows with the page |
| Browsers | mostly the browser itself (about 300 to 400 MB PSS for an almost empty page) |

## 3. Memory with many threads (native)

RSS at the end of a 2 s throughput run with N render threads (`bench/rust-bench par`).

| Setup | Holds |
|---|---|
| one shared `Environment` | one copy of the parsed templates and of the context |
| `Environment` per thread | N copies of the templates, N private caches, and (in this benchmark) N copies of the context, which is why the large page grows fastest; a real server could share the context because `Value` is `Send + Sync` |

| Page | Setup | 1 thr MB | 2 thr MB | 4 thr MB | 8 thr MB | 16 thr MB | extra MB per thread |
|---|---|---|---|---|---|---|---|
| small | one shared Environment | 9.1 | 10.0 | 11.7 | 15.3 | 20.8 | 0.8 |
| small | Environment per thread | 9.4 | 11.1 | 14.1 | 20.4 | 33.9 | 1.6 |
| medium | one shared Environment | 9.9 | 11.1 | 13.3 | 17.6 | 27.7 | 1.2 |
| medium | Environment per thread | 10.5 | 13.2 | 18.1 | 28.1 | 48.1 | 2.5 |
| large | one shared Environment | 21.8 | 25.6 | 32.6 | 47.6 | 77.9 | 3.7 |
| large | Environment per thread | 29.3 | 42.0 | 66.6 | 116.7 | 216.2 | 12.5 |

**twig-wasm with N Node worker_threads** (process RSS in MB; every worker has its own wasm instance and a copy of the templates):

| Page | 1 | 2 | 4 | 8 |
|---|---|---|---|---|
| small | 95 | 119 | 165 | 239 |
| medium | 110 | 135 | 182 | 287 |
| large | 139 | 152 | 201 | 352 |

**PHP** (one request per process): with opcache one worker is about 32.9 MB RSS on the medium page, so 8 workers are up to 263 MB. Upper bound: the PHP binary, opcache shared memory and shared libraries are shared between processes, which RSS counts once per process.

## 4. PHP Twig detail (PHP-level memory)

`memory_get_usage()` differences, medium page. Compiled template classes live in opcache shared memory, which this does not count.

| PHP | Environment | After first render (compiled classes) | After 100 renders | Transient peak of a render | Peak total |
|---|---|---|---|---|---|
| no opcache | 655 KB | 3679 KB | 3535 KB | 443 KB | 5031 KB |
| opcache | 138 KB | 1565 KB | 1421 KB | 443 KB | 2785 KB |
| opcache + JIT | 335 KB | 2417 KB | 2273 KB | 443 KB | 3637 KB |
