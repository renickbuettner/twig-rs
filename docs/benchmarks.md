# Benchmarks: twig-rs vs PHP Twig 3.31.1

Workload: `examples/complex-layout` (4-level inheritance, `embed`, includes, macro libraries, loops, filters,
arrow functions, autoescaping; see its README), rendered with three data sizes (20 / 200 / 2000 articles,
16 KB / 141 KB / 1.24 MB of HTML). Before any timing, `bench/verify.sh` proves that PHP Twig and twig-rs
produce **byte-identical** output for all three sizes (`cmp`, no normalisation); `bench/run.sh` runs it first.

All numbers below are copied from `bench/results/latest.json` (generated on the machine described there:
Intel i7-14700, 28 logical CPUs, Linux 7.0, cpu governor `powersave`, PHP 8.5.12 in `docker.io/library/php:8.5-cli`
via podman 5.7, Twig 3.31.1 at `6f6ec372`, rustc 1.99.1). They are one run on a shared developer machine
(load average 4 to 5 from other work during the final run); treat differences below roughly 10 % as noise.

## Summary

* **Correctness:** identical bytes for small, medium and large. No engine bug was found by this workload.
* **Cold, no Twig cache** (fresh Environment, PHP lexes/parses/compiles/evals the templates, twig-rs
  parses and renders), twig-rs speedup on small / medium / large: 6.56x / 3.75x / 1.98x vs plain PHP, 5.95x / 3.47x / 1.87x vs opcache,
  18.38x / 8.61x / 2.54x vs opcache+JIT.
* **Cold with a populated Twig cache on tmpfs** (what PHP does in production): 1.17x / 1.33x / 1.57x vs plain PHP,
  1.21x / 1.93x / 1.58x vs opcache, 4.31x / 3.12x / 1.58x vs opcache+JIT.
* **Warm render** (template already loaded): twig-rs is faster than PHP at every size: 1.40x / 1.38x / 1.48x vs opcache,
  1.47x / 1.46x / 1.57x vs plain PHP, 1.18x / 1.14x / 1.22x vs opcache+JIT. Before the work in `docs/performance.md` it was
  2.2x to 5.3x slower than PHP (2.31 / 10.95 / 94.93 ms, now 0.38 / 3.22 / 28.11 ms).
  The goal of being at least 2x faster than opcache is not reached; `docs/performance.md` lists what remains.

## Results

**Cold, Twig cache off (PHP compiles the templates every process)** (min / median / p95 in ms; MiB/s = output bytes / median; speedup = PHP median / Rust median, below 1 means Rust is slower)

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

**Cold, Twig cache on tmpfs, pre-populated (PHP only loads compiled classes)** (min / median / p95 in ms; MiB/s = output bytes / median; speedup = PHP median / Rust median, below 1 means Rust is slower)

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

**Warm (template already loaded; render only)** (min / median / p95 in ms; MiB/s = output bytes / median; speedup = PHP median / Rust median, below 1 means Rust is slower)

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


`warm-load` (per-iteration `env.render(name)` on a warm environment) is within noise of `warm` for both runtimes
(see JSON). With a PHP Twig cache on tmpfs, warm results equal the cache-off ones, as expected: the cache only
matters when a class is first loaded.

## Methodology

Scenarios

* **cold**: a fresh `Environment` plus the first render. twig-rs: new `Environment` + `ArrayLoader`, parse, resolve
  parents/blocks/macros, render; repeated in-process (3 warmup + 30 samples). PHP: **one fresh PHP process per
  sample** (30 samples after 3 discarded), because PHP defines a compiled template class once per process
  (`class_exists`), so in-process repetition would silently measure a warm class. Before the timed span each PHP
  process renders a copy of the templates (with a trailing `{# prime #}` comment, hence different class names) so
  Twig's own classes (lexer, parser, compiler, node classes) are already autoloaded: cold means "template cold,
  engine hot", matching Rust where the engine is already in memory. Per-process interpreter start-up is not
  included. Both sides use an in-memory `ArrayLoader`, so no file I/O is timed.
  * *Twig cache off* (`cache=false`): PHP compiles to PHP source and `eval`s it.
  * *Twig cache on tmpfs*: the cache directory is a `--tmpfs` mount, populated by an untimed earlier process;
    the timed process loads the compiled class from that directory. twig-rs has no compiled cache, so the same
    twig-rs number is compared with both.
* **warm**: the template is loaded once (`env.load()` / `$env->load()`), then `render($context)` is timed
  repeatedly: 500 / 200 / 50 samples for small / medium / large after a warmup of 10 % (minimum 5).
* **warm-load**: like warm but through `env.render(name, ctx)` each iteration (environment lookup included).

