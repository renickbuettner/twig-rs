//! Build-time syntax highlighting for Twig + HTML snippets.
//!
//! Produces HTML with `<span class="tok-*">` wrappers; the site stylesheet colours each class per
//! theme. Deliberately small: it only has to be right for the snippets in `site/examples/`.

const OPERATOR_WORDS: &[&str] = &[
    "and",
    "or",
    "not",
    "in",
    "is",
    "as",
    "with",
    "only",
    "ignore",
    "missing",
    "b-and",
    "b-or",
    "b-xor",
    "matches",
    "starts",
    "ends",
    "same",
    "defined",
    "null",
    "none",
    "true",
    "false",
    "loop",
    "_self",
    "from",
    "import",
    "sandboxed",
];

/// Escapes `&`, `<`, `>` and `"` for use in HTML text and attributes.
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}

fn span(out: &mut String, class: &str, text: &str) {
    out.push_str("<span class=\"tok-");
    out.push_str(class);
    out.push_str("\">");
    out.push_str(&escape(text));
    out.push_str("</span>");
}

/// Highlights a Twig template (Twig syntax inside HTML markup).
pub fn twig(source: &str) -> String {
    let mut out = String::with_capacity(source.len() * 2);
    let mut rest = source;
    while !rest.is_empty() {
        let next = ["{{", "{%", "{#"]
            .iter()
            .filter_map(|open| rest.find(open).map(|at| (at, *open)))
            .min_by_key(|(at, _)| *at);
        let Some((at, open)) = next else {
            markup(&mut out, rest);
            break;
        };
        markup(&mut out, &rest[..at]);
        let close = match open {
            "{{" => "}}",
            "{%" => "%}",
            _ => "#}",
        };
        let body_start = at + 2;
        let end = rest[body_start..]
            .find(close)
            .map_or(rest.len(), |e| body_start + e + 2);
        let block = &rest[at..end];
        if open == "{#" {
            span(&mut out, "comment", block);
        } else {
            expression(&mut out, block, open == "{%");
        }
        rest = &rest[end..];
    }
    out
}

/// Highlights plain HTML (used for rendered output).
pub fn html(source: &str) -> String {
    let mut out = String::with_capacity(source.len() * 2);
    markup(&mut out, source);
    out
}

fn markup(out: &mut String, text: &str) {
    let mut rest = text;
    while let Some(lt) = rest.find('<') {
        out.push_str(&escape(&rest[..lt]));
        let after = &rest[lt + 1..];
        let is_tag = after
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '/' || c == '!');
        let Some(gt) = after.find('>').filter(|_| is_tag) else {
            out.push_str("&lt;");
            rest = after;
            continue;
        };
        tag(out, &rest[lt..lt + 1 + gt + 1]);
        rest = &after[gt + 1..];
    }
    out.push_str(&escape(rest));
}

fn tag(out: &mut String, tag: &str) {
    // `<name attr="value">`: name and punctuation as tag, attribute names and values separately.
    let inner = &tag[1..tag.len() - 1];
    let (lead, inner) = match inner.strip_prefix('/') {
        Some(stripped) => ("</", stripped),
        None => ("<", inner),
    };
    let name_end = inner
        .find(|c: char| c.is_whitespace() || c == '/')
        .unwrap_or(inner.len());
    span(out, "tag", &format!("{lead}{}", &inner[..name_end]));
    let mut attrs = &inner[name_end..];
    while !attrs.is_empty() {
        if let Some(quote_at) = attrs.find('"') {
            let close = attrs[quote_at + 1..]
                .find('"')
                .map(|c| quote_at + 1 + c + 1);
            let Some(close) = close else { break };
            span(out, "attr", &attrs[..quote_at]);
            span(out, "str", &attrs[quote_at..close]);
            attrs = &attrs[close..];
        } else {
            break;
        }
    }
    let tail_attrs = attrs.trim_end_matches('/');
    if !tail_attrs.is_empty() {
        span(out, "attr", tail_attrs);
    }
    span(out, "tag", if attrs.ends_with('/') { "/>" } else { ">" });
}

fn expression(out: &mut String, block: &str, is_statement: bool) {
    let (open, close) = (&block[..2], &block[block.len().saturating_sub(2)..]);
    let has_close = block.len() >= 4 && matches!(close, "}}" | "%}");
    let body = if has_close {
        &block[2..block.len() - 2]
    } else {
        &block[2..]
    };
    span(out, "delim", open);
    let bytes = body.as_bytes();
    let mut i = 0;
    let mut first_word = is_statement;
    let mut after_pipe = false;
    while i < bytes.len() {
        let c = body[i..].chars().next().unwrap_or(' ');
        if c == '-' && (i == 0 || i + 1 == bytes.len())
            || c == '~' && (i == 0 || i + 1 == bytes.len())
        {
            span(out, "delim", &body[i..i + 1]);
            i += 1;
        } else if c.is_ascii_whitespace() {
            let start = i;
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            out.push_str(&body[start..i]);
        } else if c == '\'' || c == '"' {
            let start = i;
            i += 1;
            while i < bytes.len() && bytes[i] != c as u8 {
                i += if bytes[i] == b'\\' { 2 } else { 1 };
            }
            i = (i + 1).min(bytes.len());
            while !body.is_char_boundary(i) {
                i += 1;
            }
            span(out, "str", &body[start..i]);
        } else if c.is_ascii_digit() {
            let start = i;
            while i < bytes.len()
                && (bytes[i].is_ascii_digit() || bytes[i] == b'.' || bytes[i] == b'_')
            {
                i += 1;
            }
            span(out, "num", &body[start..i]);
        } else if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word = &body[start..i];
            let next_paren = body[i..].trim_start().starts_with('(');
            let class = if first_word {
                "kw"
            } else if after_pipe {
                "filter"
            } else if OPERATOR_WORDS.contains(&word) || is_statement && is_clause(word) {
                "kw"
            } else if next_paren {
                "fn"
            } else {
                "var"
            };
            span(out, class, word);
            first_word = false;
            after_pipe = false;
        } else {
            after_pipe = c == '|';
            span(out, "punct", &body[i..i + c.len_utf8()]);
            i += c.len_utf8();
        }
    }
    if has_close {
        span(out, "delim", close);
    }
}

fn is_clause(word: &str) -> bool {
    matches!(
        word,
        "if" | "else" | "with" | "only" | "into" | "for" | "filter" | "function" | "test"
    )
}
