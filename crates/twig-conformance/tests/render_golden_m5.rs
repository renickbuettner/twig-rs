//! Replays `conformance/golden/render-m5.golden` (checked-in PHP-Twig golden fixtures for
//! escaper strategies, dates, charsets and the remaining filters).
//! Every case must render exactly like PHP Twig, including the text of runtime errors.

mod support;

use support::golden_cases::{Case, actual, load};
use twig_rs::ErrorKind;

/// Encoding-specific cases are unavailable to this harness; its `twig-rs` dependency enables
/// `date`, so date cases can run here.
fn needs_disabled_feature(c: &Case) -> bool {
    c.tpl.contains("convert_encoding") || c.tpl.contains("t|e('html', 'ISO-8859-1')")
}

#[test]
fn rendering_matches_php_twig() {
    let cases = load("render-m5.golden");
    assert!(cases.len() > 50, "golden looks truncated");
    let mut bad = Vec::new();
    let mut skipped = 0;
    for c in &cases {
        if needs_disabled_feature(c) {
            skipped += 1;
            continue;
        }
        let expected = c.expected.clone().expect("expected outcome");
        let got = match actual(c) {
            Err((ErrorKind::NotImplemented, why)) => Err(format!("not implemented: {why}")),
            other => other.map_err(|(_, m)| m),
        };
        if got != expected {
            bad.push(format!(
                "case {} {:?}\n  expected {expected:?}\n  got      {got:?}",
                c.n, c.tpl
            ));
        }
    }
    println!(
        "{} compared, {skipped} skipped (feature off)",
        cases.len() - skipped
    );
    assert!(
        bad.is_empty(),
        "{} mismatches:\n{}",
        bad.len(),
        bad.join("\n")
    );
}
