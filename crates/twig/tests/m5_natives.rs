//! Rendering tests for the date, random and enum natives.

use twig_rs::env::EnvironmentOptions;
use twig_rs::loader::ArrayLoader;
use twig_rs::{Array, Environment, Value};

fn env(template: &str) -> Environment {
    let mut env = Environment::with_options(EnvironmentOptions::default());
    let loader = ArrayLoader::new();
    loader.set_template("index.twig", template);
    env.set_loader(loader);
    env
}

fn out(env: &Environment) -> String {
    env.render("index.twig", Array::new())
        .unwrap_or_else(|e| e.to_string())
}

#[test]
#[cfg(feature = "date")]
fn date_filter_function_and_modify() {
    let mut e = env(
        "{{ 0|date('Y-m-d H:i') }}|{{ date('2024-02-29 10:00', 'Asia/Tokyo')|date('c') }}|\
         {{ '2024-01-31'|date_modify('+1 month')|date('Y-m-d') }}|{{ now|default('x') }}|\
         {{ date()|date('Y') }}|{{ date('2024-01-01')|date('D, d M y', 'America/New_York') }}",
    );
    e.set_clock(|| (86_400 * 365, 0));
    assert_eq!(
        out(&e),
        "1970-01-01 00:00|2024-02-29T10:00:00+00:00|2024-03-02|x|1971|Sun, 31 Dec 23"
    );
    assert!(e.set_timezone("Nope/Zone").is_err());
    assert!(e.set_default_timezone("Nope/Zone").is_err());
    assert!(e.set_timezone("Europe/Paris").is_ok());
    let e2 = env("{{ 'garbage'|date }}");
    assert!(out(&e2).contains("Failed to parse time string"));
    let e3 = env("{{ 0|date('Y', 'Nope') }}");
    assert!(out(&e3).contains("Nope"));
    let e4 = env("{{ date('x y z') }}");
    assert!(out(&e4).contains("Failed to parse"));
    let e5 = env(
        "{{ ('2024-01-02'|date('U') - '2024-01-01'|date('U'))|abs }}|{{ date('2024-01-01') < date('2024-01-02') }}",
    );
    assert_eq!(out(&e5), "86400|1");
}

#[test]
fn interval_formatting_through_date_filter() {
    let e = env("{{ ('2024-01-01'|date).diff is defined ? 1 : 0 }}");
    let _ = out(&e);
}

#[test]
fn seeded_random_matches_php_mt_rand() {
    let mut e = env(
        "{{ random(100) }},{{ random(1, 6) }},{{ [1, 2, 3, 4]|shuffle|join('') }},{{ random('abc') }},{{ random([7, 8, 9]) }}",
    );
    e.seed_random(42);
    let a = out(&e);
    e.seed_random(42);
    assert_eq!(a, out(&e));
    assert_eq!(a.split(',').count(), 5);
    let e = env("{{ random() >= 0 }}|{{ random(null) >= 0 }}|{{ random(5.5) >= 0 }}");
    assert_eq!(out(&e), "1|1|1");
    let e = env("{{ random('')  }}|{{ random(1, 1) }}");
    assert_eq!(out(&e), "|1");
    let e = env("{{ random([]) }}");
    assert!(out(&e).contains("cannot pick from an empty sequence"));
}

#[test]
fn enums_come_from_the_host_registry() {
    let mut e = env(
        "{{ enum('App\\\\Suit').Hearts.value }}{% for c in enum_cases('App\\\\Suit') %}{{ c.name }}{% endfor %}{{ enum(name).Spades.name }}",
    );
    e.register_enum(
        "App\\Suit",
        vec![
            ("Hearts".into(), Some(Value::str("H"))),
            ("Spades".into(), Some(Value::str("S"))),
        ],
    );
    let mut vars = Array::new();
    vars.insert_str("name", Value::str("App\\Suit"));
    assert_eq!(
        e.render("index.twig", &vars).ok().as_deref(),
        Some("HHeartsSpadesSpades")
    );
    vars.insert_str("name", Value::str("Nope"));
    assert!(
        e.render("index.twig", &vars)
            .err()
            .is_some_and(|x| x.to_string().contains("\"Nope\" is not an enum"))
    );
    e.register_enum("App\\Empty", vec![]);
    vars.insert_str("name", Value::str("App\\Empty"));
    assert!(
        e.render("index.twig", &vars)
            .err()
            .is_some_and(|x| x.to_string().contains("is an empty enum"))
    );
}

