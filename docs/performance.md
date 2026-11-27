# Performance log: warm render of the interpreter

Goal (from the benchmark finding in `docs/benchmarks.md`): warm render at least 2x faster than PHP Twig with
opcache on the complex-layout workload, output unchanged. All steps keep `bench/verify.sh` byte-identity, the
conformance ratchet and `cargo test --workspace` green. Numbers are warm medians in ms
(`bench/run.sh`, same machine, load average about 2); PHP opcache for reference: 0.53 / 4.44 / 42.15.

| Stage | small | medium | large |
|---|---|---|---|
| Baseline (`bench/results` before this work) | 2.31 | 10.95 | 94.93 |
| After this work (full `bench/run.sh`) | 0.63 | 3.55 | 29.75 |

Profiling: there is no `perf` on the host, so `bench/rust-bench` has a `prof` feature (a SIGPROF handler walking
frame pointers, symbolised with `addr2line`) and an `alloc-count` feature (allocations per render). Build with
`RUSTFLAGS="-C force-frame-pointers=yes -g"`. The profile is flat: no function above 5 % self time. The cost was
many small things per node (allocation, `Arc` clones, hashing, name lookups), so the fixes are structural.

## What helped (roughly in order of effect)

* **Lowered node cache.** `Node` carries a lazily filled `NodeCache` (typed, ignored by Clone/PartialEq/Debug,
  cleared by mutators). `runtime/interp/lower.rs` derives, on first visit, the per-node data the interpreter used
  to recompute (interned keys, resolved callables, escape plan, macro signature, `for` keys, constant arrays,
  arrow definitions). Names, attributes, filters, functions, tests, macro calls and `set` use it.
* **Copy-on-write context.** `Scope.ctx` is `Arc<Array>`; includes, loops and macro calls share instead of
  cloning arrays. `with ... only` reuses the `with` array.
* **Borrowed lookups.** `KeyRef` hashes like `Key` so array lookups by `&str` never allocate; `peek()` evaluates
  variable and constant-key attribute chains by reference; foldhash replaces SipHash.
* **Inline auto-escape print.** The `escape` filter is tagged `Builtin::Escape`; `{{ expr }}` escapes straight
  into the output buffer (`escape_html_into`).
* **`for` loops.** Interned `loop` keys, the `loop` array updated in place, and a conservative static scan
  (`loop_scan.rs`) that proves when nothing can observe `_parent`/`_seq`/`loop.parent`; those loops skip the
  context snapshot and restore only what PHP would (`tests/loop_lowering.rs` pins the semantics).
* **Closures, macros.** Spare scope reuse for arrow functions, macro keys/hints precomputed, positional-only fast
  path in argument planning, output capacity hints.
* **Natives.** `run_fast` for positional calls with statically valid arguments; `number_format`/`round` without
  re-parsing; `Error` boxed (a `Result<Value, Error>` went from 120 to 24+ bytes).
* **Includes without block tables.** Templates without blocks or `use` share the caller's table.

## What remains (measured, not done)

* Per-call fixed costs: a macro call still performs about a dozen small allocations (argument array, plan,
  context, capture buffer, `Markup`); `include` about the same. These dominate the small page.
* Hot natives still allocate per call (striptags, escape js/html_attr, title, slice, join, nl2br).
* `Value` is 24 bytes; 16 would reduce copying everywhere.
* A different execution model (compile lowered nodes to closures or a flat IR, resolve variables to slots) would
  remove the remaining dispatch and hashing cost; the profile suggests that, not more micro-fixes, is the way to
  reach 2x over opcache.
