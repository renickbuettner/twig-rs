# twig-markdown

`twig-markdown` is an optional CommonMark and GitHub-Flavored Markdown extension for
[`twig-rs`](https://github.com/renickbuettner/twig-rs). It provides the `markdown_to_html`
filter using `pulldown-cmark`.

```toml
twig-markdown = { version = "0.1.0", path = "../twig-markdown" }
```

```rust
use twig_markdown::MarkdownExtension;

env.add_extension(MarkdownExtension::new())?;
```

GFM tables, strikethrough, and task lists are enabled by default. Raw HTML is escaped by default;
use `MarkdownExtension::new().allow_raw_html(true)` only for trusted Markdown. The filter output
is marked safe for HTML so Twig's autoescape does not escape the rendered markup a second time.

See the [project repository](https://github.com/renickbuettner/twig-rs) for the full workspace.
