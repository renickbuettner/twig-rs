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
    /// Whether authored raw HTML is allowed through unchanged (default: `false`).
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
    let mut output = String::new();
    html::push_html(&mut output, events);
    output
}

fn sanitize_event<'a>(event: Event<'a>) -> Event<'a> {
    match event {
        Event::Html(content) | Event::InlineHtml(content) => Event::Text(content),
        Event::Start(mut tag) => {
            match &mut tag {
                Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. }
                    if is_dangerous_url(dest_url) =>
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

fn is_dangerous_url(url: &str) -> bool {
    let url =
        url.trim_matches(|character: char| character.is_control() || character.is_whitespace());
    ["javascript:", "vbscript:"].iter().any(|scheme| {
        url.get(..scheme.len())
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case(scheme))
    })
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
    fn supports_apply_blocks() {
        assert_eq!(
            render(
                "{% apply markdown_to_html %}# Applied{% endapply %}",
                MarkdownExtension::new()
            ),
            "<h1>Applied</h1>\n"
        );
    }

    #[test]
    fn escapes_raw_html_by_default() {
        let rendered = render(
            "{{ '<script>alert(1)</script>'|markdown_to_html }}",
            MarkdownExtension::new(),
        );
        assert!(rendered.contains("&lt;script&gt;"));
        assert!(!rendered.contains("<script>"));
    }

    #[test]
    fn neutralizes_javascript_links_by_default() {
        let rendered = render(
            "{{ '[click](JaVaScRiPt:alert(1))'|markdown_to_html }}",
            MarkdownExtension::new(),
        );
        assert!(!rendered.to_ascii_lowercase().contains("javascript:"));
        assert!(rendered.contains("href=\"\""));
    }

    #[test]
    fn allows_raw_html_when_configured() {
        let rendered = render(
            "{{ '<script>alert(1)</script>'|markdown_to_html }}",
            MarkdownExtension::new().allow_raw_html(true),
        );
        assert!(rendered.contains("<script>alert(1)</script>"));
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
