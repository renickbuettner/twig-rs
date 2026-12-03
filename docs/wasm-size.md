# WASM artifact size

Measured with `tools/wasm-build.sh` (profile `wasm`: opt-level z, fat LTO, 1 codegen unit, `panic = "abort"`, then
`wasm-bindgen --target web` and `wasm-opt -Oz`), gzip level 9. `tools/wasm-size-check.sh` enforces the ceilings in
`tools/wasm-size.budget` in CI; `tools/wasm-analyze.sh [variant]` prints the breakdown (twiggy).

## Variants

| Variant (npm entry) | Cargo features of `twig-wasm` | raw | gzip -9 | plan target | status |
|---|---|---|---|---|---|
| `default` (`twig-wasm`) | `date` (jiff code, **no** tz database; host-supplied via `tzdata`) | 748 243 B | **329 883 B** (330 791 B after the cache, loader, derive, ordmap and hashing work) | <= 350 KB | **met** (20 KB headroom) |
| `minimal` (`twig-wasm/minimal`) | none: no `date`, no charset tables | 642 273 B | **274 935 B** | <= 150 KB | **missed by 125 KB** (see "Floor") |
| `full` (`twig-wasm/full`) | `tzdb` + `encoding`: compiled-in IANA database and `encoding_rs` tables | 1 162 785 B | **536 516 B** | none | opt-in, everything on |
| `tzdata.bin` (`twig-wasm/tzdata.bin`) | not wasm: TZif pack of all zones, fetched on demand by `default` | 220 934 B | 57 025 B | n/a | loaded only when a non-UTC zone is used |

Before this work (`fancy-regex` + `regex-syntax` with full Unicode tables, tz database and `encoding_rs` always on):
default 2 084 802 B raw / **871 207 B** gzip, minimal 1 571 604 B / **611 279 B**.

What was paid for each step (gzip -9; the step rows were measured before rebasing onto the interpreter perf work, which
shrank every variant by about 7-8 KB, the headline table above is after it):

| Step | minimal | default |
|---|---|---|
| start (fancy-regex stack, bundled tz + encoding in default) | 611 279 | 871 207 |
| engine with **no** `matches` backend at all (measured floor) | 271 296 | 531 516 |
| + compact in-house PCRE matcher (`runtime::pcre::compact`) | **281 815** (+10 519) | 542 210 |
| default: tz database no longer bundled (host-supplied TZif), + tzif parsing/provider code | n/a | 337 577 (329 883 after the rebase) |
| for reference: `date` + compiled-in tz database (`tzdb`) | n/a | 400 700 (the database costs ~63 KB) |
| for reference: `encoding` (encoding_rs tables) on minimal | 425 749 (**+144 KB**) | |

## What each variant lacks

- **`minimal`**: no `date` filter/function/`date_modify`/DateTime values, no `convert_encoding`, charsets other than UTF-8
  are not decoded/encoded (the `charset` option is accepted and only drives the escaper).
- **`default`**: everything in `minimal` plus the date family. Timezones: `UTC`, fixed offsets (`+02:00`) and the 22
  abbreviations PHP resolves without a database (`CET`, `EST`, ...) always work. **IANA names** (`Europe/Paris`) need
  data: `createTwig({ timezone: "Europe/Paris" })` (any non-UTC `timezone` option) and `createTwig({ tzdata: true })`
  fetch/read `dist/tzdata.bin` (57 KB gzip, TZif data for every zone, parsed lazily per zone and cached). `tzdata` may
  also be the pack bytes or a function `(zone) => Uint8Array | null` (for example `Intl`-independent data from your own
  tz package). Without data a zone name fails with PHP's `Unknown or bad timezone (X)` plus a hint. A provider stays
  installed for the life of the wasm instance. No `convert_encoding`, no non-UTF-8 charsets (as `minimal`).
- **`full`**: the previous default: IANA database compiled in, `convert_encoding`, GBK/GB18030/Big5/Shift_JIS/... charsets.
- **All wasm variants** run `matches` on the compact PCRE matcher, not on `fancy-regex` (see below). Native builds keep
  `fancy-regex` only with the opt-in Cargo feature `pcre-fancy` (not a default any more; all wasm builds already use `default-features = false`, so their size is unchanged).

## The regex backend

`matches` is `preg_match`. `fancy-regex` + `regex-syntax` + `regex_automata` + `aho_corasick` with their Unicode tables
cost about 340 KB gzip. `pcre-fancy` is off by default (and in every wasm build), which selects
`crates/twig/src/runtime/pcre/compact/`: a parser, a compiler to a small instruction set and a backtracking executor
with an explicit heap stack (no recursion except lookarounds and atomic groups, so no stack overflow on long subjects),
about 20 KB of wasm. It implements PCRE priority order, so lazy/possessive quantifiers, atomic groups, lookahead,
fixed-length lookbehind (per top-level alternative, as PCRE) and backreferences behave like PHP; the budget counts
backtracks and defaults to `pcre.backtrack_limit` (1 000 000, `(*LIMIT_MATCH=n)` honoured), so catastrophic patterns
fail with `Backtrack limit exhausted`.

