//! Writes the test pages for the script mode of [`ObfuscateExtension`] into a directory.
//!
//! Run with `cargo run -p twig-rs --example obfuscate_pages -- <directory>`; the browser runner
//! `bench/wasm-runtimes/obfuscate.mjs` does that itself and then opens the pages in real
//! browsers. Each anchor says what the script must make of it: `data-expect-href` (and
//! `data-expect-text`) or `data-expect-none` for an anchor that must stay without `href`.

use std::fmt::Write as _;
use std::path::Path;
use twig_rs::ext::{ObfuscateExtension, ObfuscateMode, UrlSchemes};
use twig_rs::{Array, Environment, Error};

/// The nonce of `nonce.html`; the runner serves the page with a matching and a different policy.
const NONCE: &str = "r4nd0mN0nce+/=";

/// Records script errors and the ready state seen by a script in the document head.
const COLLECTOR: &str = "window.__errors=[];window.__state=document.readyState;\
addEventListener('error',function(event){window.__errors.push(String(event.message));});";

const ANCHORS: &str = r#"
<p>{{ 'alice@example.test'|obfuscate_email(null, {id: 'mail', 'data-expect-href': 'mailto:alice@example.test', 'data-expect-text': 'alice@example.test'}) }}</p>
<p>{{ 'jürgen@bücher.example'|obfuscate_email(null, {id: 'mail-umlaut', 'data-expect-href': 'mailto:jürgen@bücher.example', 'data-expect-text': 'jürgen@bücher.example'}) }}</p>
<p>{{ 'bob@example.test'|obfuscate_email('Grüße 😀 & <b>Bob</b>', {id: 'mail-label', 'data-expect-href': 'mailto:bob@example.test', 'data-expect-text': 'Grüße 😀 & <b>Bob</b>'}) }}</p>
<p>{{ 'https://example.test/weg/straße?q=😀&x=1#ä'|obfuscate_link(null, {id: 'link-unicode', 'data-expect-href': 'https://example.test/weg/straße?q=😀&x=1#ä', 'data-expect-text': 'https://example.test/weg/straße?q=😀&x=1#ä'}) }}</p>
<p>{{ 'https://example.test/'|obfuscate_link('Über uns 🌍', {id: 'link-label', 'data-expect-href': 'https://example.test/', 'data-expect-text': 'Über uns 🌍'}) }}</p>
<p>{{ 'tel:+4930123456'|obfuscate_link('Anruf', {id: 'tel', 'data-expect-href': 'tel:+4930123456', 'data-expect-text': 'Anruf'}) }}</p>
"#;

const RELATIVE: &str = r#"
<p>{{ '/kontakt/übersicht?a=1'|obfuscate_link(null, {id: 'relative', 'data-expect-href': '/kontakt/übersicht?a=1', 'data-expect-text': '/kontakt/übersicht?a=1'}) }}</p>
"#;

const STRICT_ANCHORS: &str = r#"
<p>{{ 'https://example.test/nur/https'|obfuscate_link(null, {id: 'https', 'data-expect-href': 'https://example.test/nur/https', 'data-expect-text': 'https://example.test/nur/https'}) }}</p>
"#;

fn hex(text: &[u8]) -> String {
    let mut output = String::with_capacity(text.len() * 2);
    for byte in text {
        let _ = write!(output, "{byte:02x}");
    }
    output
}

/// A hand-written anchor as an attacker who controls the markup, but not the script, would
/// write it. `expect` is the destination the script must restore, `None` when it must refuse.
fn tampered(id: &str, payload: &str, expect: Option<&str>) -> String {
    let expectation = match expect {
        Some(href) => format!("data-expect-href=\"{href}\""),
        None => String::from("data-expect-none"),
    };
    format!("<p><a id=\"{id}\" data-twig-url=\"{payload}\" {expectation}>{id}</a></p>\n")
}

fn render(extension: ObfuscateExtension, template: &str) -> Result<String, Error> {
    let mut environment = Environment::builder().build()?;
    environment
        .add_extension(extension)
        .map_err(Error::loader)?;
    environment.create_template(template)?.render(Array::new())
}

fn page(head: &str, body: &str) -> String {
    format!(
        "<!doctype html>\n<html><head><meta charset=\"utf-8\"><title>obfuscate</title>{head}</head>\n<body>\n{body}</body></html>\n"
    )
}

fn write(directory: &Path, name: &str, content: &str) -> Result<(), Error> {
    std::fs::write(directory.join(name), content).map_err(|error| Error::loader(error.to_string()))
}

