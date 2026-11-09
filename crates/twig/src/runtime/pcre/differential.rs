//! The compact matcher against the `fancy-regex` engine on a pattern/subject grid.
//!
//! Both must agree on the match result, and on whether a pattern is rejected. Known,
//! documented differences (see `compact/uni.rs`) are not in the corpus.

use super::{Request, compact, fancy};

const PATTERNS: &[(&str, &str)] = &[
    ("a", ""),
    ("abc", "i"),
    ("^a.c$", ""),
    ("^a.c$", "s"),
    ("^b$", "m"),
    ("^b", "m"),
    ("a|b|cd", ""),
    ("^(a|ab)(c|bcd)$", ""),
    ("a*", ""),
    ("^a+$", ""),
    ("^a?b$", ""),
    ("^a{2,3}$", ""),
    ("a{2,}", ""),
    ("^(?:ab)*$", ""),
    ("<.+?>", ""),
    ("<[^>]*>", ""),
    ("^[a-c]+$", ""),
    ("[^a-c]", ""),
    ("^[a-c]+$", "i"),
    ("[[:alpha:]]+", ""),
    ("[\\d.]+", ""),
    ("\\d+", ""),
    ("\\D", ""),
    ("\\w+", ""),
    ("\\W", ""),
    ("\\s", ""),
    ("\\S+", ""),
    ("\\bfoo\\b", ""),
    ("\\Boo", ""),
    ("^\\d{3}-\\d{4}$", ""),
    ("\\Aab", ""),
    ("ab\\z", ""),
    ("a b", "x"),
    ("a # c\n b", "x"),
    ("(?i)abc", ""),
    ("a(?i)b", ""),
    ("(?i:a)b", ""),
    ("(a)\\1", ""),
    ("(a|b)\\1", ""),
    ("(a)\\1", "i"),
    ("(?<n>a)\\k<n>", ""),
    ("a(?=b)", ""),
    ("a(?!b)", ""),
    ("(?<=a)b", ""),
    ("(?<!a)b", ""),
    ("(?<=ab|c)d", ""),
    ("(?>a+)b", ""),
    ("a++b", ""),
    ("a*+a", ""),
    ("(?>a|ab)c", ""),
    ("a(*FAIL)", ""),
    ("^(a*)*$", ""),
    ("^(?:a?)*$", ""),
    ("(?:a|b)+c", ""),
    ("é", ""),
    ("É", "i"),
    ("^.$", ""),
    ("\\.", ""),
    ("[.]", ""),
    ("\\x41", ""),
    ("a\\Z", ""),
    ("^$", ""),
    ("^\\s*$", ""),
    ("^[\\w.+-]+@[\\w-]+\\.[\\w.]+$", ""),
    ("^https?://", ""),
    ("^(?=.*\\d)(?=.*[a-z]).{4,}$", ""),
    ("(", ""),
    ("[a", ""),
    ("*a", ""),
    ("\\p{L}+", ""),
    ("\\p{Lu}", ""),
    ("^\\p{Han}+$", ""),
    ("\\d", ""),
    ("\\w", ""),
    ("[\\w]", "i"),
    ("^[a-z]+$", "i"),
];

const SUBJECTS: &[&str] = &[
    "",
    "a",
    "ab",
    "abc",
    "aab",
    "aaa",
    "abcd",
    "b",
    "ac",
    "a\nb",
    "a\nc",
    "ab\n",
    "foo bar",
    "afoob",
    "<a><b>",
    "A1b2",
    "555-1234",
    "12.5",
    "x@y.com",
    "https://x.y",
    "é",
    "É",
    "ß",
    "héllo",
    "中文",
    "abba",
    "ab12",
    "٣",
    "a b",
    "a-b_1",
    "\t",
];

fn run_both(
    pattern: &str,
    flags: &str,
    subject: &str,
) -> (Result<bool, String>, Result<bool, String>) {
    let req = Request {
        pattern,
        body: pattern,
        flags,
        match_limit: None,
        subject,
    };
    let norm = |r: Result<bool, crate::error::Error>| r.map_err(|e| format!("{:?}", e.kind()));
    (norm(fancy::run(&req)), norm(compact::run(&req)))
}

#[test]
fn engines_agree_on_the_grid() {
    let mut diffs = Vec::new();
    for (p, f) in PATTERNS {
        for s in SUBJECTS {
            let (a, b) = run_both(p, f, s);
            // Rejection is compared by outcome, not by message.
            let same = match (&a, &b) {
                (Ok(x), Ok(y)) => x == y,
                (Err(_), Err(_)) => true,
                _ => false,
            };
            if !same {
                diffs.push(format!("/{p}/{f} on {s:?}: fancy {a:?} compact {b:?}"));
            }
        }
    }
    assert!(
        diffs.is_empty(),
        "{} differences:\n{}",
        diffs.len(),
        diffs.join("\n")
    );
}
