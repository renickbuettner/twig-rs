//! Optional CommonMark and GitHub-Flavored Markdown support for `twig-rs`.
//!
//! Add [`MarkdownExtension`] to an environment to register the `markdown_to_html` filter.
#![warn(missing_docs)]
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

use pulldown_cmark::{Event, Options, Parser, Tag, html};
use twig_rs::env::{Extension, Filter};
use twig_rs::error::Error;
use twig_rs::runtime::{Natives, Params};
use twig_rs::value::{Value, php};

/// Configuration for Markdown parsing and HTML handling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MarkdownOptions {
    /// Whether authored raw HTML is allowed through unchanged (default: `false`). Enabling this
    /// also disables URL filtering for Markdown links and images, so use it only with trusted input.
    /// When disabled, raw HTML is escaped and only relative destinations (including fragment- and
    /// query-only URLs) and the `http`, `https`, `mailto`, and `tel` schemes are allowed; rejected
    /// URLs render with an empty `href` or `src`.
    pub allow_raw_html: bool,
    /// Whether GitHub-Flavored Markdown tables are enabled (default: `true`).
    pub tables: bool,
    /// Whether GitHub-Flavored Markdown strikethrough is enabled (default: `true`).
    pub strikethrough: bool,
    /// Whether GitHub-Flavored Markdown task lists are enabled (default: `true`).
    pub tasklists: bool,
}

impl Default for MarkdownOptions {
    fn default() -> Self {
        Self {
            allow_raw_html: false,
            tables: true,
            strikethrough: true,
            tasklists: true,
        }
    }
}

/// The extension providing the `markdown_to_html` filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MarkdownExtension {
    options: MarkdownOptions,
}

impl MarkdownExtension {
    /// Creates an extension with the default Markdown options.
    pub fn new() -> Self {
        Self::with_options(MarkdownOptions::default())
    }

    /// Creates an extension with explicit Markdown options.
    pub fn with_options(options: MarkdownOptions) -> Self {
        Self { options }
    }

    /// Configures whether authored raw HTML is allowed through unchanged.
    ///
    /// Enabling this also disables URL filtering for Markdown links and images. Only use it with
    /// trusted Markdown input.
    pub fn allow_raw_html(mut self, allow: bool) -> Self {
        self.options.allow_raw_html = allow;
        self
    }

    /// Returns this extension's Markdown options.
    pub fn options(&self) -> MarkdownOptions {
        self.options
    }
}

impl Default for MarkdownExtension {
    fn default() -> Self {
        Self::new()
    }
}

impl Extension for MarkdownExtension {
    fn name(&self) -> &str {
        "markdown"
    }

    fn filters(&self) -> Vec<Filter> {
        vec![Filter::new("markdown_to_html").is_safe(&["html"])]
    }

    fn register_natives(&self, natives: &mut Natives) {
        let options = self.options;
        natives.filter(
            "markdown_to_html",
            Params::new().req("value"),
            move |call, args| {
                let access = call.interp.environment_access();
                let source = php::to_php_string(&access, &args[0]).map_err(Error::from)?;
                Ok(Value::from(render_markdown(&source, options)))
            },
        );
    }
}

fn render_markdown(source: &str, options: MarkdownOptions) -> String {
    let mut parser_options = Options::empty();
    if options.tables {
        parser_options.insert(Options::ENABLE_TABLES);
    }
    if options.strikethrough {
        parser_options.insert(Options::ENABLE_STRIKETHROUGH);
    }
    if options.tasklists {
        parser_options.insert(Options::ENABLE_TASKLISTS);
    }

    let events = Parser::new_ext(source, parser_options).map(|event| {
        if options.allow_raw_html {
            event
        } else {
            sanitize_event(event)
        }
    });
    let mut output = String::with_capacity(source.len());
    html::push_html(&mut output, events);
    output
}

fn sanitize_event<'a>(event: Event<'a>) -> Event<'a> {
    match event {
        Event::Html(content) | Event::InlineHtml(content) => Event::Text(content),
        Event::Start(mut tag) => {
            match &mut tag {
                Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. }
                    if !is_allowed_url(dest_url) =>
                {
                    *dest_url = "".into();
                }
                _ => {}
            }
            Event::Start(tag)
        }
        other => other,
    }
}

