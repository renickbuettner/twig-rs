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
Links and images allow relative URLs (including fragment- and query-only URLs) and the `http`,
`https`, `mailto`, and `tel` schemes; rejected destinations are neutralized as `href=""` or
`src=""`. `MarkdownExtension::new().allow_raw_html(true)`
passes raw HTML through and also disables URL filtering, so use it only with trusted Markdown. The
filter output is marked safe for HTML so Twig's autoescape does not escape the rendered markup a
second time.

See the [project repository](https://github.com/renickbuettner/twig-rs) for the full workspace.
