# Performance log: warm render of the interpreter

Goal (from the benchmark finding in `docs/benchmarks.md`): warm render at least 2x faster than PHP Twig with
opcache on the complex-layout workload, output unchanged. All steps keep `bench/verify.sh` byte-identity, the
conformance ratchet and `cargo test --workspace` green. Numbers are warm medians in ms
(`bench/run.sh`, same machine, load average about 2); PHP opcache for reference: 0.53 / 4.44 / 42.15.

Full `bench/run.sh` medians (ms):

| Stage | small | medium | large |
|---|---|---|---|
| Baseline (`bench/results` before this work) | 2.31 | 10.95 | 94.93 |
| After this work (full `bench/run.sh` at `b1e8bef`, `bench/results/latest.json`) | 0.38 | 3.22 | 28.11 |
| PHP opcache, same run | 0.53 | 4.45 | 41.57 |

Per-stage medians from the quick harness (`SIZES=... bench/run.sh`-style single warm runs, a few repetitions on a
machine with other load, so about 5 % noise; the rebase onto upstream added a little overhead, e.g. step
counting, which is why the last row is not lower than the one before):

| Stage | small | medium | large |
|---|---|---|---|
| Baseline | 2.31 | 10.96 | 94.5 |
| Node cache, borrowed keys, COW context, inline escape print | | 6.29 | 53.9 |
| Lowered calls (filters, functions, tests) | | 5.71 | 49.3 |
| `for` loop rewrite, closure scope reuse | | 5.22 | 38.9 |
| Macro lowering, constant arrays, `number_format` | 0.83 | 4.08 | 31.45 |
| Boxed `Error`, `peek` borrowing, capture hints | | 3.62 | 29.28 |
| Array-miss fast path, `set` lowering, attribute borrowing, snapshot-free `for` | | | 27.3 |
| Rebased on upstream (assignment/destructuring, step limits), `Error` re-boxed | 0.65 | 3.46 | 28.4 |
| `yield_block` no longer clones the block body (and its node cache) | 0.54 | 3.29 | 28.5 |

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
  variable and constant-key attribute chains by reference; the in-house `FoldState` hasher (`docs/hashing.md`) replaces SipHash.
* **Inline auto-escape print.** The `escape` filter is tagged `Builtin::Escape`; `{{ expr }}` escapes straight
  into the output buffer (`escape_html_into`).
* **`for` loops.** Interned `loop` keys, the `loop` array updated in place, and a conservative static scan
  (`loop_scan.rs`) that proves when nothing can observe `_parent`/`_seq`/`loop.parent`; those loops skip the
  context snapshot and restore only what PHP would (`tests/loop_lowering.rs` pins the semantics).
* **Closures, macros.** Spare scope reuse for arrow functions, macro keys/hints precomputed, positional-only fast
  path in argument planning, output capacity hints.
* **Natives.** `run_fast` for positional calls with statically valid arguments; `number_format`/`round` without
  re-parsing; `Error` boxed (a `Result<Value, Error>` went from 120 to 24 bytes; upstream's own shrink to 104 bytes was not enough, `size_tests` now guards it).
* **Includes without block tables.** Templates without blocks or `use` share the caller's table.
* **Block display.** `yield_block` cloned the whole block body for every display, which also discarded the
  node cache so the body was re-lowered each time. It now borrows the body: allocations per small render went
  from 8023 to 3969 and the small page from 0.65 to 0.54 ms. Found by profiling the small page (`DATA=small`).

## What remains (measured, not done)

* Per-call fixed costs: a macro call still performs about 10 allocations (measured: 20016 allocations for 2000
  calls of an empty macro in a loop): the argument array (3), the call plan (1), the macro context (3), the
  result (1 to 2). The small page profile is flat (no function above 5 % self time).
* Hot natives still allocate per call (striptags, escape js/html_attr, title, slice, join, nl2br).
* `Value` is 24 bytes; 16 would reduce copying everywhere.
* A different execution model (compile lowered nodes to closures or a flat IR, resolve variables to slots) would
  remove the remaining dispatch and hashing cost; the profile suggests that, not more micro-fixes, is the way to
  reach 2x over opcache.
