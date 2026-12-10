# WASM artifact size

Default variant: 315 002 B gzip (plan target <= 350 KB, met with about 35 KB headroom), down from 871 207 B. `minimal` is
289 799 B gzip and **misses** its 150 KB target by about 140 KB (floor explained in section 5). `full` is 521 219 B.

| Item | Value |
|---|---|
| Build | Cargo wasm build profile (opt-level z, fat LTO, 1 codegen unit, `panic = "abort"`), then `wasm-bindgen --target web`, then `wasm-opt -Oz` |
| Compression | gzip level 9 |
| CI check | `cargo xtask wasm-size-check` enforces the ceilings in `tools/wasm-size.budget` |
| Breakdown | Size breakdown is available from the wasm analysis tooling (twiggy) |
```mermaid
flowchart LR
    A["cargo build<br/>profile wasm"] --> B["wasm-bindgen<br/>--target web"] --> C["wasm-opt -Oz"] --> D["gzip -9"] --> E["cargo xtask wasm-size-check<br/>vs wasm-size.budget"]
```

## 1. Variants

Sizes below are the current ones (after the call-plan, host-limit and wasm-option work); the "recorded earlier" column
is what this file stated before that work.

| Variant (npm entry) | Cargo features of `twig-wasm` | raw (B) | gzip -9 (B) | gzip earlier (B) | plan target | status |
|---|---|---|---|---|---|---|
| `default` (`twig-wasm`) | `date` (jiff code, **no** tz database; host-supplied via `tzdata`) | 733 924 | **315 002** | 330 791 (raw 748 668) | <= 350 KB | **met** (about 35 KB headroom) |
| `minimal` (`twig-wasm/minimal`) | none: no `date`, no charset tables | 676 168 | **289 799** | 275 564 (raw 642 374) | <= 150 KB | **missed by 140 KB** (section 5) |
| `full` (`twig-wasm/full`) | `tzdb` + `encoding`: compiled-in IANA database and `encoding_rs` tables | 1 144 314 | **521 219** | 537 747 (raw 1 163 023) | none | opt-in, everything on |
| `tzdata.bin` (`twig-wasm/tzdata.bin`) | not wasm: TZif pack of all zones, fetched on demand by `default` | 220 934 | 57 025 | n/a | n/a | loaded only when a non-UTC zone is used |

Against the earlier column: default -15.8 KB, full -16.5 KB, minimal +14.2 KB gzip; not attributed to single changes.

Before the size work (`fancy-regex` + `regex-syntax` with full Unicode tables, tz database and `encoding_rs` always on):
default 2 084 802 B raw / **871 207 B** gzip, minimal 1 571 604 B / **611 279 B**.

## 2. What each step cost (gzip -9, bytes)

Step rows were measured before rebasing onto the interpreter perf work, which shrank every variant by about 7-8 KB.

| Step | minimal | default |
|---|---|---|
| start (fancy-regex stack, bundled tz + encoding in default) | 611 279 | 871 207 |
| engine with **no** `matches` backend at all (measured floor) | 271 296 | 531 516 |
| + compact in-house PCRE matcher (`runtime::pcre::compact`) | **281 815** (+10 519) | 542 210 |
| default: tz database no longer bundled (host-supplied TZif), + tzif parsing/provider code | n/a | 337 577 (329 883 after the rebase) |
| for reference: `date` + compiled-in tz database (`tzdb`) | n/a | 400 700 (the database costs ~63 KB) |
| for reference: `encoding` (encoding_rs tables) on minimal | 425 749 (**+144 KB**) | |

## 3. What each variant lacks

| Variant | Lacks / has |
|---|---|
| `minimal` | no `date` filter/function/`date_modify`/DateTime values; no `convert_encoding`; charsets other than UTF-8 are not decoded/encoded (the `charset` option is accepted and only drives the escaper) |
| `default` | everything in `minimal` plus the date family. Always work: `UTC`, fixed offsets (`+02:00`), the 22 abbreviations PHP resolves without a database (`CET`, `EST`, ...). No `convert_encoding`, no non-UTF-8 charsets |
| `full` | the previous default: IANA database compiled in, `convert_encoding`, GBK/GB18030/Big5/Shift_JIS/... charsets |
| all wasm variants | `matches` runs on the compact PCRE matcher (section 4), as every native build does; `fancy-regex` is no longer a dependency of any crate |

IANA zone names (`Europe/Paris`) in `default` need data:

| Way to supply | Detail |
|---|---|
| `createTwig({ timezone: "Europe/Paris" })` | any non-UTC `timezone` option fetches/reads `dist/tzdata.bin` |
| `createTwig({ tzdata: true })` | same: 57 KB gzip, TZif data for every zone, parsed lazily per zone and cached |
| `tzdata` as pack bytes or `(zone) => Uint8Array \| null` | for example `Intl`-independent data from your own tz package |
| Without data | zone name fails with PHP's `Unknown or bad timezone (X)` plus a hint |
| Lifetime | a provider stays installed for the life of the wasm instance |

## 4. The regex backend

`matches` is `preg_match`. `fancy-regex` + `regex-syntax` + `regex_automata` + `aho_corasick` with their Unicode
tables cost about 340 KB gzip, which is why they were replaced by
`crates/twig/src/runtime/pcre/compact/`: about 20 KB of wasm. The compact matcher is the only engine, natively too;
the `pcre-fancy` feature that kept `fancy-regex` as an alternative was removed before 0.1.0 (`898a995`).

```mermaid
flowchart LR
    P["pattern"] --> A["parser"] --> B["compiler to small instruction set"] --> C["backtracking executor<br/>explicit heap stack"]
    C --> D["match / Backtrack limit exhausted"]
```

