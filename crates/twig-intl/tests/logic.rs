#[cfg(feature = "datetime")]
use std::sync::Arc;
use twig_intl::locale::Locale;
use twig_intl::{IntlExtension, number};
use twig_rs::env::Autoescape;
#[cfg(feature = "datetime")]
use twig_rs::ext::core::date::{DateTimeValue, Zone};
use twig_rs::loader::ArrayLoader;
use twig_rs::value::Value;
use twig_rs::{Array, Environment};

fn render_with(
    locale: &str,
    template: &str,
    context: Array,
    default_zone: Option<&str>,
) -> Result<String, String> {
    let mut env = Environment::builder()
        .loader(ArrayLoader::with_templates([("test.twig", template)]))
        .autoescape(Autoescape::Off)
        .build()
        .map_err(|error| error.to_string())?;
    if let Some(zone) = default_zone {
        env.set_default_timezone(zone)
            .map_err(|error| error.to_string())?;
    }
    env.add_extension(IntlExtension::new().with_default_locale(locale))
        .map_err(|error| error.to_string())?;
    env.render("test.twig", context)
        .map_err(|error| error.to_string())
}

fn render(locale: &str, template: &str) -> String {
    render_with(locale, template, Array::new(), None)
        .unwrap_or_else(|error| panic!("{locale}: {template}: {error}"))
}

fn render_error(template: &str) -> String {
    render_with("en", template, Array::new(), None).unwrap_err()
}

#[test]
fn parses_and_normalizes_language_script_region_and_posix_tags() {
    let compiled = |language: &str| twig_intl::locale::compiled_languages().any(|l| l == language);
    for (input, expected) in [
        ("EN_gb.UTF-8", "en-GB"),
        ("zh-Hant-TW", "zh-Hant-TW"),
        ("zh_Hans_CN", "zh-Hans-CN"),
        ("sr-Latn", "sr-Latn"),
        ("no_NO", "nb-NO"),
        ("unknown-RU", "en-RU"),
    ] {
        // A language that is compiled out parses as English, covered by the last row.
        if compiled(expected.split('-').next().unwrap_or(expected)) {
            assert_eq!(Locale::parse(input).tag(), expected, "{input}");
        }
    }
    if compiled("zh") {
        assert_eq!(Locale::parse("zh-Hant-TW").script(), Some("Hant"));
        assert_eq!(Locale::parse("zh-Hant-TW").region(), Some("TW"));
    }
    assert_eq!(Locale::parse("not-a-locale").language(), "en");
    assert_eq!(Locale::default(), Locale::english());
}

#[test]
fn uses_locale_specific_symbols_and_name_fallbacks() {
    if cfg!(feature = "lang-fr") {
        let french = Locale::parse("fr-FR").number_symbols();
        assert_eq!(
            (french.decimal, french.grouping, french.min_grouping_digits),
            (',', '\u{202f}', 1)
        );
    }
    assert_eq!(
        Locale::parse("fa-IR").number_symbols(),
        Locale::english().number_symbols()
    );
    assert_eq!(Locale::parse("zz").month_name(0), "");
    if cfg!(feature = "lang-de") {
        assert_eq!(Locale::parse("de").month_name(13), "");
    }
    if cfg!(feature = "lang-it") {
        assert_eq!(Locale::parse("it").weekday_name(9), "");
    }
    for (enabled, locale, template, expected) in [
        (
            cfg!(feature = "lang-zh"),
            "zh-Hant-TW",
            "{{ 'en-US'|locale_name }}",
            "英文（美國）",
        ),
        (
            cfg!(feature = "lang-fr"),
            "fr",
            "{{ 'USD'|currency_symbol }}",
            "$US",
        ),
        (true, "en", "{{ 'CHF'|currency_symbol }}", "CHF"),
    ] {
        if enabled {
            assert_eq!(render(locale, template), expected, "{template}");
        }
    }
    assert!(twig_intl::names::timezone_ids().len() > 400);
}

