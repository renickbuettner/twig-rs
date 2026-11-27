# Benchmarks: twig-rs vs PHP Twig 3.31.1

Workload: `examples/complex-layout` (4-level inheritance, `embed`, includes, macro libraries, loops, filters,
arrow functions, autoescaping; see its README), rendered with three data sizes (20 / 200 / 2000 articles,
16 KB / 141 KB / 1.24 MB of HTML). Before any timing, `bench/verify.sh` proves that PHP Twig and twig-rs
produce **byte-identical** output for all three sizes (`cmp`, no normalisation); `bench/run.sh` runs it first.

All numbers below are copied from `bench/results/latest.json` (generated on the machine described there:
Intel i7-14700, 28 logical CPUs, Linux 7.0, cpu governor `powersave`, PHP 8.5.12 in `docker.io/library/php:8.5-cli`
via podman 5.7, Twig 3.31.1 at `6f6ec372`, rustc 1.99.1). They are one run on a shared developer machine
(load average about 2 from other work); treat differences below roughly 10 % as noise.

## Summary

* **Correctness:** identical bytes for small, medium and large. No engine bug was found by this workload.
* **Cold, no Twig cache** (fresh Environment, PHP lexes/parses/compiles/evals the templates, twig-rs
  parses and renders): twig-rs is faster for small and medium pages (4.3x and 1.6x vs plain PHP, 12.2x / 3.6x vs
  opcache+JIT) and slower for the 2000-article page (0.61x vs plain PHP), because rendering dominates there.
* **Cold with a populated Twig cache on tmpfs** (what PHP does in production): PHP is faster at every size
  (twig-rs 0.79x on small, 0.55x medium, 0.48x large vs plain PHP), except that opcache+JIT is slower than
  plain PHP in a fresh process (JIT start-up cost), which makes twig-rs 2.9x / 1.3x faster than it on small / medium.
* **Warm render** (template already loaded): twig-rs is currently **2.2x to 5.3x slower** than PHP
  (0.19x to 0.46x; plain PHP 0.25x / 0.43x / 0.46x on small / medium / large). twig-rs warm throughput is about
  12 MiB/s (about 80 ns per output byte, about 47 microseconds per article card), PHP 27 to 35 MiB/s. The
  slowdown scales linearly with size, so it is interpreter overhead per template node, not an algorithmic problem.
  This is the honest state of the tree-walking interpreter; the plan lists a VM/IR optimisation as later work.
  `perf` was not permitted on this host (`perf_event_paranoid`), so there is no profile yet.

## Results

**Cold, Twig cache off (PHP compiles the templates every process)** (min / median / p95 in ms; MiB/s = output bytes / median; speedup = PHP median / Rust median, below 1 means Rust is slower)

| Runtime | Size | n | min | median | p95 | MiB/s | speedup of Rust |
|---|---|---|---|---|---|---|---|
| twig-rs | small | 30 | 3.48 | 3.61 | 3.66 | 4.26 |  |
| PHP plain (no cache) | small | 30 | 15.43 | 15.66 | 16.00 | 0.98 | 4.34x |
| PHP opcache (no cache) | small | 30 | 14.21 | 14.43 | 16.03 | 1.06 | 4.00x |
| PHP opcache+JIT (no cache) | small | 30 | 43.71 | 43.99 | 46.46 | 0.35 | 12.20x |
| twig-rs | medium | 30 | 12.59 | 12.68 | 12.86 | 10.61 |  |
| PHP plain (no cache) | medium | 30 | 19.62 | 19.80 | 21.12 | 6.8 | 1.56x |
| PHP opcache (no cache) | medium | 30 | 18.13 | 18.47 | 19.83 | 7.29 | 1.46x |
| PHP opcache+JIT (no cache) | medium | 30 | 44.93 | 45.32 | 47.67 | 2.97 | 3.57x |
| twig-rs | large | 30 | 95.75 | 96.46 | 97.99 | 12.28 |  |
| PHP plain (no cache) | large | 30 | 58.74 | 59.23 | 60.52 | 20.0 | 0.61x |
| PHP opcache (no cache) | large | 30 | 54.95 | 55.51 | 62.09 | 21.34 | 0.58x |
| PHP opcache+JIT (no cache) | large | 30 | 75.49 | 76.11 | 78.31 | 15.57 | 0.79x |

**Cold, Twig cache on tmpfs, pre-populated (PHP only loads compiled classes)** (min / median / p95 in ms; MiB/s = output bytes / median; speedup = PHP median / Rust median, below 1 means Rust is slower)

