# Benchmarks: twig-rs vs PHP Twig 3.31.1

Output is byte-identical to PHP Twig for all three sizes. Warm render is 1.38x to 1.48x faster than PHP opcache; cold
(no Twig cache) 1.87x to 5.95x faster; the 2x warm goal is not reached ([performance.md](performance.md)).
Newer wasm numbers: [benchmark-matrix.md](benchmark-matrix.md); memory: [memory.md](memory.md).

| Item | Value |
|---|---|
| Workload | `examples/complex-layout`: 4-level inheritance, `embed`, includes, macro libraries, loops, filters, arrow functions, autoescaping |
| Sizes | small / medium / large = 20 / 200 / 2000 articles = 16 KB / 141 KB / 1.24 MB of HTML |
| Source of numbers | `bench/results/latest.json` (one run) |
| Machine | Intel i7-14700, 28 logical CPUs, Linux 7.0, governor `powersave` |
| Versions | PHP 8.5.12 (`docker.io/library/php:8.5-cli`, podman 5.7), Twig 3.31.1 at `6f6ec372`, rustc 1.99.1 |
| Noise | shared developer machine, load average 4 to 5 during the final run: differences below about 10 % are noise |

## 1. Headline: speedup of twig-rs (PHP median / twig-rs median)

| Scenario | vs PHP plain (small / medium / large) | vs PHP opcache | vs PHP opcache+JIT |
|---|---|---|---|
| Warm (template loaded) | 1.47x / 1.46x / 1.57x | 1.40x / 1.38x / 1.48x | 1.18x / 1.14x / 1.22x |
| Cold, Twig cache populated on tmpfs (PHP production setup) | 1.17x / 1.33x / 1.57x | 1.21x / 1.93x / 1.58x | 4.31x / 3.12x / 1.58x |
| Cold, no Twig cache | 6.56x / 3.75x / 1.98x | 5.95x / 3.47x / 1.87x | 18.38x / 8.61x / 2.54x |

| Warm median (ms) | small | medium | large |
|---|---|---|---|
| twig-rs before the work in `performance.md` | 2.31 | 10.95 | 94.93 |
| twig-rs now | 0.38 | 3.22 | 28.11 |
| PHP opcache | 0.53 | 4.45 | 41.57 |

Before that work twig-rs was 2.2x to 5.3x slower than PHP.

## 2. Method

```mermaid
flowchart TD
    A["bench/verify.sh: PHP and twig-rs render all sizes"] --> B{"cmp: byte-identical?"}
    B -- no --> X["stop, no timing"]
    B -- yes --> C["Pin to cores, container for PHP"]
    C --> D["Cold: fresh Environment per sample<br/>PHP: fresh process per sample"]
    C --> E["Warm: load once, time render only"]
    D --> F["Samples after warm-up"]
    E --> F
    F --> G["min / median / p95, MiB/s = output bytes / median"]
    G --> H["bench/results/latest.json"]
```

| Scenario | What is timed | Samples |
|---|---|---|
| cold | fresh `Environment` + first render. twig-rs: new `Environment` + `ArrayLoader`, parse, resolve parents/blocks/macros, render, in-process. PHP: **one fresh process per sample** | 3 warm-up + 30 |
| warm | template loaded once (`env.load()` / `$env->load()`), then `render($context)` | 500 / 200 / 50 (small / medium / large) after 10 % warm-up (minimum 5) |
| warm-load | like warm, through `env.render(name, ctx)` each iteration (lookup included); within noise of warm for both runtimes (see JSON) | as warm |

| Detail | Why |
|---|---|
| One PHP process per cold sample | PHP defines a compiled template class once per process (`class_exists`); in-process repetition would measure a warm class |
| Prime render before the timed span (copy of the templates with a trailing `{# prime #}` comment, hence different class names) | Twig's own classes (lexer, parser, compiler, nodes) are already autoloaded: "template cold, engine hot", as in Rust |
| Interpreter start-up not included | both sides use an in-memory `ArrayLoader`: no file I/O timed |
| Cold, Twig cache off (`cache=false`) | PHP compiles to PHP source and `eval`s it |
| Cold, Twig cache on tmpfs | `--tmpfs` cache dir populated by an untimed earlier process; the timed process loads the compiled class. twig-rs has no compiled cache: the same twig-rs number is compared with both |
| Clock | `std::time::Instant` (Rust), `hrtime(true)` (PHP), around the render only; container start-up, podman, argument parsing, template reading, JSON decoding excluded |
| Context conversion before the clock | `json_decode(..., true)` vs `serde_json` to `twig_rs::Value` |
| Harness | built-in; `hyperfine` is not installed and would see whole-process time including start-up |
| PHP variants | `php-plain` (`opcache.enable_cli=0`), `php-opcache` (`-d opcache.enable_cli=1`), `php-opcache-jit` (`-d opcache.enable_cli=1 -d opcache.jit=tracing -d opcache.jit_buffer_size=64M`). CLI opcache does not persist between processes, so in cold it only helps within a process |
| Rust build | `cargo build --release` (opt-level 3, thin LTO, codegen-units 1), default `Environment` (autoescape html, no strict variables), same as PHP defaults |
| Statistics | nearest-rank percentiles; throughput = output bytes / median; all raw samples are in the JSON |

