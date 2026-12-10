# twig-intl

`twig-intl` is the optional, zero-external-dependency internationalization extension for [`twig-rs`](https://github.com/renickbuettner/twig-rs). Generated locale data comes from ICU 78.3 / CLDR 48.0.

```toml
twig-intl = { version = "0.2.0" }
```

```rust
use twig_intl::IntlExtension;
env.add_extension(IntlExtension::new().with_default_locale("de-DE"))?;
```

## Features

| Feature | Default | Effect |
| --- | --- | --- |
| `all-languages` | yes | all 32 non-English datasets; English is always compiled as the fallback |
| `lang-de`, `lang-ru`, ... | via `all-languages` | one dataset each; `no` selects Norwegian Bokmål (`lang-nb`) |
| `datetime` | yes | `format_datetime`, `format_date` and `format_time`; turns on the `date` feature of `twig-rs` (date parsing and time zones) |

Disable the defaults and name what you need. Leaving out `datetime` drops the date code of `twig-rs` from the build; the three date filters then fail with `filter "format_date" requires the "datetime" Cargo feature of twig-intl`, while numbers, currencies, display names and `timezone_name` keep working.

```toml
# German and Russian, with the date filters
twig-intl = { version = "0.2.0", default-features = false, features = ["datetime", "lang-de", "lang-ru"] }
# numbers and names only
twig-intl = { version = "0.2.0", default-features = false, features = ["lang-de"] }
```

## Locales

Supported languages: English, Spanish, German, French, Italian, Portuguese, Dutch, Polish, Swedish, Danish, Norwegian Bokmål (`nb`), Finnish, Icelandic, Czech, Slovak, Hungarian, Romanian, Bulgarian, Greek, Croatian, Slovenian, Serbian, Ukrainian, Lithuanian, Latvian, Estonian, Irish, Maltese, Catalan, Turkish, Russian, Chinese and Japanese.
Primary tags: `en-US`, `es-ES`, `de-DE`, `fr-FR`, `it-IT`, `pt-BR`, `nl-NL`, `pl-PL`, `sv-SE`, `da-DK`, `nb-NO`, `fi-FI`, `is-IS`, `cs-CZ`, `sk-SK`, `hu-HU`, `ro-RO`, `bg-BG`, `el-GR`, `hr-HR`, `sl-SI`, `sr-Cyrl-RS`, `uk-UA`, `lt-LT`, `lv-LV`, `et-EE`, `ga-IE`, `mt-MT`, `ca-ES`, `tr-TR`, `ru-RU`, `zh-Hans-CN`, `ja-JP`.
Regional variants: `en-US` (default), `en-GB`; `es-ES` (default), `es-MX`, `es-US`; `de-DE` (default), `de-AT`, `de-CH`; `fr-FR` (default), `fr-CA`, `fr-CH`, `fr-BE`; `it-IT` (default), `it-CH`; `pt-BR` (default), `pt-PT`; `nl-NL` (default), `nl-BE`; `sr-Latn`; and `zh-Hans`, `zh-Hant`, `zh-TW`, `zh-Hant-TW`, `zh-HK`, `zh-Hant-HK`, `zh-MO`, `zh-Hant-MO`. Chinese defaults to Simplified (`zh-Hans-CN`); Serbian to Cyrillic.
Locale tags accept `-` or `_`, optional script subtags, and common POSIX suffixes.

## Regenerating data

The generator ships with the crate: `gen/locales.mjs`. It has no npm dependencies, reads Node's built-in `Intl` APIs and rewrites `src/locales/*.rs` and the oracle fixture `tests/cldr.tsv`.

| | |
| --- | --- |
| Command | `node gen/locales.mjs` in the crate directory (`node crates/twig-intl/gen/locales.mjs` in the repository) |
| Runtime the checked-in data came from | Node.js 24.22.1, which carries ICU 78.3 / CLDR 48.0 (`node -p process.versions.icu`) |
| Reproducibility | with that ICU version the output is byte-identical to the published files; another ICU version yields other data, and the first line of every generated file names the version it came from |
| `tests/upstream.tsv` | extracted from the upstream Twig fixtures, which only the repository has (submodule `vendor/twig`); elsewhere the generator keeps the packaged file |
| Check | `cargo test` compares the Rust formatters with `tests/cldr.tsv` |

## Scope and differences from PHP `intl`

The extension implements `format_number`, `format_currency`, `format_datetime`, `format_date`, `format_time`, `country_name`, `language_name`, `currency_name`, `currency_symbol`, `locale_name`, `timezone_name` and `country_timezones`.
It does not implement `format_percent_number`, `format_spellout_number`, `format_duration_number`, `format_list`, `collate`, `country_names`, `language_names`, `currency_names`, `locale_names`, `timezone_names` or `script_names` filters/functions.

Number styles `decimal`, `currency`, `percent` and `scientific` are supported. Spellout, ordinal and duration styles are rejected; unsupported attributes (padding, significant digits, multiplier and rounding increment) are reported rather than ignored.
`rounding_mode` supports ceiling, floor, down, up, half-even, half-down and half-up. Fraction precision is bounded to 100 digits. Dates use the Gregorian calendar only; relative date styles are unsupported.

Zone labels use CLDR long-generic names plus the IANA location component; short pattern `z` uses the zone database abbreviation. Fixed offsets use locale-specific GMT forms.
Daylight/standard-specific long names, localized city labels and all aliases are not guaranteed. `locale_name` formats language and region, not script names. Date conversion uses `twig-rs` timezone data and may differ from PHP `intl` when its timezone database or ICU/CLDR version differs.
The six en-US time/date-time oracle rows are excluded: Node ICU uses ASCII before AM/PM, whereas upstream Twig uses U+202F; generated patterns follow the fixture bytes.

Source and license: [twig-rs repository](https://github.com/renickbuettner/twig-rs).