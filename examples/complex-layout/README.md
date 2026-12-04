# complex-layout

A CMS-style template set used as the correctness and performance workload for twig-rs
(see `bench/` and [docs/benchmarks.md](../../docs/benchmarks.md)). It renders byte-identically with PHP Twig 3.31.1 and twig-rs.

```mermaid
flowchart LR
    base["base.twig"] --> section["layouts/section.twig"]
    section --> listing["layouts/listing.twig"]
    listing --> articles["pages/articles.twig"]
    listing -. embed .-> panel["components/panel.twig"]
```

## Layout

```
templates/
  base.twig                 document skeleton: title/head/body_class/main/footer blocks, include of header/footer
  layouts/section.twig      extends base: breadcrumbs, content + sidebar blocks (level 2)
  layouts/listing.twig      extends section: head/sidebar via parent(), `embed` of a panel (level 3)
  pages/articles.twig       extends listing: the entry template (level 4)
  components/panel.twig     embedded component with overridable blocks
  partials/                 header (menu loop, `include ... with ... only`), footer, tag list
  macros/                   forms, cards, nav (breadcrumbs, side menu), pagination, table
data/{small,medium,large}.json   20 / 200 / 2000 articles (plus site, user, page, form, stats)
generate.py                      seeded generator for the JSON fixtures
```

Output is date- and random-free, hence deterministic. The diagram shows the `extends` chain (arrows point to the child) and the `embed`.

| Area | Exercised |
| --- | --- |
| inheritance | 4 levels of `extends`, `parent()`, `embed` |
| composition | `include` (with `only`), `import` (also `import _self` inside macros), `from ... import ... as`, macros with default arguments |
| control flow | `for`/`else` with `loop.index/index0/first/last/length/revindex`, `if/elseif`, `set` (value, expression, capture block), `with`, `apply`, `autoescape false` |
| whitespace | `{%-`, `-%}` |
| tests and operators | `is defined/odd/divisible by/iterable/not null`, `in`, ranges, `??`, ternaries, hash literals and subscripts, arrow functions in `map`/`filter`/`sort` |
| filters | `escape`/`e` (html, html_attr, js), `raw`, `upper`, `lower`, `capitalize`, `title`, `join`, `default`, `number_format`, `slice`, `sort`, `merge`, `keys`, `replace`, `trim`, `nl2br`, `striptags`, `url_encode`, `length`, `min`/`max` |

## Reproduce

```sh
python3 examples/complex-layout/generate.py          # rewrites data/*.json (identical bytes every time)
bench/verify.sh                                      # PHP Twig vs twig-rs, `cmp` on all three sizes
cargo build --release --manifest-path bench/rust-bench/Cargo.toml
bench/rust-bench/target/release/rust-bench render \
  --templates examples/complex-layout/templates --data examples/complex-layout/data/small.json
bench/php.sh render examples/complex-layout/templates examples/complex-layout/data/small.json
```

The generator uses its own LCG (no `random` module) and emits only ints, strings, bools, null, lists and maps,
so `json_decode` (PHP) and `serde_json` (Rust) produce identical values.

## Known gaps

Nothing in the template set had to be dropped for engine reasons. Two scoping facts look like gaps but are identical in PHP and twig-rs:

| Fact | Workaround |
| --- | --- |
| macros imported at the top of a child template are not visible inside an `embed` body | import them inside the embedded block |
| macros do not see the caller's context | pass values as arguments |
