# rust-cli

Renders a small order page from templates on disk. Standalone project (own `[workspace]`): depends
only on `twig-rs` by path, no other dependency.

| Shows | Detail |
| --- | --- |
| `Environment::builder().templates_dir(..)` | path relative to `CARGO_MANIFEST_DIR`, works from any directory |
| struct as context and template | `#[derive(ToValue, Template)]` (feature `derive`); the same page is also rendered with `context!` and compared |
| template check | `twig_rs::testing::check_templates` parses every template |
| inheritance, macro, include | `extends` + blocks, `import`, `include` |
| globals, autoescape | global variables; default HTML autoescaping |

## Run

```sh
cd examples/rust-cli
cargo run
cargo test      # smoke test: asserts the rendered output
```

Expected output:

```html
<!doctype html>
<title>Order for &lt;Ada&gt; Lovelace</title>
<h1>Tom &amp; Jerry&#039;s</h1>
<ul>
  <li>Pen: 3 x 2,50 EUR</li>
  <li>Notebook: 2 x 12,99 EUR</li>
</ul>
<p>Total: 33,48 EUR</p>
<footer>Prepared for &lt;Ada&gt; Lovelace</footer>
```

## Files

| File | Role |
| --- | --- |
| `src/main.rs` | builder, global, `#[derive(Template)]`, `context!`, render, error handling, tests |
| `templates/base.twig`, `page.twig`, `macros.twig`, `partials/footer.twig` | the template set |

## Copy-paste notes

Replace the path dependency with your way of consuming `twig-rs` (it is not published yet).
A render error is a `twig_rs::Error`; its `Display` includes template name and line.