#[test]
fn formats_number_types_scientific_currency_and_special_values() {
    for (number_type, value, expected) in [
        ("default", Value::Float(-12.5), "-12.5"),
        ("int32", Value::Float(-12.5), "-12"),
        ("int64", Value::Float(-12.5), "-12"),
        ("double", Value::Float(-12.5), "-12.5"),
        ("int32", Value::Float(2_147_483_648.0), "-2,147,483,648"),
        (
            "int64",
            Value::str("9223372036854775808"),
            "-9,223,372,036,854,775,808",
        ),
        ("currency", Value::Float(-12.5), "-12.5"),
    ] {
        assert_eq!(
            number::format_number(&value, None, "decimal", number_type, Some("en")).unwrap(),
            expected,
            "{number_type}"
        );
    }
    assert_eq!(
        render("en", "{{ 1234.56789|format_number({}, 'scientific') }}"),
        "1.23456789E3"
    );
    assert_eq!(
        number::format_currency(&Value::Float(-1234.5), "EUR", None, Some("en")).unwrap(),
        "-€1,234.50"
    );
    let mut attrs = Array::new();
    attrs.insert_str("grouping_used", Value::Bool(false));
    for (value, expected) in [
        (Value::Int(1_234_567), "1234567".to_owned()),
        (Value::Float(1e100), format!("1{}", "0".repeat(100))),
        (Value::Float(1e308), format!("1{}", "0".repeat(308))),
    ] {
        assert_eq!(
            number::format_number(&value, Some(&attrs), "decimal", "double", Some("en")).unwrap(),
            expected
        );
    }
    for (value, fraction_digits, expected) in [
        (
            Value::Float(1.234_567_890_123_456_7e30),
            0,
            "1,234,567,890,123,456,700,000,000,000,000".to_owned(),
        ),
        (Value::Float(1e-7), 7, "0.0000001".to_owned()),
        (Value::Int(1), 100, format!("1.{}", "0".repeat(100))),
        (Value::Float(1e-300), 100, format!("0.{}", "0".repeat(100))),
    ] {
        let mut attrs = Array::new();
        attrs.insert_str("fraction_digit", Value::Int(fraction_digits));
        assert_eq!(
            number::format_number(&value, Some(&attrs), "decimal", "double", Some("en")).unwrap(),
            expected
        );
    }
    for (value, expected) in [
        (Value::Float(f64::INFINITY), "∞"),
        (Value::Float(f64::NEG_INFINITY), "-∞"),
        (Value::Float(f64::NAN), "NaN"),
    ] {
        assert_eq!(
            number::format_number(&value, None, "decimal", "double", Some("en")).unwrap(),
            expected
        );
    }
}

#[test]
fn applies_all_number_rounding_modes() {
    for (input, mode, expected) in [
        (1.25, "ceiling", "1.3"),
        (1.25, "floor", "1.2"),
        (1.25, "down", "1.2"),
        (1.25, "up", "1.3"),
        (1.25, "halfeven", "1.2"),
        (1.25, "halfdown", "1.2"),
        (1.25, "halfup", "1.3"),
        (-1.25, "ceiling", "-1.2"),
        (-1.25, "floor", "-1.3"),
        (-1.25, "down", "-1.2"),
        (-1.25, "up", "-1.3"),
        (-1.25, "halfeven", "-1.2"),
        (-1.25, "halfdown", "-1.2"),
        (-1.25, "halfup", "-1.3"),
        (1.35, "halfeven", "1.4"),
        (-1.35, "halfeven", "-1.4"),
        (1.35, "halfdown", "1.3"),
        (-1.35, "halfdown", "-1.3"),
        (1.35, "halfup", "1.4"),
        (-1.35, "halfup", "-1.4"),
        (1.26, "halfdown", "1.3"),
        (-1.26, "halfdown", "-1.3"),
        (1.251, "halfeven", "1.3"),
        (-1.251, "halfeven", "-1.3"),
        (-1.21, "floor", "-1.3"),
        (-1.21, "ceiling", "-1.2"),
    ] {
        let mut attrs = Array::new();
        attrs.insert_str("fraction_digit", Value::Int(1));
        attrs.insert_str("rounding_mode", Value::str(mode));
        assert_eq!(
            number::format_number(
                &Value::Float(input),
                Some(&attrs),
                "decimal",
                "double",
                Some("en")
            )
            .unwrap(),
            expected,
            "{mode}({input})"
        );
    }
}

#[cfg(feature = "datetime")]
#[test]
fn implements_pattern_widths_quoting_and_localized_zones() {
    let pattern = "y yy yyyy M MM MMM MMMM LLLL d dd E EEE EEEE c cc ccc cccc H HH h hh K KK k kk m mm s ss a B z zzzz Z ZZZZ ZZZZZ";
    let template = format!(
        "{{{{ '2006-01-04T13:05:07Z'|format_datetime('none', 'none', \"{pattern}\", 'UTC') }}}}"
    );
    assert_eq!(
        render("en", &template),
        "2006 06 2006 1 01 Jan January January 4 04 Wed Wed Wednesday 4 04 Wed Wednesday 13 13 1 01 1 01 14 14 5 05 7 07 PM PM UTC Coordinated Universal Time +0000 GMT+00:00 +00:00"
    );
    for (template, expected) in [
        (
            "{{ '2024-03-05T15:06:07Z'|format_date('none', \"yyyy-MM-dd 'at''s'\") }}",
            "2024-03-05 at's",
        ),
        (
            "{{ '2024-03-05T15:06:07Z'|format_date('none', \"yyyy 'year' MM\") }}",
            "2024 year 03",
        ),
    ] {
        assert_eq!(render("en", template), expected);
    }
}