## 3. Results

Columns: min / median / p95 in ms; MiB/s = output bytes / median; speedup = PHP median / Rust median (below 1 = Rust slower).
With a PHP Twig cache on tmpfs the warm results equal the cache-off ones, as expected (the cache only matters when a class is first loaded).

### Warm (template already loaded; render only)

| Runtime | Size | n | min | median | p95 | MiB/s | speedup of Rust |
|---|---|---|---|---|---|---|---|
| twig-rs | small | 500 | 0.37 | 0.38 | 0.39 | 40.43 |  |
| PHP plain (cache off) | small | 500 | 0.55 | 0.56 | 0.57 | 27.52 | 1.47x |
| PHP opcache (cache off) | small | 500 | 0.52 | 0.53 | 0.54 | 28.87 | 1.40x |
| PHP opcache+JIT (cache off) | small | 500 | 0.44 | 0.45 | 0.46 | 34.34 | 1.18x |
| twig-rs | medium | 200 | 3.17 | 3.22 | 3.38 | 41.75 |  |
| PHP plain (cache off) | medium | 200 | 4.66 | 4.71 | 4.75 | 28.57 | 1.46x |
| PHP opcache (cache off) | medium | 200 | 4.40 | 4.45 | 4.50 | 30.24 | 1.38x |
| PHP opcache+JIT (cache off) | medium | 200 | 3.60 | 3.67 | 3.75 | 36.65 | 1.14x |
| twig-rs | large | 50 | 27.50 | 28.11 | 43.51 | 42.14 |  |
| PHP plain (cache off) | large | 50 | 43.93 | 44.17 | 45.29 | 26.82 | 1.57x |
| PHP opcache (cache off) | large | 50 | 41.40 | 41.57 | 44.17 | 28.5 | 1.48x |
| PHP opcache+JIT (cache off) | large | 50 | 33.85 | 34.22 | 35.17 | 34.62 | 1.22x |

### Cold, Twig cache on tmpfs, pre-populated (PHP only loads compiled classes)

| Runtime | Size | n | min | median | p95 | MiB/s | speedup of Rust |
|---|---|---|---|---|---|---|---|
| twig-rs | small | 30 | 2.37 | 2.40 | 2.54 | 6.41 |  |
| PHP plain (tmpfs cache) | small | 30 | 2.78 | 2.81 | 3.04 | 5.46 | 1.17x |
| PHP opcache (tmpfs cache) | small | 30 | 2.88 | 2.91 | 6.34 | 5.28 | 1.21x |
| PHP opcache+JIT (tmpfs cache) | small | 30 | 6.36 | 10.31 | 10.84 | 1.49 | 4.31x |
| twig-rs | medium | 30 | 5.24 | 5.27 | 5.90 | 25.53 |  |
| PHP plain (tmpfs cache) | medium | 30 | 6.96 | 7.02 | 7.38 | 19.16 | 1.33x |
| PHP opcache (tmpfs cache) | medium | 30 | 6.80 | 10.15 | 10.49 | 13.26 | 1.93x |
| PHP opcache+JIT (tmpfs cache) | medium | 30 | 7.37 | 16.43 | 16.66 | 8.19 | 3.12x |
| twig-rs | large | 30 | 29.88 | 30.15 | 30.63 | 39.29 |  |
| PHP plain (tmpfs cache) | large | 30 | 46.30 | 47.27 | 79.83 | 25.06 | 1.57x |
| PHP opcache (tmpfs cache) | large | 30 | 43.71 | 47.72 | 48.44 | 24.83 | 1.58x |
| PHP opcache+JIT (tmpfs cache) | large | 30 | 38.34 | 47.58 | 49.27 | 24.9 | 1.58x |

### Cold, Twig cache off (PHP compiles the templates every process)

| Runtime | Size | n | min | median | p95 | MiB/s | speedup of Rust |
|---|---|---|---|---|---|---|---|
| twig-rs | small | 30 | 2.37 | 2.40 | 2.54 | 6.41 |  |
| PHP plain (no cache) | small | 30 | 15.36 | 15.72 | 16.88 | 0.98 | 6.56x |
| PHP opcache (no cache) | small | 30 | 14.21 | 14.26 | 17.33 | 1.08 | 5.95x |
| PHP opcache+JIT (no cache) | small | 30 | 43.75 | 44.01 | 44.97 | 0.35 | 18.38x |
| twig-rs | medium | 30 | 5.24 | 5.27 | 5.90 | 25.53 |  |
| PHP plain (no cache) | medium | 30 | 19.60 | 19.76 | 20.97 | 6.81 | 3.75x |
| PHP opcache (no cache) | medium | 30 | 18.15 | 18.27 | 18.84 | 7.37 | 3.47x |
| PHP opcache+JIT (no cache) | medium | 30 | 44.86 | 45.39 | 47.44 | 2.96 | 8.61x |
| twig-rs | large | 30 | 29.88 | 30.15 | 30.63 | 39.29 |  |
| PHP plain (no cache) | large | 30 | 59.07 | 59.84 | 66.03 | 19.8 | 1.98x |
| PHP opcache (no cache) | large | 30 | 55.71 | 56.46 | 57.65 | 20.98 | 1.87x |
| PHP opcache+JIT (no cache) | large | 30 | 75.74 | 76.51 | 81.97 | 15.48 | 2.54x |

