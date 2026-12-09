# Decision log

Decisions taken for twig-rs, newest first within a topic. Dates are the commit or note date (all work happened on 2026-12-08 and 2026-12-09). "Owner" is the project owner.

| Date | Decision | Why | Decided by | Status | Where |
| --- | --- | --- | --- | --- | --- |
| 2026-12-09 | Licence MIT; `LICENSE-APACHE` removed. Copyright line names Renick Büttner (holder name is not confirmed by the owner). Twig BSD-3-Clause notice stays in `THIRD_PARTY_NOTICES.md`. | Owner said "MIT". | Owner | Done (`4dfbbcf`) | `LICENSE-MIT` |
| 2026-12-09 | Publishing to crates.io and npm is deferred; `publish = false` stays, version `0.0.0`. Names were free on 2026-12-09 (`twig-rs`, `twig-wasm`, `twig-react`). | Parity first, publishing later. Never publish without an explicit yes. | Owner | Deferred | [gap-analysis.md](gap-analysis.md) section 1 |
| 2026-12-09 | Dependencies: as few as possible. Goal: zero required third-party crates in the core. | Owner preference. | Owner | Core has 0 with `--no-default-features`, 3 by default | [gap-analysis.md](gap-analysis.md) section 7 |
| 2026-12-09 | Feature defaults "option C": `encoding` and `pcre-fancy` opt-in; `date` and `tzdb-bundled` stay default (`default = ["unstable-ast", "date", "tzdb-bundled"]`). `pcre-fancy` is not additive. | Binary size and dependency count: no features 1.68 MB, `date`+`tzdb-bundled` 2.14 MB, `encoding` 1.95 MB, `pcre-fancy` 3.44 MB, all 4.16 MB. | Owner | Done (`9af40ef`) | [CHANGELOG](../CHANGELOG.md) |
| 2026-12-09 | `indexmap` (+ `hashbrown`, `equivalent`) replaced by the in-house `value::ordmap`. | Dependency goal; end to end -2.6 % medium, -3.2 % large. | Owner (dependency goal), implemented by agent | Done (`6af97df`) | [ordmap.md](ordmap.md) |
| 2026-12-09 | `foldhash` and `xxhash-rust` replaced by in-house `hash::FoldState` and a bit-exact `xxh3` port. | Dependency goal; end to end -0.5 % to +0.8 %. No HashDoS protection (fixed seed, as before). | Owner (dependency goal), implemented by agent | Done (`7f6ac0a`) | [hashing.md](hashing.md) |
| 2026-12-09 | Accepted gate exception: `miss` at 4 entries is +7.6 % against the +5 % rule. Thresholds were not changed. | Probe luck on a 4-key set; `hit` faster, 200/2000 entries equal, end to end -0.5/+0.8/+0.5 %, wasm artifacts smaller. | Owner | Accepted | [hashing.md](hashing.md) |
| 2026-12-09 | Full `#[derive(Template)]` built (plus `ToValue`, `TemplateSet`), chosen against the advisor's recommendation. | Reason not recorded in the repo. | Owner (against advisor) | Done (`cdd6acd`) | [derive.md](derive.md) |
| 2026-12-09 | CI runs only when started manually (`workflow_dispatch`). | CI minutes cost money. | Owner | Active; one run on the rewritten history was green (2026-12-09) | [conventions.md](conventions.md) |
| 2026-12-09 | Git history rewritten to purge accidentally committed `bench/rust-bench/target-*` directories (force push, local backup bundle kept). | Build output in history. | Owner approved | Done | n/a |
| 2026-12-09 | `relative_template_names` stays opt-in and off by default. | Twig parity unchanged. | Not recorded | Done; open: climbing above the root is swallowed by `ignore missing` (as PHP) | [relative-names.md](relative-names.md) |
| 2026-12-09 | Template cache default stays unbounded; `template_cache_limit` is opt-in. | Keeps today's behaviour. | Not recorded | Done | [template-cache.md](template-cache.md) |
| 2026-12-08 | Package names `twig-rs` (lib `twig_rs`, directory `crates/twig`) and `twig-wasm`. `twig` on crates.io is taken (0.1.0, 2015). | Name availability. | Plan, not recorded as owner choice | Done | [plan.md](plan.md) |
| 2026-12-08 | Target Twig 3 (3.31.1) first; a `Twig4` dialect only after 4.0 is final. | 4.0.0-beta1 shipped the same day as 3.31.1. | Plan, not recorded as owner choice | Active | [plan.md](plan.md) |
| 2026-12-08 | Strings are UTF-8 internally; charsets (GB18030, GBK, Big5, ...) are handled at loader and output boundaries. | China support from the start, no retrofit. | Owner (confirmed in plan, 2026-12-08) | Done; the `encoding` feature is now opt-in | [plan.md](plan.md) |
| 2026-12-08 | Build from scratch (no MiniJinja/Tera fork); keep conformance crate and PHP oracle. | PHP semantics, error wording and sandbox are where forks diverge. | Plan, not recorded as owner choice | Done | [plan.md](plan.md) |

## Pending owner decisions

| Topic | Question | Where |
| --- | --- | --- |
| First version and publish | Version (suggested `0.1.0`), when to remove `publish = false`. | [gap-analysis.md](gap-analysis.md) |
| Parallel render option | Which option of the parallelism study, if any, is built (not prototyped). | [parallelism.md](parallelism.md) |
| `jiff` replacement | Write an in-house TZif and POSIX-TZ parser (500 to 800 lines) or keep `jiff`. | [gap-analysis.md](gap-analysis.md) section 7 |
| `fancy-regex` | Demote to a dev-dependency once the compact-matcher gaps are accepted. | [gap-analysis.md](gap-analysis.md) section 7 |
| Official Twig extension packages | Which of `html-extra`, `string-extra`, `intl-extra`, ... are in scope. | [gap-analysis.md](gap-analysis.md) section 4 |
