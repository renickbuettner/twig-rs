//! Ports of the `EscaperRuntimeTest` tables (`vendor/twig/tests/Runtime/EscaperRuntimeTest.php`):
//! the per-strategy special-character tables and the OWASP range checks.
//! (`SafeAnalysisTest` only checks that PHP's GC frees the AST and `NodeVisitor\EscaperTest`
//! counts runtime classes in compiled PHP; neither has an equivalent here.)

use twig_rs::escaper::EscaperRuntime;

fn escape(s: &str, strategy: &str) -> String {
    EscaperRuntime::default()
        .escape_str(s, strategy, "UTF-8")
        .unwrap_or_else(|e| panic!("{strategy}: {e}"))
}

const HTML: &[(&str, &str)] = &[
    ("'", "&#039;"),
    ("\"", "&quot;"),
    ("<", "&lt;"),
    (">", "&gt;"),
    ("&", "&amp;"),
];

const HTML_ATTR: &[(&str, &str)] = &[
    ("'", "&#x27;"),
    ("Ā", "&#x0100;"),
    ("😀", "&#x1F600;"),
    (",", ","),
    (".", "."),
    ("-", "-"),
    ("_", "_"),
    ("a", "a"),
    ("A", "A"),
    ("z", "z"),
    ("Z", "Z"),
    ("0", "0"),
    ("9", "9"),
    ("\r", "&#x0D;"),
    ("\n", "&#x0A;"),
    ("\t", "&#x09;"),
    ("\0", "&#xFFFD;"),
    ("<", "&lt;"),
    (">", "&gt;"),
    ("&", "&amp;"),
    ("\"", "&quot;"),
    (" ", "&#x20;"),
];

const JS: &[(&str, &str)] = &[
    ("<", "\\u003C"),
    (">", "\\u003E"),
    ("'", "\\u0027"),
    ("\"", "\\u0022"),
    ("&", "\\u0026"),
    ("/", "\\/"),
    ("Ā", "\\u0100"),
    ("😀", "\\uD83D\\uDE00"),
    (",", ","),
    (".", "."),
    ("_", "_"),
    ("a", "a"),
    ("A", "A"),
    ("z", "z"),
    ("Z", "Z"),
    ("0", "0"),
    ("9", "9"),
    ("\r", "\\r"),
    ("\n", "\\n"),
    ("\u{08}", "\\b"),
    ("\t", "\\t"),
    ("\u{0C}", "\\f"),
    ("\0", "\\u0000"),
    (" ", "\\u0020"),
];

const URL: &[(&str, &str)] = &[
    ("<", "%3C"),
    (">", "%3E"),
    ("'", "%27"),
    ("\"", "%22"),
    ("&", "%26"),
    ("Ā", "%C4%80"),
    (",", "%2C"),
    (".", "."),
    ("_", "_"),
    ("-", "-"),
    (":", "%3A"),
    (";", "%3B"),
    ("!", "%21"),
    ("a", "a"),
    ("A", "A"),
    ("z", "z"),
    ("Z", "Z"),
    ("0", "0"),
    ("9", "9"),
    ("\r", "%0D"),
    ("\n", "%0A"),
    ("\t", "%09"),
    ("\0", "%00"),
    (" ", "%20"),
    ("~", "~"),
    ("+", "%2B"),
];

const CSS: &[(&str, &str)] = &[
    ("<", "\\3C "),
    (">", "\\3E "),
    ("'", "\\27 "),
    ("\"", "\\22 "),
    ("&", "\\26 "),
    ("Ā", "\\100 "),
    (",", "\\2C "),
    (".", "\\2E "),
    ("_", "\\5F "),
    ("a", "a"),
    ("A", "A"),
    ("z", "z"),
    ("Z", "Z"),
    ("0", "0"),
    ("9", "9"),
    ("\r", "\\D "),
    ("\n", "\\A "),
    ("\t", "\\9 "),
    ("\0", "\\0 "),
    (" ", "\\20 "),
];

fn check(table: &[(&str, &str)], strategy: &str) {
    for (input, expected) in table {
        assert_eq!(
            escape(input, strategy),
            *expected,
            "{strategy}: failed to escape {input:?}"
        );
    }
}

#[test]
fn special_character_tables() {
    check(HTML, "html");
    check(HTML_ATTR, "html_attr");
    check(HTML_ATTR, "html_attr_relaxed");
    check(JS, "js");
    check(CSS, "css");
    check(URL, "url");
}

#[test]
fn empty_and_digit_strings_are_returned_unchanged() {
    for strategy in ["js", "css"] {
        assert_eq!(escape("", strategy), "");
        assert_eq!(escape("123", strategy), "123");
    }
}

/// Every code point below 0xFF is escaped except alphanumerics and the strategy's immune set.
fn owasp_ranges(strategy: &str, immune: &[char]) {
    for cp in 0..0xFFu32 {
        let Some(ch) = char::from_u32(cp) else {
            continue;
        };
        let literal = ch.to_string();
        let escaped = escape(&literal, strategy);
        if ch.is_ascii_alphanumeric() || immune.contains(&ch) {
            assert_eq!(escaped, literal, "{strategy}: {cp:#x} must stay");
        } else {
            assert_ne!(escaped, literal, "{strategy}: {cp:#x} should be escaped");
        }
    }
}

#[test]
fn owasp_recommended_ranges() {
    owasp_ranges("js", &[',', '.', '_']);
    owasp_ranges("html_attr", &[',', '.', '-', '_']);
    owasp_ranges(
        "html_attr_relaxed",
        &[',', '.', '-', '_', ':', '@', '[', ']'],
    );
    owasp_ranges("css", &[]);
}

#[test]
fn unknown_strategies_are_rejected() {
    let e = EscaperRuntime::default().escape_str("x", "nope", "UTF-8");
    assert!(
        e.err()
            .is_some_and(|e| e.to_string().contains("Invalid escaping strategy \"nope\""))
    );
}