fn main() -> Result<(), Error> {
    let Some(directory) = std::env::args().nth(1) else {
        eprintln!("usage: obfuscate_pages <directory>");
        std::process::exit(2);
    };
    let directory = Path::new(&directory);
    std::fs::create_dir_all(directory).map_err(|error| Error::loader(error.to_string()))?;

    let default = || ObfuscateExtension::new().mode(ObfuscateMode::Script);
    let collector = format!("<script>{COLLECTOR}</script>");
    let script = render(default(), "{{ obfuscate_script() }}")?;

    // Destinations the default policy refuses; the second starts with a space, a tab, a line
    // feed, U+0001, U+0085 and U+00A0.
    let refused = [
        ("js", "javascript:alert(1)"),
        ("js-leading", " \t\n\u{1}\u{85}\u{a0}javascript:alert(1)"),
        ("js-case", "JaVaScRiPt:alert(1)"),
        ("js-tab", "java\tscript:alert(1)"),
        ("data", "data:text/html,<script>alert(1)</script>"),
        ("vbscript", "vbscript:msgbox(1)"),
    ];
    let mut hostile = String::new();
    for (id, destination) in refused {
        hostile.push_str(&tampered(id, &hex(destination.as_bytes()), None));
    }
    let mut lenient = hostile.clone();
    lenient.push_str(&tampered(
        "tampered-relative",
        &hex(b"../x?y=1"),
        Some("../x?y=1"),
    ));
    lenient.push_str(&tampered(
        "tampered-upper",
        &hex(b"HTTPS://example.test/"),
        Some("HTTPS://example.test/"),
    ));

    let anchors = render(default(), &format!("{ANCHORS}{RELATIVE}"))?;
    let body = format!("{anchors}{lenient}");

    // The script runs in the head, while the document is still loading.
    write(
        directory,
        "early.html",
        &page(&format!("{collector}{script}"), &body),
    )?;
    // No script: the runner injects `script.html` after the load event.
    write(directory, "late.html", &page(&collector, &body))?;
    write(directory, "script.html", &script)?;

    // Only `https`, no relative destinations; the script sits at the end of the body.
    let strict = || {
        let schemes = UrlSchemes::new()
            .only(["https"])
            .map(|schemes| schemes.allow_relative(false));
        schemes.map(|schemes| default().url_schemes(schemes))
    };
    let strict_extension = strict().map_err(|error| Error::loader(error.to_string()))?;
    let mut strict_body = render(strict_extension.clone(), STRICT_ANCHORS)?;
    strict_body.push_str(&hostile);
    for (id, destination) in [
        ("strict-relative", "../x?y=1"),
        ("strict-mailto", "mailto:alice@example.test"),
        ("strict-http", "http://example.test/"),
    ] {
        strict_body.push_str(&tampered(id, &hex(destination.as_bytes()), None));
    }
    strict_body.push_str(&render(strict_extension, "{{ obfuscate_script() }}")?);
    write(directory, "strict.html", &page(&collector, &strict_body))?;

    // The script carries a nonce; the collector needs it too.
    let nonce_script = render(default(), &format!("{{{{ obfuscate_script('{NONCE}') }}}}"))?;
    let nonce_head = format!("<script nonce=\"{NONCE}\">{COLLECTOR}</script>{nonce_script}");
    write(directory, "nonce.html", &page(&nonce_head, &anchors))?;
    write(directory, "nonce.txt", NONCE)?;

    // Payloads the extension never writes: odd length, empty, not hexadecimal, not UTF-8.
    // `data-expect-any` marks them; the anchors around them must be restored regardless.
    let good = |id: &str| {
        tampered(
            id,
            &hex(b"https://example.test/ok"),
            Some("https://example.test/ok"),
        )
    };
    let broken = |id: &str, payload: &str| {
        format!("<p><a id=\"{id}\" data-twig-url=\"{payload}\" data-expect-any>{id}</a></p>\n")
    };
    let mut malformed = good("before");
    malformed.push_str(&broken("odd-length", "6a617"));
    malformed.push_str(&good("after-odd-length"));
    malformed.push_str(&broken("empty", ""));
    malformed.push_str(&good("after-empty"));
    malformed.push_str(&broken("not-hex", "zz"));
    malformed.push_str(&good("after-not-hex"));
    malformed.push_str(&broken("not-utf8", "ff"));
    malformed.push_str(&good("after-not-utf8"));
    malformed.push_str(&format!(
        "<p><a id=\"bad-text\" data-twig-url=\"{}\" data-twig-text=\"ff\" data-expect-any>bad-text</a></p>\n",
        hex(b"https://example.test/ok")
    ));
    malformed.push_str(&good("after-bad-text"));
    write(
        directory,
        "malformed.html",
        &page(&format!("{collector}{script}"), &malformed),
    )?;

    println!("{}", directory.display());
    Ok(())
}
