use super::super::util::{s, text};
use crate::runtime::{Natives, Params};
use crate::value::Value;

/// A simplified `strip_tags()`: drops tags and comments, keeps `allowable_tags`.
pub(super) fn register(n: &mut Natives) {
    n.filter(
        "striptags",
        Params::new()
            .req("value")
            .opt("allowable_tags", Value::Null),
        |c, a| {
            let t = text(c, &a[0])?;
            let allowed: Vec<String> = match &a[1] {
                Value::Null => Vec::new(),
                Value::Array(arr) => arr
                    .values()
                    .map(|v| text(c, v).unwrap_or_default().to_lowercase())
                    .collect(),
                other => {
                    let spec = text(c, other)?.to_lowercase();
                    spec.split('<')
                        .filter_map(|p| p.split('>').next())
                        .filter(|p| !p.is_empty())
                        .map(str::to_owned)
                        .collect()
                }
            };
            let chars: Vec<char> = t.chars().collect();
            let mut out = String::new();
            let mut i = 0;
            while i < chars.len() {
                // A `<` followed by whitespace is text, not a tag (`php_strip_tags`).
                if chars[i] != '<' || chars.get(i + 1).is_some_and(|c| c.is_whitespace()) {
                    out.push(chars[i]);
                    i += 1;
                    continue;
                }
                if chars[i..].starts_with(&['<', '!', '-', '-']) {
                    let tail: String = chars[i..].iter().collect();
                    match tail.find("-->") {
                        Some(p) => i += tail[..p + 3].chars().count(),
                        None => break,
                    }
                    continue;
                }
                let Some(end) = chars[i..].iter().position(|&ch| ch == '>') else {
                    break;
                };
                let tag: String = chars[i..=i + end].iter().collect();
                let name: String = tag
                    .trim_start_matches('<')
                    .trim_start_matches('/')
                    .chars()
                    .take_while(|ch| ch.is_alphanumeric())
                    .collect::<String>()
                    .to_lowercase();
                if allowed.contains(&name) {
                    out.push_str(&tag);
                }
                i += end + 1;
            }
            Ok(s(out))
        },
    );
}