| Property | Detail |
|---|---|
| Executor | explicit heap stack: no recursion except lookarounds and atomic groups, so no stack overflow on long subjects |
| Semantics | PCRE priority order: lazy/possessive quantifiers, atomic groups, lookahead, fixed-length lookbehind (per top-level alternative, as PCRE) and backreferences behave like PHP |
| Budget | counts backtracks; defaults to `pcre.backtrack_limit` (1 000 000); `(*LIMIT_MATCH=n)` honoured; catastrophic patterns fail with `Backtrack limit exhausted` |
| Supported | literals, `. ^ $`, classes with ranges, `\d \D \w \W \s \S \h \H \v \V`, POSIX `[[:alpha:]]`, `\p{L Lu Ll N Nd Han}`, `* + ? {n,m}` greedy/lazy/possessive, capture, named, `(?:)`, `(?>)`, `(?=)`, `(?!)`, `(?<=)`, `(?<!)`, inline flags `(?imsx-imsx)` and `(?i:...)`, `(?#...)`, `\b \B \A \z \Z`, `\1`, `\g{n}`, `\g{-n}`, `\k<name>`, `\Q..\E`, `\xhh`, `\x{..}`, octal, `(*FAIL)`, modifiers `i m s x u D U S A` |

Differences from `fancy-regex`, the engine it replaced (all deliberate, none silent):

| Difference | Detail |
|---|---|
| Unicode tables from `core` | `\d` exact; `\w` = `Alphabetic` + `\d` + `_` + the common combining-mark blocks (a few obscure marks differ); case-insensitive matching uses simple case mapping (equals Unicode simple folding except a few dozen exotic characters); `\p{...}` only `L Lu Ll N Nd Han` (`L` also counts letter-numbers and a few marks); other properties and scripts are `NotImplemented`, never approximated |
| Stricter, like PCRE | `a{2,1}` and variable-length lookbehind (`(?<=a+)b`) are compile errors (fancy-regex accepts both); error texts follow PCRE (`... at offset N`) |
| No linear-time guarantee | patterns without backreferences/lookaround ran in linear time on `fancy-regex`; the compact engine backtracks, so `(?:a\|b)*c` on a 400 KB subject can exhaust the 1 000 000 budget. PHP without JIT does the same |
| Unchanged | recursion, conditionals, branch reset, `\R \X \C \G \K`, verbs other than `(*FAIL)`, newline conventions are `NotImplemented`; `$` matches only at the very end (not before a final newline) unless `m` |
| `LIMIT_MATCH` step counts | differ from PCRE; only the existence of the error is faithful for small limits (see `docs/parity.md`) |

Safeguards:

| Check | What it covers |
|---|---|
| `compact/tests.rs` | unit tests |
| `pcre/tests.rs` | delimiters, modifiers, leading settings and the backtrack budget through the `matches` entry point |
| `fuzz/` target `pcre` | arbitrary patterns and subjects (cargo-fuzz, run by hand) |
| `cargo test -p twig-rs`, `cargo test -p twig-rs --all-features` | default set, all features |
| `cargo run -p twig-conformance --bin conformance` | all 483 fixtures on the compact matcher |
| wasm conformance variant | the same fixtures through the wasm build; `packages/twig-wasm/test/regex.test.js` checks lookaround, backreferences, the PCRE-style errors and the backtrack limit |

## 5. Floor: why `minimal` stays above 150 KB

With no `matches` backend the minimal artifact is still 271 KB gzip (634 KB raw; measured before the perf rebase; the
compact matcher costs about 10 KB of today's 275 KB). The bytes are flat: 6 500 functions, the 45 largest each < 1 %.

| Component | Raw size |
|---|---|
| `twig_rs` code | ~340 KB: interpreter 75 KB, core filters 38 KB, AST node impls 22 KB, compact regex 20 KB, `value::key` 19 KB, natives 17 KB, parser 12 KB, ... |
| `core` + `alloc` | ~155 KB: formatting incl. float printing (`dragon`/`grisu`) 14 KB, `str` case mapping, hashbrown 29 KB |
| Data segments | ~76 KB |
| `js_sys`/`wasm_bindgen`/`twig_wasm` glue | ~57 KB |

Reaching 150 KB gzip would mean removing about 130 KB gzip of the engine (about half of the filters, the sandbox,
macros, ...), i.e. cutting features, which this work does not do. Measured floor: **~265-275 KB** for the full Twig 3.31
engine without date/charsets.

## 6. Tried and not kept

| Attempt | Result |
|---|---|
| `wasm-opt` variants on default (bytes gzip) | `-Oz` 337 388, `--converge` 337 300, `--gufa` 337 831, `-O3` 337 925, `-Os` 336 838, `--inlining-optimizing` 337 665: within 0.2 %, `-Oz` stays |
| `--remap-path-prefix` (shorter panic paths) | -30 B |
| `-C llvm-args=-inline-threshold=0` | +200 B |
| opt-level s/3; `fancy-regex` without `unicode`/`perf` (measured earlier) | worse, or changes `/u` semantics |
| `-Zbuild-std` with `panic_immediate_abort`, `-Zlocation-detail=none` | not possible on stable |

Possible follow-ups that would pay (not done): split the 144 KB `encoding_rs` tables of `full` into an optional side module
(`full` is opt-in already); lazy chunks of the filter registry; replacing `core::fmt` float printing.

## 7. Budget

`tools/wasm-size.budget` holds the ceilings checked by CI:

| Variant | Ceiling |
|---|---|
| `default` | 350 000 B: the plan budget itself (315 KB measured) |
| `minimal` | 292 000 B: regression ceiling just above the measured size, because the plan target is not met |
| `full` | 564 000 B: regression ceiling, because no plan target exists |
