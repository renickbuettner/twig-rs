# twig-rs-markdown

`twig-rs-markdown` is an optional CommonMark and GitHub-Flavored Markdown extension for
[`twig-rs`](https://github.com/renickbuettner/twig-rs). It provides the `markdown_to_html`
filter using `pulldown-cmark`.

```toml
twig-rs-markdown = { version = "0.2.0", path = "../twig-markdown" }
```

```rust
use twig_rs_markdown::MarkdownExtension;

env.add_extension(MarkdownExtension::new())?;
```

GFM tables, strikethrough, and task lists are enabled by default. Raw HTML is escaped by default.
Generated links and images allow relative URLs and the `http`, `https`, `mailto`, and `tel` schemes;
rejected destinations are neutralized as `href=""` or `src=""`. Raw HTML can be passed through with
`allow_raw_html(true)`, independently of generated-link filtering. To add an application protocol:

```rust
use twig_rs::ext::UrlSchemes;

let schemes = UrlSchemes::new().allow("myapp")?;
env.add_extension(MarkdownExtension::new().url_schemes(schemes))?;
```

Use `UrlSchemes::new().allow_any()` only for fully trusted destinations. The filter output is safe
for HTML, so Twig's autoescape does not escape rendered markup a second time.

See the [project repository](https://github.com/renickbuettner/twig-rs) for the full workspace.