/// Relative destinations and the `http`, `https`, `mailto` and `tel` schemes are allowed. A colon
/// before the first `/`, `?` or `#` makes the text in front of it a scheme whatever it contains:
/// browsers drop tabs and newlines inside a scheme, so `java\tscript:` must not pass as relative.
fn is_allowed_url(url: &str) -> bool {
    let url = url
        .trim_start_matches(|character: char| character.is_control() || character.is_whitespace());
    let head = url.split(['/', '?', '#']).next().unwrap_or(url);
    let Some((scheme, _)) = head.split_once(':') else {
        return true;
    };
    ["http", "https", "mailto", "tel"]
        .iter()
        .any(|allowed| scheme.eq_ignore_ascii_case(allowed))
}

#[cfg(test)]
mod tests {
    use super::*;
    use twig_rs::loader::ArrayLoader;
    use twig_rs::{Array, Environment};

    fn render(template: &str, extension: MarkdownExtension) -> String {
        let mut environment = Environment::new();
        environment.set_loader(ArrayLoader::with_templates([("index.twig", template)]));
        environment.add_extension(extension).unwrap();
        environment.render("index.twig", Array::new()).unwrap()
    }

    #[test]
    fn renders_commonmark_headings_and_emphasis() {
        let rendered = render(
            r#"{% apply markdown_to_html %}# Title

**bold** and *italic*{% endapply %}"#,
            MarkdownExtension::new(),
        );
        assert_eq!(
            rendered,
            "<h1>Title</h1>\n<p><strong>bold</strong> and <em>italic</em></p>\n"
        );
    }

    #[test]
    fn renders_gfm_tables_strikethrough_and_tasklists() {
        let rendered = render(
            r#"{% apply markdown_to_html %}| A | B |
| - | - |
| x | y |

~~old~~

- [x] done{% endapply %}"#,
            MarkdownExtension::new(),
        );
        assert!(rendered.contains("<table>"));
        assert!(rendered.contains("<del>old</del>"));
        assert!(rendered.contains("type=\"checkbox\""));
    }

