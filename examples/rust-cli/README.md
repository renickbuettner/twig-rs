# rust-cli

Renders a small order page from templates on disk. It shows `Environment::builder().templates_dir(..)` (a path relative to
`CARGO_MANIFEST_DIR`, so it works from any directory), a struct that is its own context and
knows its template (`#[derive(ToValue, Template)]`, feature `derive`; the same page is also
rendered with the `context!` macro and compared), a test that parses every template
(`twig_rs::testing::check_templates`), template
inheritance (`extends` + blocks), a macro (`import`), an `include`, global variables and
the default HTML autoescaping.

The project is standalone (own `[workspace]`), depends only on `twig-rs` by path and adds no other
dependency.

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

* `src/main.rs`: builder, global, `#[derive(Template)]`, `context!`, render, error handling, tests.
* `templates/base.twig`, `page.twig`, `macros.twig`, `partials/footer.twig`.

## Copy-paste notes

Replace the path dependency with your way of consuming `twig-rs` (it is not published yet).
A render error is a `twig_rs::Error`; its `Display` includes template name and line.