Timing is taken inside the process (`std::time::Instant` in Rust, `hrtime(true)` in PHP) around the render only,
so container start-up, `podman` overhead, argument parsing, template file reading and JSON decoding are excluded.
JSON is converted to the runtime's native value type before the clock starts (`json_decode(..., true)` vs
`serde_json` to `twig_rs::Value`). The built-in harness is used; `hyperfine` is not installed and would only
see whole-process time, which includes start-up.

PHP variants: `php-plain` (default image configuration, `opcache.enable_cli=0`), `php-opcache`
(`-d opcache.enable_cli=1`), `php-opcache-jit` (`-d opcache.enable_cli=1 -d opcache.jit=tracing
-d opcache.jit_buffer_size=64M`). OPcache in the CLI does not persist between processes (no file cache), so in
the cold scenario it only helps within a process. Rust: `cargo build --release` (opt-level 3, thin LTO,
codegen-units 1), default `Environment` options (autoescape html, no strict variables), same as PHP defaults.

Statistics: nearest-rank percentiles over the samples; throughput = output bytes / median time. All raw
samples are stored in the JSON.

## Caveats

* One machine, one run, `powersave` governor, other processes active: absolute numbers will differ elsewhere;
  the min column is the least noisy. Warm medians are within a few percent of the min except large, whose p95 (51 ms) shows a
  noisy sample; the min column is the least noisy.
* The cold PHP numbers exclude process start-up and engine class loading (see above); a real first request
  would be slower. Real deployments use the Twig cache plus opcache; the "cache on tmpfs" cold and the warm rows
  are the relevant PHP numbers for that.
* PHP JIT in a short-lived CLI process is mostly overhead; its warm numbers are the only place it helps.
* The workload is one template set; a different mix (fewer macros, more output text) will shift the ratio.
* `twig_rs_dirty: true` in `latest.json` only reflects that this documentation was not yet committed when the
  benchmark ran; the code measured is `twig_rs_commit`.
* twig-rs numbers are for the `main` tree at that commit; other agents change `crates/` continuously.

## Reproduce

```sh
bench/verify.sh      # build rust-bench, render all sizes with PHP and Rust, cmp
bench/run.sh         # verify, then the whole matrix (about 2.5 minutes); writes bench/results/latest.json
bench/run.sh /tmp/other.json
SIZES=small COLD_N=10 WARM_N_small=100 bench/run.sh /tmp/quick.json   # quick smoke run
```

Requirements: podman with `docker.io/library/php:8.5-cli`, cargo, python3 and the Twig submodule (`vendor/twig` at
v3.31.1; in a git worktree where the submodule is not initialised, `bench/twig-dir.sh` falls back to the main
checkout's copy, or set `TWIG_SRC`). Files: `bench/rust-bench` (CLI `render` / `bench`, standalone crate with its
own `[workspace]`, path dependency on `crates/twig`), `bench/php-render.php` + `bench/php.sh` (PHP side),
`bench/run.sh`, `bench/aggregate.py`.

## `bench/results/latest.json` schema (version 1)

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

## Engine findings

No output mismatch and no crash in 3 sizes x full template set. Observation (performance, not correctness):
warm render is 2.2x to 5.3x slower than PHP's compiled templates, see Summary. Template-scoping behaviour that
looked like a bug but is PHP-identical: macros imported at the top of a child template are not visible inside an
`embed` body, and an `Unknown "x" function` error for them is raised identically by both engines.

## WebAssembly (twig-wasm) vs native

Newer numbers for Node, Bun and Chrome, regenerated from the JSON results, are in [benchmark-matrix.md](benchmark-matrix.md); the table below is the earlier Node-only run.

Same workload (`examples/complex-layout`), rendered through the npm package in Node v24.22.1 (default artifact, release profile `wasm`: opt-level z) and by the native `rust-bench` (warm = template loaded, render only; cold = fresh environment + template registration + first render; 30 timed iterations after 5 warm-up). Outputs are byte-identical (`packages/twig-wasm/test/layout.test.js`). The wasm numbers include converting the JSON context to template values on every `render` call and the string copy to JS; the native warm numbers do not. Reproduce: `cargo build --release --manifest-path bench/rust-bench/Cargo.toml && node packages/twig-wasm/bench/bench.mjs`. One run on a shared developer machine; treat differences below roughly 10 % as noise.

| Size | Output | wasm warm median (ms) | native warm median (ms) | wasm/native | wasm cold median (ms) | native cold median (ms) |
|---|---|---|---|---|---|---|
| small | 16090 chars | 1.93 | 0.63 | 3.06x | 4.90 | 2.54 |
| medium | 141115 chars | 10.12 | 3.55 | 2.85x | 12.96 | 5.40 |
| large | 1242267 chars | 80.49 | 28.92 | 2.78x | 84.90 | 30.52 |
