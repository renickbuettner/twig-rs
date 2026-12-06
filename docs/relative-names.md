# Includer-relative template names

Opt-in, default **off**: `EnvironmentOptions::relative_template_names`. With it on, `./x` and `../x`
resolve against the directory of the requesting template; every other name stays root-relative.

```rust
let env = Environment::builder()
    .templates_dir("templates")
    .relative_template_names(true)
    .build()?;
```

## Why it is opt-in

| Fact | Consequence |
|---|---|
| `./x.twig` is already a valid PHP Twig name: it is normalised to the root-relative `x.twig` (`FilesystemLoader::normalizeName`) | Changing that by default would silently change which file an existing template loads |
| The 483 upstream fixtures must keep passing | Default stays off |
| Option off | Nothing changes: the hook below returns the requested name untouched |

## Rules (option on)

A requested name starting with `./` or `../` is resolved against the directory of the name of the
**requesting** template.

| Requesting template | Requested | Canonical name |
| --- | --- | --- |
| `pages/home.twig` | `./partials/card.twig` | `pages/partials/card.twig` |
| `pages/home.twig` | `../layout.twig` | `layout.twig` |
| `pages/home.twig` | `shared.twig` | `shared.twig` |
| `@admin/pages/a.twig` | `./b.twig` | `@admin/pages/b.twig` |
| `a.twig` | `../x.twig` | error: climbs above the template root |

```mermaid
flowchart TD
  A["requested name"] --> B{"starts with ./ or ../ ?"}
  B -->|no| C["root-relative, unchanged"]
  B -->|yes| D["join with directory of the requesting template"]
  D --> E{"climbs above the root?"}
  E -->|yes| F["LoaderError"]
  E -->|no| G["canonical name: cache key and loader name"]
```

| Rule | Detail |
|---|---|
| Canonical name | It is the cache key and the name the loader sees: one partial included from two directories is two cache entries; one file reached through two spellings is one |
| Chained | Inside `pages/partials/card.twig` (reached through a relative include), `./inner.twig` means `pages/partials/inner.twig`: the includer's *resolved* name is the base for the next level |
| Namespaces | A `@namespace/` prefix is kept; `..` can never leave the namespace root |
| Climbing above the root | `LoaderError` (`Template "../x.twig" requested from "a.twig" climbs above the template root.`), checked for every loader (so `ArrayLoader` is covered, too). It is a loader error on purpose: like PHP's traversal error from `FilesystemLoader`, `ignore missing` swallows it |
| Error text | Mentions both names: `Unable to find template "pages/x.twig" (...) (requested as "./x.twig" from "pages/home.twig")` |
| Top-level names | `env.render("./a.twig", ..)` and `env.load(..)` have no requester and stay root-relative |
| String templates | Names from `createTemplate` have no directory, so `./x` in them is root-relative |

## The hook

One function maps (requesting name, requested name) to the canonical name:

```rust
env.resolve_template_name("pages/home.twig", "./partials/card.twig")?; // "pages/partials/card.twig"
```

It is called at render time at every site that turns a name into a template:

| Site | Where |
| --- | --- |
| `{% include %}`, `include()` | `runtime/interp/include.rs` (`resolve_template`) |
| `{% extends %}` incl. `['a', 'b']` arrays | `resolve_parent` -> `resolve_template` |
| `{% embed %}` (its parent expression) | same |
| `{% import %}`, `{% from %}` | `runtime/interp/macros.rs` -> `resolve_template` |
| `{% use %}` | `template_blocks` -> `load_for` |
| `block('x', 'tpl')`, `block(..) is defined` | `template_arg` -> `load_for` |
| `source()` | `ext/core/functions/source.rs` |
| arrays + `ignore missing` | `resolve_template` resolves each candidate before `exists` |

Not resolved: `BlockChain` entries and `Environment::load/render` (top-level names). The sandbox
policy checks tags, filters, functions, methods and properties, not template names, so no sandbox
site needs the hook.

## Conformance

`TWIG_CONFORMANCE_RELATIVE_NAMES=1 cargo run -p twig-conformance --bin conformance` reruns the
suite with the option on: 483/483, unchanged (fixtures use no `./` or `../` names that differ).