#[cfg(feature = "datetime")]
#[test]
fn honors_timezone_tristate_and_parses_strings_before_conversion() {
    let source_zone = Zone::parse("America/New_York").unwrap();
    let date = DateTimeValue::new(1_704_369_600, 0, source_zone, false);
    let mut context = Array::new();
    context.insert_str("date", Value::Object(Arc::new(date)));
    assert_eq!(
        render_with(
            "en",
            "{{ date|format_time('short', 'HH:mm zzzz', false) }}",
            context.clone(),
            None
        )
        .unwrap(),
        "07:00 Eastern Time (New York)"
    );
    assert_eq!(
        render_with(
            "en",
            "{{ date|format_time('short', 'HH:mm zzzz') }}",
            context,
            None
        )
        .unwrap(),
        "12:00 Coordinated Universal Time"
    );
    assert_eq!(
        render_with(
            "en",
            "{{ '2024-01-04 01:00:00'|format_time('short', 'HH:mm zzzz', 'UTC') }}",
            Array::new(),
            Some("America/New_York")
        )
        .unwrap(),
        "06:00 Coordinated Universal Time"
    );
}

#[test]
fn rejects_unsupported_values_styles_attributes_calendars_and_patterns() {
    for (template, expected) in [
        (
            "{{ 'abc'|format_number }}",
            "Unable to format the given number",
        ),
        (
            "{{ []|format_number }}",
            "Unable to format the given number",
        ),
        (
            "{{ true|format_number }}",
            "Unable to format the given number",
        ),
        (
            "{{ null|format_number }}",
            "Unable to format the given number",
        ),
        (
            "{{ '1e'|format_number }}",
            "Unable to format the given number",
        ),
        (
            "{{ 1|format_number({'fraction_digit': -1}) }}",
            "The number formatter attribute \"fraction_digit\" must be a non-negative integer",
        ),
        (
            "{{ 1|format_number({'min_fraction_digit': 2, 'max_fraction_digit': 1}) }}",
            "minimum fraction digits cannot exceed the maximum fraction digits",
        ),
        (
            "{{ 1|format_number({}, 'other') }}",
            "The style \"other\" does not exist, known styles are: \"decimal\", \"currency\", \"percent\", \"scientific\", \"spellout\", \"ordinal\", \"duration\"",
        ),
        (
            "{{ 1|format_number({}, 'decimal', 'integer') }}",
            "The type \"integer\" does not exist, known types are: \"default\", \"int32\", \"int64\", \"double\"",
        ),
        (
            "{{ 1|format_number({'unknown': 1}) }}",
            "The number formatter attribute \"unknown\" does not exist, known attributes are: \"grouping_used\", \"decimal_always_shown\", \"max_integer_digit\", \"min_integer_digit\", \"integer_digit\", \"max_fraction_digit\", \"min_fraction_digit\", \"fraction_digit\", \"multiplier\", \"grouping_size\", \"rounding_mode\", \"rounding_increment\", \"format_width\", \"padding_position\", \"secondary_grouping_size\", \"significant_digits_used\", \"min_significant_digits_used\", \"max_significant_digits_used\", \"lenient_parse\"",
        ),
        (
            "{{ 1|format_number({'rounding_mode': 'nearest'}) }}",
            "The number formatter rounding mode \"nearest\" does not exist, known modes are: \"ceiling\", \"floor\", \"down\", \"up\", \"halfeven\", \"halfdown\", \"halfup\"",
        ),
        (
            "{{ 1|format_number({'rounding_increment': 5}) }}",
            "The number formatter attribute \"rounding_increment\" is not supported",
        ),
        (
            "{{ 1|format_number({'fraction_digit': 101}) }}",
            "maximum supported value of 100",
        ),
        (
            "{{ 1|format_number({'fraction_digit': 'bad'}) }}",
            "must be a non-negative integer",
        ),
        (
            "{{ 1|format_number({'min_fraction_digit': 101}) }}",
            "maximum supported value of 100",
        ),
        (
            "{{ 1|format_number({'min_integer_digit': 2, 'max_integer_digit': 1}) }}",
            "minimum integer digits cannot exceed the maximum integer digits",
        ),
        (
            "{{ 1|format_number({}, 'spellout') }}",
            "number style is not supported",
        ),
        (
            "{{ '2024-01-01'|format_date('unexpected') }}",
            "The date format \"unexpected\" does not exist, known formats are: \"none\", \"short\", \"medium\", \"long\", \"full\"",
        ),
        (
            "{{ '2024-01-01'|format_time('unexpected') }}",
            r#"The time format "unexpected" does not exist, known formats are: "none", "short", "medium", "long", "full""#,
        ),
        (
            "{{ '2024-01-01'|format_date('relative_short') }}",
            "The \"relative_short\" date format is not supported by twig-intl",
        ),
        (
            "{{ '2024-01-01'|format_date('none', 'yyyy QQQ') }}",
            "Unsupported date pattern letter \"Q\"",
        ),
        (
            "{{ '2024-01-01'|format_date('none', '', null, 'buddhist') }}",
            "calendar \"buddhist\" is not supported",
        ),
        (
            "{{ '2024-01-01'|format_date('none', '', 'Not/AZone') }}",
            "Unknown or bad timezone (Not/AZone)",
        ),
        (
            "{{ '2024-01-01'|format_date('none', '', 'UTC', false) }}",
            "The calendar must be a string or null",
        ),
        (
            "{{ '2024-01-01'|format_date('none', '', true) }}",
            "The timezone must be null, false, or a time zone name",
        ),
    ] {
        // The date filters only validate their arguments when they are compiled in.
        let dated = template.contains("|format_date") || template.contains("|format_time");
        if dated && !cfg!(feature = "datetime") {
            continue;
        }
        let actual = render_error(template);
        assert!(actual.contains(expected), "{template}: {actual}");
    }
}

