# Glossary

Terms used across the docs. One line each.

| Term | Meaning | See |
| --- | --- | --- |
| Environment | Holds options, extensions, loader, caches and globals. `Send + Sync`; configure with `&mut` before sharing in an `Arc`. | [api.md](api.md) |
| Loader | Maps a template name to source: `ArrayLoader`, `FilesystemLoader`, `ChainLoader`, `EmbeddedLoader`, `BytesLoader`, `TemplateSet`. | [loaders.md](loaders.md) |
| Template | A parsed, cached template (`TemplateRef`); also `#[derive(Template)]` for a struct bound to a file. | [derive.md](derive.md) |
| Value / Array / Key | `Value` is the dynamic template value; `Array` is the one ordered map for lists and mappings; `Key` is `Int` or `Str` with PHP key normalisation. | [plan.md](plan.md) |
| ToValue | Trait converting `&T` to `Value` by reference; `context!` uses it. | [derive.md](derive.md) |
| Object | Host trait that exposes properties and methods of Rust structs to templates. | [api.md](api.md) |
| Escaper | Output escaping by strategy (html, js, css, url, html_attr, ...), driven by safe-analysis and `Markup`. | [parity.md](parity.md) |
| Sandbox | `SecurityPolicy` allow-lists, `{% sandbox %}` and `render_sandboxed()`; all host access goes through one `Access` chokepoint. | [parity.md](parity.md) |
| Conformance | Runner for the 488 upstream Twig `.test` fixtures; result per fixture in `conformance/status.toml`. | [conventions.md](conventions.md) |
| Oracle | The PHP 8.5 + Twig 3.31.1 reference run in podman (`tools/php-oracle`); produces the checked-in golden files. | [parity.md](parity.md) |
| Golden file | Checked-in PHP output that tests compare against, so `cargo test` needs no PHP. | [parity.md](parity.md) |
| Gate | A pass/fail rule for a change, such as the +5 % micro-benchmark rule or the wasm size budget. | [hashing.md](hashing.md) |
| CLOCK cache | Template cache eviction (second chance): a reference flag per entry, set at most once per sweep on a hit. Optional byte limit. | [template-cache.md](template-cache.md) |
| ordmap | In-house insertion-ordered map behind `Array` (entries `Vec` plus open-addressing `u32` index). | [ordmap.md](ordmap.md) |
| Compact matcher | In-house PCRE subset used by `matches` by default and in all wasm builds; `pcre-fancy` swaps in `fancy-regex`. | [wasm-size.md](wasm-size.md) |
| Option C | The feature-default decision: `encoding` and `pcre-fancy` opt-in, `date` default. | [decisions.md](decisions.md) |
| P0 / P1 / P2 | Gap priority: blocks first release / needed for a good first impression / later. | [gap-analysis.md](gap-analysis.md) |