Supported: literals, `. ^ $`, classes with ranges, `\d \D \w \W \s \S \h \H \v \V`, POSIX `[[:alpha:]]`, `\p{L Lu Ll N Nd
Han}`, `* + ? {n,m}` greedy/lazy/possessive, capture, named, `(?:)`, `(?>)`, `(?=)`, `(?!)`, `(?<=)`, `(?<!)`, inline flags
`(?imsx-imsx)` and `(?i:...)`, `(?#...)`, `\b \B \A \z \Z`, `\1`, `\g{n}`, `\g{-n}`, `\k<name>`, `\Q..\E`, `\xhh`,
`\x{..}`, octal, `(*FAIL)`, modifiers `i m s x u D U S A` as before.

Differences from the native `fancy-regex` engine (all deliberate, none silent):

- **Unicode tables come from `core`**, not `regex-syntax`: `\d` is exact; `\w` is `Alphabetic` + `\d` + `_` + the common
  combining-mark blocks (a few obscure marks differ); case-insensitive matching uses simple case mapping (equals
  Unicode simple folding except for a few dozen exotic characters); `\p{...}` supports only `L Lu Ll N Nd Han`
  (`L` also counts letter-numbers and a few marks). Other properties and scripts are `NotImplemented`, never approximated.
- **Stricter, like PCRE**: `a{2,1}` and variable-length lookbehind (`(?<=a+)b`) are compile errors (fancy-regex accepts
  both). Error texts follow PCRE (`... at offset N`) rather than the regex crate.
- **No linear-time guarantee**: patterns without backreferences/lookaround run on `fancy-regex` natively in linear time;
  the compact engine backtracks, so a pattern such as `(?:a|b)*c` on a 400 KB subject can exhaust the 1 000 000
  backtrack budget where native succeeds. This is also what PHP without JIT does.
- Same as native: recursion, conditionals, branch reset, `\R \X \C \G \K`, verbs other than `(*FAIL)`, newline
  conventions are `NotImplemented`; `$` matches only at the very end (not before a final newline) unless `m`.
- The `LIMIT_MATCH` step counts differ from both PCRE and the native engines (only the existence of the error is
  faithful for small limits), as already documented in `docs/parity.md`.

Safeguards: `compact/tests.rs` (unit), `pcre/differential.rs` (a 70 pattern x 31 subject grid compared with
`fancy-regex` in every `cargo test`), `cargo test -p twig-rs` (the default set, compact matcher), `cargo test -p twig-rs --all-features`
and `cargo run -p twig-conformance --bin conformance` (all 483 fixtures on the compact matcher; `--features pcre-fancy` runs them on `fancy-regex`),
the wasm conformance variant (compiled without `fancy-regex`; `packages/twig-wasm/test/regex.test.js` fails if it were
linked, because it relies on the stricter PCRE errors).

## Floor: why `minimal` stays above 150 KB

With no `matches` backend at all the minimal artifact is still 271 KB gzip (634 KB raw; measured before the perf rebase, the compact matcher costs ~10 KB of today's 275 KB). The bytes are flat, not a few
big items (6 500 functions; the 45 largest are < 1 % each): `twig_rs` code ~340 KB raw (interpreter 75 KB, core filters
38 KB, AST node impls 22 KB, compact regex 20 KB, `value::key` 19 KB, natives 17 KB, parser 12 KB, ...), `core` + `alloc`
~155 KB (formatting incl. float printing `dragon`/`grisu` 14 KB, `str` case mapping, hashbrown 29 KB), data segments
~76 KB, `js_sys`/`wasm_bindgen`/`twig_wasm` glue ~57 KB. Reaching 150 KB gzip would mean removing roughly 130 KB gzip of
the engine itself (about half of the filters, the sandbox, macros, ...), i.e. cutting features, which this work does
not do. The measured floor is therefore **~265-275 KB** for the full Twig 3.31 engine without date/charsets.

## Tried and not kept

`wasm-opt` variants on the default artifact (`-Oz` 337 388 B, `--converge` 337 300, `--gufa` 337 831, `-O3` 337 925, `-Os`
336 838, `--inlining-optimizing` 337 665): within 0.2 %, `-Oz` stays. `--remap-path-prefix` (shorter panic paths):
-30 B. `-C llvm-args=-inline-threshold=0`: +200 B. opt-level s/3 and `fancy-regex` without `unicode`/`perf` (measured
earlier) are worse or change `/u` semantics. Not possible on stable: `-Zbuild-std` with `panic_immediate_abort`,
`-Zlocation-detail=none`.
Possible follow-ups that would pay (not done): split the 144 KB `encoding_rs` tables of `full` into an optional side
module (`full` is opt-in already); lazy chunks of the filter registry; replacing `core::fmt` float printing.

## Budget

`tools/wasm-size.budget` holds the ceilings checked by CI: `default` is the plan budget itself (350 000 B, 330 KB measured), `minimal` and
`full` are regression ceilings (measured + ~5 %) because their plan target is not met or does not exist.
