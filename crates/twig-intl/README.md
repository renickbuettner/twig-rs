# twig-intl

`twig-intl` is an optional zero-external-dependency internationalization extension for
[`twig-rs`](https://github.com/renickbuettner/twig-rs). It provides localized number,
currency, date, and common name formatting inspired by `twig/intl-extra`.

```toml
twig-intl = { version = "0.2.0" }
```

```rust
use twig_intl::IntlExtension;

env.add_extension(IntlExtension::new().with_default_locale("de-DE"))?;
```

The extension registers the `format_number`, `format_currency`, `format_datetime`,
`format_date`, `format_time`, `country_name`, `language_name`, `currency_name`,
`currency_symbol`, `locale_name`, and `timezone_name` filters, plus the
`country_timezones` function. Locale names accept BCP 47 tags and common POSIX forms such as
`de_DE`; unknown localized names fall back to English.

See the [repository](https://github.com/renickbuettner/twig-rs) for source and license details.
