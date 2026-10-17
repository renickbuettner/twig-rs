//! `assertStringMatchesFormat` as PHPUnit implements it.

use regex::Regex;

/// Whether `actual` matches the PHPUnit `%`-format string `expected`.
pub fn matches_format(expected: &str, actual: &str) -> bool {
    let mut pattern = String::from("(?s)^");
    let chars: Vec<char> = expected.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '%' && i + 1 < chars.len() {
            let repl = match chars[i + 1] {
                's' => Some(r"[^\r\n]+"),
                'S' => Some(r"[^\r\n]*"),
                'a' => Some(r".+"),
                'A' => Some(r".*"),
                'w' => Some(r"\s*"),
                'i' => Some(r"[+-]?\d+"),
                'd' => Some(r"\d+"),
                'x' => Some(r"[0-9a-fA-F]+"),
                'f' => Some(r"[+-]?\.?\d+\.?\d*(?:[Ee][+-]?\d+)?"),
                'c' => Some(r"."),
                'e' => Some(r"[/\\]"),
                '%' => Some("%"),
                _ => None,
            };
            if let Some(r) = repl {
                pattern.push_str(r);
                i += 2;
                continue;
            }
        }
        pattern.push_str(&regex::escape(&chars[i].to_string()));
        i += 1;
    }
    pattern.push('$');
    Regex::new(&pattern).is_ok_and(|r| r.is_match(actual))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_specifiers() {
        assert!(matches_format("a %s c", "a b c"));
        assert!(!matches_format("a %s c", "a  c"));
        assert!(matches_format("line %d", "line 12"));
        assert!(matches_format("x%A", "x\nyz"));
        assert!(matches_format("100%%", "100%"));
        assert!(matches_format("exact (1+1)", "exact (1+1)"));
        assert!(!matches_format("exact", "exactly"));
    }
}