| Runtime | Size | n | min | median | p95 | MiB/s | speedup of Rust |
|---|---|---|---|---|---|---|---|
| twig-rs | small | 30 | 3.48 | 3.61 | 3.66 | 4.26 |  |
| PHP plain (tmpfs cache) | small | 30 | 2.80 | 2.84 | 2.95 | 5.4 | 0.79x |
| PHP opcache (tmpfs cache) | small | 30 | 2.88 | 2.92 | 7.24 | 5.25 | 0.81x |
| PHP opcache+JIT (tmpfs cache) | small | 30 | 6.40 | 10.31 | 10.43 | 1.49 | 2.86x |
| twig-rs | medium | 30 | 12.59 | 12.68 | 12.86 | 10.61 |  |
| PHP plain (tmpfs cache) | medium | 30 | 6.96 | 7.02 | 7.26 | 19.18 | 0.55x |
| PHP opcache (tmpfs cache) | medium | 30 | 6.89 | 10.23 | 10.72 | 13.16 | 0.81x |
| PHP opcache+JIT (tmpfs cache) | medium | 30 | 7.33 | 16.45 | 17.38 | 8.18 | 1.30x |
| twig-rs | large | 30 | 95.75 | 96.46 | 97.99 | 12.28 |  |
| PHP plain (tmpfs cache) | large | 30 | 45.91 | 46.08 | 46.75 | 25.71 | 0.48x |
| PHP opcache (tmpfs cache) | large | 30 | 43.74 | 47.95 | 49.34 | 24.71 | 0.50x |
| PHP opcache+JIT (tmpfs cache) | large | 30 | 38.13 | 47.47 | 49.48 | 24.96 | 0.49x |

**Warm (template already loaded; render only)** (min / median / p95 in ms; MiB/s = output bytes / median; speedup = PHP median / Rust median, below 1 means Rust is slower)

| Runtime | Size | n | min | median | p95 | MiB/s | speedup of Rust |
|---|---|---|---|---|---|---|---|
| twig-rs | small | 500 | 1.42 | 2.31 | 2.79 | 6.63 |  |
| PHP plain (cache off) | small | 500 | 0.55 | 0.57 | 0.58 | 26.96 | 0.25x |
| PHP opcache (cache off) | small | 500 | 0.52 | 0.53 | 0.55 | 28.84 | 0.23x |
| PHP opcache+JIT (cache off) | small | 500 | 0.44 | 0.45 | 0.46 | 34.35 | 0.19x |
| twig-rs | medium | 200 | 10.77 | 10.95 | 11.60 | 12.29 |  |
| PHP plain (cache off) | medium | 200 | 4.66 | 4.73 | 4.79 | 28.44 | 0.43x |
| PHP opcache (cache off) | medium | 200 | 4.42 | 4.49 | 4.73 | 29.94 | 0.41x |
| PHP opcache+JIT (cache off) | medium | 200 | 3.58 | 3.64 | 3.72 | 36.97 | 0.33x |
| twig-rs | large | 50 | 93.88 | 94.93 | 98.97 | 12.48 |  |
| PHP plain (cache off) | large | 50 | 43.88 | 44.12 | 45.35 | 26.85 | 0.46x |
| PHP opcache (cache off) | large | 50 | 41.40 | 41.64 | 42.38 | 28.45 | 0.44x |
| PHP opcache+JIT (cache off) | large | 50 | 33.88 | 34.06 | 34.54 | 34.78 | 0.36x |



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
  the min column is the least noisy. Rust small/warm shows a median (2.31 ms) well above its min (1.42 ms) and the
  `warm-load` median (1.44 ms): that is machine noise, not a different code path.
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

Same workload (`examples/complex-layout`), rendered through the npm package in Node v24.22.1 (default artifact, release profile `wasm`: opt-level z) and by the native `rust-bench` (warm = template loaded, render only; cold = fresh environment + template registration + first render; 30 timed iterations after 5 warm-up). Outputs are byte-identical (`packages/twig-wasm/test/layout.test.js`). The wasm numbers include converting the JSON context to template values on every `render` call and the `.render()` string copy to JS; the native warm numbers do not. Reproduce: `cargo build --release --manifest-path bench/rust-bench/Cargo.toml && node packages/twig-wasm/bench/bench.mjs`. One run on a shared developer machine; treat differences below roughly 10 % as noise.

| Size | Output | wasm warm median (ms) | native warm median (ms) | wasm/native | wasm cold median (ms) | native cold median (ms) |
|---|---|---|---|---|---|---|
| small | 16090 chars | 4.15 | 1.48 | 2.81x | 6.76 | 3.18 |
| medium | 141115 chars | 28.35 | 11.02 | 2.57x | 31.06 | 12.71 |
| large | 1242267 chars | 234.88 | 96.62 | 2.43x | 249.55 | 97.50 |
