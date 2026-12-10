use std::collections::BTreeMap;
use twig_intl::IntlExtension;
use twig_rs::env::Autoescape;
use twig_rs::loader::ArrayLoader;
use twig_rs::{Array, Environment};

fn render(locale: &str, template: &str) -> String {
    let mut env = Environment::builder()
        .loader(ArrayLoader::with_templates([("test.twig", template)]))
        .autoescape(Autoescape::Off)
        .build()
        .unwrap();
    env.add_extension(IntlExtension::new().with_default_locale(locale))
        .unwrap();
    env.render("test.twig", Array::new()).unwrap()
}

/// Whether `template` can run in this build: the date filters need the `datetime` feature.
fn filter_compiled(template: &str) -> bool {
    cfg!(feature = "datetime")
        || !["format_datetime", "format_date", "format_time"]
            .iter()
            .any(|filter| template.contains(filter))
}

fn language_compiled(locale: &str) -> bool {
    let language = locale.split(['-', '_']).next().unwrap_or(locale);
    twig_intl::locale::compiled_languages().any(|compiled| compiled == language)
}

#[test]
fn matches_every_generated_cldr_oracle_row() {
    let mut groups = BTreeMap::<&str, Vec<(&str, &str)>>::new();
    let mut skipped_rows = 0;
    for line in include_str!("cldr.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'))
    {
        let mut fields = line.splitn(3, '\t');
        let locale = fields.next().unwrap();
        let template = fields.next().unwrap();
        let expected = fields.next().unwrap_or("");
        if filter_compiled(template) {
            groups.entry(locale).or_default().push((template, expected));
        } else {
            skipped_rows += 1;
        }
    }

    let mut mismatches = Vec::new();
    for (locale, rows) in groups {
        if !language_compiled(locale) {
            skipped_rows += rows.len();
            continue;
        }
        let template = rows
            .iter()
            .map(|(template, _)| *template)
            .collect::<Vec<_>>()
            .join("\n");
        let actual = render(locale, &template);
        let actual_rows = actual.split('\n').collect::<Vec<_>>();
        for (index, (source, expected)) in rows.iter().enumerate() {
            match actual_rows.get(index) {
                Some(actual) if actual == expected => {}
                Some(actual) => mismatches.push(format!(
                    "{locale}: {source}\n  expected: {expected:?}\n  actual:   {actual:?}"
                )),
                None => mismatches.push(format!(
                    "{locale}: {source}\n  no rendered row at index {index}"
                )),
            }
        }
        if actual_rows.len() != rows.len() {
            mismatches.push(format!(
                "{locale}: rendered {} rows for {} oracle rows",
                actual_rows.len(),
                rows.len()
            ));
        }
    }
    assert!(
        mismatches.is_empty(),
        "CLDR oracle mismatches:\n{}",
        mismatches.join("\n")
    );
    println!("Skipped {skipped_rows} CLDR rows for compiled-out languages and filters");
}

#[test]
fn matches_supported_upstream_fixture_cases() {
    let mut rows = Vec::new();
    for line in include_str!("upstream.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'))
    {
        let mut fields = line.splitn(4, '\t');
        let source = fields.next().unwrap();
        let locale = fields.next().unwrap();
        let template = fields.next().unwrap();
        let expected = fields.next().unwrap_or("");
        // Rows that name a language as an argument need that language compiled in.
        let missing_language = ["fr", "de"].iter().any(|language| {
            !language_compiled(language)
                && (template.contains(&format!("'{language}'"))
                    || template.contains(&format!("'{language}_")))
        });
        if !missing_language && filter_compiled(template) {
            rows.push((source, locale, template, expected));
        }
    }
    let template = rows
        .iter()
        .map(|(_, _, template, _)| *template)
        .collect::<Vec<_>>()
        .join("\n");
    let actual = render("en", &template);
    let actual_rows = actual.split('\n').collect::<Vec<_>>();
    let mut mismatches = Vec::new();
    for (index, (source, locale, source_template, expected)) in rows.iter().enumerate() {
        match actual_rows.get(index) {
            Some(actual) if actual == expected => {}
            Some(actual) => mismatches.push(format!(
                "{source} (default {locale}): {source_template}\n  expected: {expected:?}\n  actual:   {actual:?}"
            )),
            None => mismatches.push(format!("{source}: no rendered row at index {index}")),
        }
    }
    if actual_rows.len() != rows.len() {
        mismatches.push(format!(
            "rendered {} rows for {} upstream rows",
            actual_rows.len(),
            rows.len()
        ));
    }
    assert!(
        mismatches.is_empty(),
        "upstream fixture mismatches:\n{}",
        mismatches.join("\n")
    );
}