#[cfg(not(feature = "datetime"))]
#[test]
fn date_filters_name_the_missing_feature() {
    for (name, template) in [
        ("format_datetime", "{{ '2024-01-01'|format_datetime }}"),
        ("format_date", "{{ '2024-01-01'|format_date('short') }}"),
        (
            "format_time",
            "{{ '2024-01-01'|format_time('short', '', 'UTC', 'gregorian', 'de') }}",
        ),
    ] {
        assert!(
            render_error(template).contains(&format!(
                "filter \"{name}\" requires the \"datetime\" Cargo feature of twig-intl"
            )),
            "{template}"
        );
    }
    // The names that do not need dates keep working.
    assert_eq!(
        render("en", "{{ 'Europe/Paris'|timezone_name }}"),
        "Central European Time (Paris)"
    );
}

#[cfg(feature = "datetime")]
#[test]
fn covers_standalone_months_weekday_numbering_and_fixed_zone_names() {
    for (enabled, locale, template, expected) in [
        (
            cfg!(feature = "lang-ru"),
            "ru-RU",
            "{{ '2006-01-04T13:05:07Z'|format_date('none', 'MMMM|LLLL') }}",
            "января|январь",
        ),
        (
            cfg!(feature = "lang-fr"),
            "fr-FR",
            "{{ '2006-01-04T13:05:07Z'|format_date('none', 'c') }}",
            "3",
        ),
        (
            cfg!(feature = "lang-fr"),
            "fr-FR",
            "{{ '2006-01-04T13:05:07Z'|format_time('short', 'zzzz', '+05:30') }}",
            "UTC+05:30",
        ),
    ] {
        if enabled {
            assert_eq!(render(locale, template), expected);
        }
    }
}

#[cfg(feature = "datetime")]
#[test]
fn uses_php_default_zone_for_naive_strings_and_the_environment_clock() {
    let template = "{{ '2024-01-04 01:00:00'|format_time('short', 'HH:mm') }}";
    let mut env = Environment::new();
    env.set_loader(ArrayLoader::with_templates([("test.twig", template)]));
    env.set_default_timezone("America/New_York").unwrap();
    env.set_timezone("Asia/Tokyo").unwrap();
    env.add_extension(IntlExtension::new()).unwrap();
    assert_eq!(env.render("test.twig", Array::new()).unwrap(), "15:00");

    let mut env = Environment::new();
    env.set_loader(ArrayLoader::with_templates([("test.twig", "{{ null|format_date('none', 'yyyy-MM-dd') }}|{{ 'now'|format_date('none', 'yyyy-MM-dd') }}")]));
    env.set_clock(|| (0, 0));
    env.add_extension(IntlExtension::new()).unwrap();
    assert_eq!(
        env.render("test.twig", Array::new()).unwrap(),
        "1970-01-01|1970-01-01"
    );
}