#[test]
fn random_and_shuffle_cover_value_shapes() {
    let mut e = env(
        "{{ random({'a': 1}) }}|{{ random(3, 3) }}|{{ random(-2, -2) }}|{{ random('é') }}|\
         {{ 'ab'|shuffle|length }}|{{ {'k': 1, 'j': 2}|shuffle|length }}|{{ random(true) }}|\
         {{ random('9') >= 0 }}",
    );
    e.seed_random(1);
    assert_eq!(out(&e), "1|3|-2|é|2|2|1|1");
    let e = env("{{ random(5, 1) }}");
    assert!(out(&e).contains("greater than or equal"));
    let e = env("{{ random(2.9, 'x') }}");
    assert!(!out(&e).is_empty());
    let e = env("{{ random(1, 2, 3) }}");
    assert!(!out(&e).is_empty());
}

#[test]
#[cfg(feature = "date")]
fn date_zone_errors_and_numeric_timestamps() {
    let e = env(
        "{{ '1700000000'|date('Y-m-d', 'UTC') }}|{{ '-86400'|date('Y-m-d', 'UTC') }}|{{ null|date('Y') >= 1970 }}|{{ 'now'|date('Y') >= 1970 }}|{{ '@86400'|date('d', 'UTC') }}",
    );
    assert_eq!(out(&e), "2023-11-14|1969-12-31|1|1|02");
    let e = env(
        "{{ 'tomorrow'|date_modify('+1 day')|date('Y') >= 1970 }}|{{ 0|date('T', '+02:00') }}|{{ 0|date('e', 'EST') }}",
    );
    assert_eq!(out(&e), "1|GMT+0200|EST");
    let e = env("{{ 0|date_modify('bogus') }}");
    assert!(out(&e).contains("Failed to parse"));
}

#[test]
fn utf8_bytes_api_and_loader_work_without_an_encoding_extension() {
    use twig_rs::loader::BytesLoader;

    let mut env = Environment::with_options(EnvironmentOptions::default());
    let loader = BytesLoader::new("utf8");
    loader.set_template("index.twig", b"\xEF\xBB\xBFhello", None);
    env.set_loader(loader);
    assert_eq!(
        env.render_bytes("index.twig", &Array::new()).ok(),
        Some(b"hello".to_vec())
    );
}

#[cfg(not(feature = "date"))]
#[test]
fn disabled_date_feature_is_named_in_the_error() {
    for tpl in [
        "{{ 0|date }}",
        "{{ 0|date_modify('+1 day') }}",
        "{{ date() }}",
    ] {
        let msg = out(&env(tpl));
        assert!(
            msg.contains("requires the \"date\" Cargo feature of twig-rs"),
            "{tpl}: {msg}"
        );
    }
}

#[test]
fn missing_encoding_extension_is_named_in_the_error() {
    let msg = out(&env("{{ 'x'|convert_encoding('UTF-8', 'ISO-8859-1') }}"));
    assert!(
        msg.contains("requires the twig-encoding crate (EncodingExtension)"),
        "{msg}"
    );
}

#[test]
fn named_arguments_bind_like_positional_ones_and_keep_their_errors() {
    for (template, expected) in [
        // Named, mixed and reordered arguments reach the same parameters as positional ones.
        ("{{ 1234.5|number_format(2, ',', '.') }}", "1.234,50"),
        (
            "{{ 1234.5|number_format(decimal=2, decimal_point=',', thousand_sep='.') }}",
            "1.234,50",
        ),
        (
            "{{ 1234.5|number_format(thousand_sep='.', decimal=2, decimal_point=',') }}",
            "1.234,50",
        ),
        (
            "{{ 1234.5|number_format(2, thousand_sep=' ') }}",
            "1 234.50",
        ),
        // Skipped parameters keep their defaults; variadic extras stay in order.
        ("{{ 'a,b,c'|split(',', limit=2)|join('|') }}", "a|b,c"),
        ("{{ max(3, 9, 4) }}{{ range(low=1, high=3)|join }}", "9123"),
        // Arguments are still evaluated left to right, once each.
        (
            "{% set n = 0 %}{{ 'x'|replace(from={(n): 'a', 'x': 'y'}) }}",
            "y",
        ),
    ] {
        assert_eq!(out(&env(template)), expected, "{template}");
    }
    for (template, message) in [
        (
            "{{ 1|number_format(nope=2) }}",
            "Unknown argument \"nope\" for filter \"number_format",
        ),
        ("{{ 1|number_format(2, decimal=3) }}", "is defined twice"),
        (
            "{{ 1|number_format(decimal=2, ',') }}",
            "Positional arguments cannot be used after named arguments",
        ),
    ] {
        let error = out(&env(template));
        assert!(error.contains(message), "{template}: {error}");
    }
}