    #[test]
    fn sanitizes_raw_html_and_markdown_urls() {
        let raw_html = "<script>alert(1)</script>\n\ninline <b>bold</b>";
        let unsafe_urls = concat!(
            "[js](javascript:alert(1)) [mixed](JaVaScRiPt:alert(1)) ",
            "[entity](jav&#x61;script:alert(1)) [vb](vbscript:alert(1)) ",
            "[data](data:text/html,payload) ",
            "[title](data:text/html,payload \"title <b>markup</b>\")\n",
            "[ref-js][rjs] [ref-vb][rvb] [ref-data][rd]\n",
            "<javascript:alert(1)> <vbscript:alert(1)> <data:text/html,payload>\n",
            "![img-js](javascript:image) ![img-vb](vbscript:image) ",
            "![img-data](data:image/png;base64,abc) ![ref-js][ijs] ",
            "![ref-vb][ivb] ![ref-data][id]\n\n",
            "[rjs]: javascript:alert(1)\n",
            "[rvb]: vbscript:alert(1)\n",
            "[rd]: data:text/html,payload\n",
            "[ijs]: javascript:image\n",
            "[ivb]: vbscript:image\n",
            "[id]: data:image/png;base64,abc"
        );
        let allowed_urls = concat!(
            "[http](http://example.com) [https](HTTPS://example.com) ",
            "[mail](mailto:a@example.com) [tel](tel:+123) ",
            "[relative](docs/page) [root](/docs) [fragment](#section) ",
            "[query](?q=value) [protocol-relative](//example.com/path) ",
            "[title](https://example.com \"title <b>markup</b>\")"
        );
        let sanitized_raw_html =
            "&lt;script&gt;alert(1)&lt;/script&gt;\n<p>inline &lt;b&gt;bold&lt;/b&gt;</p>\n";
        let raw_html_allowed = "<script>alert(1)</script>\n<p>inline <b>bold</b></p>\n";
        let sanitized_urls = concat!(
            "<p><a href=\"\">js</a> <a href=\"\">mixed</a> ",
            "<a href=\"\">entity</a> <a href=\"\">vb</a> <a href=\"\">data</a> ",
            "<a href=\"\" title=\"title &lt;b&gt;markup&lt;/b&gt;\">title</a>\n",
            "<a href=\"\">ref-js</a> <a href=\"\">ref-vb</a> ",
            "<a href=\"\">ref-data</a>\n",
            "<a href=\"\">javascript:alert(1)</a> ",
            "<a href=\"\">vbscript:alert(1)</a> <a href=\"\">data:text/html,payload</a>\n",
            "<img src=\"\" alt=\"img-js\" /> ",
            "<img src=\"\" alt=\"img-vb\" /> <img src=\"\" alt=\"img-data\" /> ",
            "<img src=\"\" alt=\"ref-js\" /> <img src=\"\" alt=\"ref-vb\" /> ",
            "<img src=\"\" alt=\"ref-data\" /></p>\n"
        );
        let urls_allowed = concat!(
            "<p><a href=\"javascript:alert(1)\">js</a> ",
            "<a href=\"JaVaScRiPt:alert(1)\">mixed</a> ",
            "<a href=\"javascript:alert(1)\">entity</a> ",
            "<a href=\"vbscript:alert(1)\">vb</a> ",
            "<a href=\"data:text/html,payload\">data</a> ",
            "<a href=\"data:text/html,payload\" title=\"title &lt;b&gt;markup&lt;/b&gt;\">title</a>\n",
            "<a href=\"javascript:alert(1)\">ref-js</a> ",
            "<a href=\"vbscript:alert(1)\">ref-vb</a> ",
            "<a href=\"data:text/html,payload\">ref-data</a>\n",
            "<a href=\"javascript:alert(1)\">javascript:alert(1)</a> ",
            "<a href=\"vbscript:alert(1)\">vbscript:alert(1)</a> ",
            "<a href=\"data:text/html,payload\">data:text/html,payload</a>\n",
            "<img src=\"javascript:image\" alt=\"img-js\" /> ",
            "<img src=\"vbscript:image\" alt=\"img-vb\" /> ",
            "<img src=\"data:image/png;base64,abc\" alt=\"img-data\" /> ",
            "<img src=\"javascript:image\" alt=\"ref-js\" /> ",
            "<img src=\"vbscript:image\" alt=\"ref-vb\" /> ",
            "<img src=\"data:image/png;base64,abc\" alt=\"ref-data\" /></p>\n"
        );
        let allowed_html = concat!(
            "<p><a href=\"http://example.com\">http</a> ",
            "<a href=\"HTTPS://example.com\">https</a> ",
            "<a href=\"mailto:a@example.com\">mail</a> ",
            "<a href=\"tel:+123\">tel</a> ",
            "<a href=\"docs/page\">relative</a> <a href=\"/docs\">root</a> ",
            "<a href=\"#section\">fragment</a> <a href=\"?q=value\">query</a> ",
            "<a href=\"//example.com/path\">protocol-relative</a> ",
            "<a href=\"https://example.com\" title=\"title &lt;b&gt;markup&lt;/b&gt;\">title</a></p>\n"
        );
        let cases = [
            (raw_html, false, sanitized_raw_html),
            (raw_html, true, raw_html_allowed),
            (unsafe_urls, false, sanitized_urls),
            (unsafe_urls, true, urls_allowed),
            (allowed_urls, false, allowed_html),
        ];

        for (source, allow_raw_html, expected) in cases {
            let options = MarkdownOptions {
                allow_raw_html,
                ..MarkdownOptions::default()
            };
            assert_eq!(render_markdown(source, options), expected, "{source:?}");
        }

        for url in [
            " javascript:alert(1)",
            "\t\u{1}vbscript:alert(1)",
            "\u{7f}data:text/html,payload",
        ] {
            assert!(!is_allowed_url(url), "{url:?}");
        }
    }
    #[test]
    fn html_safe_filter_output_is_not_autoescaped_again() {
        assert_eq!(
            render(
                "{{ '**safe**'|markdown_to_html }}",
                MarkdownExtension::new()
            ),
            "<p><strong>safe</strong></p>\n"
        );
    }
}