## 4. Caveats

| Caveat | Note |
|---|---|
| One machine, one run | `powersave` governor, other processes active; absolute numbers differ elsewhere; the min column is the least noisy |
| Large warm twig-rs is noisy | median 28.11, min 27.50, p95 43.51 ms (one slow sample tail); other warm medians are within a few percent of min |
| Cold PHP excludes start-up and engine class loading | a real first request would be slower; real deployments use the Twig cache plus opcache, so "cache on tmpfs" cold and the warm rows are the relevant PHP numbers |
| PHP JIT in a short-lived CLI process | mostly overhead; only the warm numbers show a gain |
| One template set | a different mix (fewer macros, more output text) shifts the ratio |
| `twig_rs_dirty: true` in `latest.json` | only means this documentation was not yet committed when the benchmark ran; the code measured is `twig_rs_commit` (`b1e8bef`) |
| twig-rs tree | numbers are for the `main` tree at that commit; `crates/` changes continuously |

## 5. Engine findings

| Finding | Detail |
|---|---|
| Correctness | no output mismatch and no crash in 3 sizes x the full template set |
| Performance (history) | warm render was 2.2x to 5.3x slower than PHP's compiled templates before [performance.md](performance.md) |
| Looks like a bug, is PHP-identical | macros imported at the top of a child template are not visible inside an `embed` body; the `Unknown "x" function` error is raised identically by both engines |

## 6. WebAssembly (twig-wasm) vs native, Node only (earlier run)

Newer Node, Bun and browser numbers: [benchmark-matrix.md](benchmark-matrix.md). Here: npm package in Node v24.22.1
(default artifact, profile `wasm`: opt-level z) vs native `rust-bench`; 30 timed iterations after 5 warm-up; outputs
byte-identical (`packages/twig-wasm/test/layout.test.js`). Wasm numbers include JSON-to-value conversion on every
`render` call and the string copy to JS; native warm numbers do not. One run on a shared machine (noise below about 10 %).

| Size | Output | wasm warm (ms) | native warm (ms) | wasm/native | wasm cold (ms) | native cold (ms) |
|---|---|---|---|---|---|---|
| small | 16090 chars | 1.93 | 0.63 | 3.06x | 4.90 | 2.54 |
| medium | 141115 chars | 10.12 | 3.55 | 2.85x | 12.96 | 5.40 |
| large | 1242267 chars | 80.49 | 28.92 | 2.78x | 84.90 | 30.52 |

Reproduce: `cargo build --release --manifest-path bench/rust-bench/Cargo.toml && node packages/twig-wasm/bench/bench.mjs`.

## 7. Reproduce

```sh
bench/verify.sh      # build rust-bench, render all sizes with PHP and Rust, cmp
bench/run.sh         # verify, then the whole matrix (about 2.5 minutes); writes bench/results/latest.json
bench/run.sh /tmp/other.json
SIZES=small COLD_N=10 WARM_N_small=100 bench/run.sh /tmp/quick.json   # quick smoke run
```

| Need | Detail |
|---|---|
| Requirements | podman with `docker.io/library/php:8.5-cli`, cargo, python3, Twig submodule (`vendor/twig` at v3.31.1); in a worktree without the submodule `bench/twig-dir.sh` falls back to the main checkout's copy, or set `TWIG_SRC` |
| Files | `bench/rust-bench` (CLI `render` / `bench`, standalone crate with its own `[workspace]`, path dependency on `crates/twig`), `bench/php-render.php` + `bench/php.sh`, `bench/run.sh`, `bench/aggregate.py` |

## 8. `bench/results/latest.json` schema (version 1)

```text
schema_version  int
generated_at    UTC ISO-8601
environment     cpu_model, logical_cpus, memory_mib, kernel, cpu_governor, podman, php_image, php_image_id,
                php_version, opcache_version, php_precision_ini, twig_version, twig_commit, rustc, cargo,
                rust_profile, twig_rs_commit, twig_rs_dirty, harness
data            {size: {articles, input_bytes, output_bytes}}
results[]       runtime ("rust"|"php"), variant ("rust-release"|"php-plain"|"php-opcache"|"php-opcache-jit"),
                twig_cache ("none"|"tmpfs"; always "none" for Rust), scenario ("cold"|"warm"|"warm-load"),
                size, n, min_ns, median_ns, p95_ns, mean_ns, output_bytes, throughput_mib_s, samples_ns[]
speedups[]      scenario, size, php_variant, twig_cache, php_median_ns, rust_median_ns,
                speedup_median (php/rust; below 1 = Rust slower), speedup_min
```
