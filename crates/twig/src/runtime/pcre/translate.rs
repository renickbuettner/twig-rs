//! PCRE body to `fancy-regex` syntax.
//!
//! Differences handled here: `\Z` (end, or before a final newline), `\h`, a literal `]` first
//! in a class, and `(*FAIL)`. Other `(*VERB)` constructs inside the pattern
//! (`(*SKIP)`, `(*COMMIT)`, `(*PRUNE)`, `(*THEN)`, `(*ACCEPT)`) have no counterpart and are
//! `NotImplemented`.

use crate::error::Error;

pub(super) fn translate(body: &str) -> Result<String, Error> {
    let mut out = String::with_capacity(body.len());
    let chars: Vec<char> = body.chars().collect();
    let mut i = 0;
    let mut in_class = false;
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' {
            let Some(&n) = chars.get(i + 1) else {
                out.push('\\');
                break;
            };
            match n {
                'Z' if !in_class => out.push_str(r"\n?\z"),
                'h' if !in_class => out.push_str(r"[ \t]"),
                'h' => out.push_str(r" \t"),
                _ => {
                    out.push(c);
                    out.push(n);
                }
            }
            i += 2;
            continue;
        }
        if in_class {
            if c == ']' {
                in_class = false;
            }
            out.push(c);
        } else if c == '[' {
            in_class = true;
            out.push(c);
            if chars.get(i + 1) == Some(&'^') {
                out.push('^');
                i += 1;
            }
            if chars.get(i + 1) == Some(&']') {
                out.push_str("\\]");
                i += 1;
            }
        } else if c == '(' && chars.get(i + 1) == Some(&'*') {
            let rest: String = chars[i + 2..].iter().collect();
            let Some(close) = rest.find(')') else {
                out.push(c);
                i += 1;
                continue;
            };
            let verb = &rest[..close];
            if verb == "FAIL" || verb == "F" {
                out.push_str("(?!)");
                i += 2 + verb.chars().count() + 1;
                continue;
            }
            return Err(Error::not_implemented(format!("PCRE verb (*{verb})")));
        } else {
            out.push(c);
        }
        i += 1;
    }
    Ok(out)
}
