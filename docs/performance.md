# Performance log: warm render of the interpreter

Warm render went from 2.31 / 10.95 / 94.93 ms to 0.38 / 3.22 / 28.11 ms (small / medium / large), now 1.38x to 1.48x
faster than PHP opcache. The goal of 2x over opcache is **not reached**; section 5 lists what remains.

| Item | Value |
|---|---|
| Goal | warm render >= 2x faster than PHP Twig with opcache, complex-layout workload, output unchanged (see [benchmarks.md](benchmarks.md)) |
| Gates for every step | `bench/verify.sh` byte-identity, conformance ratchet, `cargo test --workspace` |
| Unit | warm medians in ms, benchmark runs on the same machine, load average about 2 |
| PHP opcache reference (quick-harness runs) | 0.53 / 4.44 / 42.15 |

## 1. Result (full benchmark run)

| Stage | small | medium | large |
|---|---|---|---|
| Baseline (`bench/results` before this work) | 2.31 | 10.95 | 94.93 |
| After this work (`b1e8bef`, `bench/results/latest.json`) | 0.38 | 3.22 | 28.11 |
| PHP opcache, same run | 0.53 | 4.45 | 41.57 |

## 2. Step by step (quick harness)

Single warm runs, a few repetitions on a machine with other load: about 5 % noise. The rebase onto upstream added
a little overhead (step counting), which is why its row is not lower than the one before. Empty cell = not measured.

| # | Stage | small | medium | large |
|---|---|---|---|---|
| 0 | Baseline | 2.31 | 10.96 | 94.5 |
| 1 | Node cache, borrowed keys, COW context, inline escape print | | 6.29 | 53.9 |
| 2 | Lowered calls (filters, functions, tests) | | 5.71 | 49.3 |
| 3 | `for` loop rewrite, closure scope reuse | | 5.22 | 38.9 |
| 4 | Macro lowering, constant arrays, `number_format` | 0.83 | 4.08 | 31.45 |
| 5 | Boxed `Error`, `peek` borrowing, capture hints | | 3.62 | 29.28 |
| 6 | Array-miss fast path, `set` lowering, attribute borrowing, snapshot-free `for` | | | 27.3 |
| 7 | Rebased on upstream (assignment/destructuring, step limits), `Error` re-boxed | 0.65 | 3.46 | 28.4 |
| 8 | `yield_block` no longer clones the block body (and its node cache) | 0.54 | 3.29 | 28.5 |

```mermaid
flowchart LR
    A["Baseline<br/>94.5 ms"] --> B["Node cache, COW ctx<br/>53.9"]
    B --> C["Lowered calls<br/>49.3"]
    C --> D["for rewrite<br/>38.9"]
    D --> E["Macros, consts<br/>31.45"]
    E --> F["Boxed Error, peek<br/>29.28"]
    F --> G["Miss fast path<br/>27.3"]
    G --> H["Rebase, yield_block<br/>28.5"]
```

Large page, warm median in ms (quick harness) after steps 0 to 6; last node = steps 7 and 8 (28.4, 28.5).

## 3. Profiling method

| Tool | Detail |
|---|---|
| `perf` | not available on the host |
| `bench/rust-bench` feature `prof` | SIGPROF handler walking frame pointers, symbolised with `addr2line` |
| `bench/rust-bench` feature `alloc-count` | allocations per render |
| Build flags | `RUSTFLAGS="-C force-frame-pointers=yes -g"` |
| Finding | profile is flat: no function above 5 % self time; cost is many small things per node (allocation, `Arc` clones, hashing, name lookups), so the fixes are structural |

## 4. What helped (roughly in order of effect)

| Change | What it does |
|---|---|
| Lowered node cache | `Node` carries a lazily filled `NodeCache` (typed, ignored by Clone/PartialEq/Debug, cleared by mutators). `runtime/interp/lower.rs` derives on first visit what the interpreter used to recompute: interned keys, resolved callables, escape plan, macro signature, `for` keys, constant arrays, arrow definitions. Used by names, attributes, filters, functions, tests, macro calls, `set` |
| Copy-on-write context | `Scope.ctx` is `Arc<Array>`; includes, loops and macro calls share instead of cloning; `with ... only` reuses the `with` array |
| Borrowed lookups | `KeyRef` hashes like `Key` (lookups by `&str` never allocate); `peek()` evaluates variable and constant-key attribute chains by reference; in-house `FoldState` hasher ([hashing.md](hashing.md)) replaces SipHash |
| Inline auto-escape print | `escape` filter tagged `Builtin::Escape`; `{{ expr }}` escapes straight into the output buffer (`escape_html_into`) |
| `for` loops | interned `loop` keys, `loop` array updated in place, conservative static scan (`loop_scan.rs`) proving nothing observes `_parent`/`_seq`/`loop.parent`; such loops skip the context snapshot and restore only what PHP would (`tests/loop_lowering.rs` pins the semantics) |
| Closures, macros | spare scope reuse for arrow functions, macro keys/hints precomputed, positional-only fast path in argument planning, output capacity hints |
| Natives | `run_fast` for positional calls with statically valid arguments; `number_format`/`round` without re-parsing; `Error` boxed: `Result<Value, Error>` 120 -> 24 bytes (upstream's own shrink to 104 bytes was not enough; `size_tests` guards it) |
| Includes without block tables | templates without blocks or `use` share the caller's table |
| Block display | `yield_block` cloned the block body per display and discarded the node cache (re-lowered every time). Now borrowed: allocations per small render 8023 -> 3969, small page 0.65 -> 0.54 ms. Found by profiling `DATA=small` |

## 5. What remains (measured, not done)

| Item | Number / note |
|---|---|
| Macro call fixed cost | about 10 allocations per call (20016 for 2000 calls of an empty macro in a loop): argument array 3, call plan 1, macro context 3, result 1 to 2 |
| Hot natives allocate per call | striptags, escape js/html_attr, title, slice, join, nl2br |
| `Value` size | 24 bytes; 16 would reduce copying everywhere |
| Execution model | compiling lowered nodes to closures or a flat IR with variable slots would remove remaining dispatch and hashing cost; the flat profile suggests this, not more micro-fixes, is the way to 2x over opcache |
