//! Small static ISO-name tables and common timezone labels.

use crate::locale::Locale;
use crate::number;
use twig_rs::value::Value;

#[derive(Clone, Copy)]
struct Name {
    code: &'static str,
    en: &'static str,
    de: &'static str,
    fr: &'static str,
}

impl Name {
    fn localized(self, locale: &Locale) -> &'static str {
        match locale.language() {
            "de" if !self.de.is_empty() => self.de,
            "fr" if !self.fr.is_empty() => self.fr,
            _ => self.en,
        }
    }
}

#[rustfmt::skip]
const COUNTRIES: &[Name] = &[
    Name { code: "AE", en: "United Arab Emirates", de: "Vereinigte Arabische Emirate", fr: "Émirats arabes unis" },
    Name { code: "AR", en: "Argentina", de: "Argentinien", fr: "Argentine" },
    Name { code: "AT", en: "Austria", de: "Österreich", fr: "Autriche" },
    Name { code: "AU", en: "Australia", de: "Australien", fr: "Australie" },
    Name { code: "BE", en: "Belgium", de: "Belgien", fr: "Belgique" },
    Name { code: "BG", en: "Bulgaria", de: "Bulgarien", fr: "Bulgarie" },
    Name { code: "BR", en: "Brazil", de: "Brasilien", fr: "Brésil" },
    Name { code: "CA", en: "Canada", de: "Kanada", fr: "Canada" },
    Name { code: "CH", en: "Switzerland", de: "Schweiz", fr: "Suisse" },
    Name { code: "CL", en: "Chile", de: "Chile", fr: "Chili" },
    Name { code: "CN", en: "China", de: "China", fr: "Chine" },
    Name { code: "CO", en: "Colombia", de: "Kolumbien", fr: "Colombie" },
    Name { code: "CZ", en: "Czechia", de: "Tschechien", fr: "Tchéquie" },
    Name { code: "DE", en: "Germany", de: "Deutschland", fr: "Allemagne" },
    Name { code: "DK", en: "Denmark", de: "Dänemark", fr: "Danemark" },
    Name { code: "EG", en: "Egypt", de: "Ägypten", fr: "Égypte" },
    Name { code: "ES", en: "Spain", de: "Spanien", fr: "Espagne" },
    Name { code: "FI", en: "Finland", de: "Finnland", fr: "Finlande" },
    Name { code: "FR", en: "France", de: "Frankreich", fr: "France" },
    Name { code: "GB", en: "United Kingdom", de: "Vereinigtes Königreich", fr: "Royaume-Uni" },
    Name { code: "GR", en: "Greece", de: "Griechenland", fr: "Grèce" },
    Name { code: "HK", en: "Hong Kong", de: "Hongkong", fr: "Hong Kong" },
    Name { code: "HU", en: "Hungary", de: "Ungarn", fr: "Hongrie" },
    Name { code: "ID", en: "Indonesia", de: "Indonesien", fr: "Indonésie" },
    Name { code: "IE", en: "Ireland", de: "Irland", fr: "Irlande" },
    Name { code: "IL", en: "Israel", de: "Israel", fr: "Israël" },
    Name { code: "IN", en: "India", de: "Indien", fr: "Inde" },
    Name { code: "IS", en: "Iceland", de: "Island", fr: "Islande" },
    Name { code: "IT", en: "Italy", de: "Italien", fr: "Italie" },
    Name { code: "JP", en: "Japan", de: "Japan", fr: "Japon" },
    Name { code: "KR", en: "South Korea", de: "Südkorea", fr: "Corée du Sud" },
    Name { code: "MX", en: "Mexico", de: "Mexiko", fr: "Mexique" },
    Name { code: "MY", en: "Malaysia", de: "Malaysia", fr: "Malaisie" },
    Name { code: "NG", en: "Nigeria", de: "Nigeria", fr: "Nigeria" },
    Name { code: "NL", en: "Netherlands", de: "Niederlande", fr: "Pays-Bas" },
    Name { code: "NO", en: "Norway", de: "Norwegen", fr: "Norvège" },
    Name { code: "NZ", en: "New Zealand", de: "Neuseeland", fr: "Nouvelle-Zélande" },
    Name { code: "PE", en: "Peru", de: "Peru", fr: "Pérou" },
    Name { code: "PH", en: "Philippines", de: "Philippinen", fr: "Philippines" },
    Name { code: "PK", en: "Pakistan", de: "Pakistan", fr: "Pakistan" },
    Name { code: "PL", en: "Poland", de: "Polen", fr: "Pologne" },
    Name { code: "PT", en: "Portugal", de: "Portugal", fr: "Portugal" },
    Name { code: "RO", en: "Romania", de: "Rumänien", fr: "Roumanie" },
    Name { code: "RU", en: "Russia", de: "Russland", fr: "Russie" },
    Name { code: "SA", en: "Saudi Arabia", de: "Saudi-Arabien", fr: "Arabie saoudite" },
    Name { code: "SE", en: "Sweden", de: "Schweden", fr: "Suède" },
    Name { code: "SG", en: "Singapore", de: "Singapur", fr: "Singapour" },
    Name { code: "TH", en: "Thailand", de: "Thailand", fr: "Thaïlande" },
    Name { code: "TR", en: "Türkiye", de: "Türkei", fr: "Turquie" },
    Name { code: "TW", en: "Taiwan", de: "Taiwan", fr: "Taïwan" },
    Name { code: "UA", en: "Ukraine", de: "Ukraine", fr: "Ukraine" },
    Name { code: "US", en: "United States", de: "Vereinigte Staaten", fr: "États-Unis" },
    Name { code: "VN", en: "Vietnam", de: "Vietnam", fr: "Vietnam" },
    Name { code: "ZA", en: "South Africa", de: "Südafrika", fr: "Afrique du Sud" },
];

#[rustfmt::skip]
const LANGUAGES: &[Name] = &[
    Name { code: "ar", en: "Arabic", de: "Arabisch", fr: "arabe" },
    Name { code: "bg", en: "Bulgarian", de: "Bulgarisch", fr: "bulgare" },
    Name { code: "cs", en: "Czech", de: "Tschechisch", fr: "tchèque" },
    Name { code: "da", en: "Danish", de: "Dänisch", fr: "danois" },
    Name { code: "de", en: "German", de: "Deutsch", fr: "allemand" },
    Name { code: "el", en: "Greek", de: "Griechisch", fr: "grec" },
    Name { code: "en", en: "English", de: "Englisch", fr: "anglais" },
    Name { code: "es", en: "Spanish", de: "Spanisch", fr: "espagnol" },
    Name { code: "fi", en: "Finnish", de: "Finnisch", fr: "finnois" },
    Name { code: "fr", en: "French", de: "Französisch", fr: "français" },
    Name { code: "he", en: "Hebrew", de: "Hebräisch", fr: "hébreu" },
    Name { code: "hi", en: "Hindi", de: "Hindi", fr: "hindi" },
    Name { code: "hu", en: "Hungarian", de: "Ungarisch", fr: "hongrois" },
    Name { code: "id", en: "Indonesian", de: "Indonesisch", fr: "indonésien" },
    Name { code: "it", en: "Italian", de: "Italienisch", fr: "italien" },
    Name { code: "ja", en: "Japanese", de: "Japanisch", fr: "japonais" },
    Name { code: "ko", en: "Korean", de: "Koreanisch", fr: "coréen" },
    Name { code: "nl", en: "Dutch", de: "Niederländisch", fr: "néerlandais" },
    Name { code: "no", en: "Norwegian", de: "Norwegisch", fr: "norvégien" },
    Name { code: "pl", en: "Polish", de: "Polnisch", fr: "polonais" },
    Name { code: "pt", en: "Portuguese", de: "Portugiesisch", fr: "portugais" },
    Name { code: "ro", en: "Romanian", de: "Rumänisch", fr: "roumain" },
    Name { code: "ru", en: "Russian", de: "Russisch", fr: "russe" },
    Name { code: "sv", en: "Swedish", de: "Schwedisch", fr: "suédois" },
    Name { code: "th", en: "Thai", de: "Thailändisch", fr: "thaï" },
    Name { code: "tr", en: "Turkish", de: "Türkisch", fr: "turc" },
    Name { code: "uk", en: "Ukrainian", de: "Ukrainisch", fr: "ukrainien" },
    Name { code: "vi", en: "Vietnamese", de: "Vietnamesisch", fr: "vietnamien" },
    Name { code: "zh", en: "Chinese", de: "Chinesisch", fr: "chinois" },
];

#[rustfmt::skip]
const CURRENCIES: &[Name] = &[
    Name { code: "AUD", en: "Australian dollar", de: "Australischer Dollar", fr: "dollar australien" },
    Name { code: "BRL", en: "Brazilian real", de: "Brasilianischer Real", fr: "réal brésilien" },
    Name { code: "CAD", en: "Canadian dollar", de: "Kanadischer Dollar", fr: "dollar canadien" },
    Name { code: "CHF", en: "Swiss franc", de: "Schweizer Franken", fr: "franc suisse" },
    Name { code: "CNY", en: "Chinese yuan", de: "Renminbi", fr: "yuan chinois" },
    Name { code: "CZK", en: "Czech koruna", de: "Tschechische Krone", fr: "couronne tchèque" },
    Name { code: "DKK", en: "Danish krone", de: "Dänische Krone", fr: "couronne danoise" },
    Name { code: "EUR", en: "Euro", de: "Euro", fr: "euro" },
    Name { code: "GBP", en: "British pound", de: "Britisches Pfund", fr: "livre sterling" },
    Name { code: "HKD", en: "Hong Kong dollar", de: "Hongkong-Dollar", fr: "dollar de Hong Kong" },
    Name { code: "INR", en: "Indian rupee", de: "Indische Rupie", fr: "roupie indienne" },
    Name { code: "JPY", en: "Japanese yen", de: "Japanischer Yen", fr: "yen japonais" },
    Name { code: "KRW", en: "South Korean won", de: "Südkoreanischer Won", fr: "won sud-coréen" },
    Name { code: "MXN", en: "Mexican peso", de: "Mexikanischer Peso", fr: "peso mexicain" },
    Name { code: "NOK", en: "Norwegian krone", de: "Norwegische Krone", fr: "couronne norvégienne" },
    Name { code: "NZD", en: "New Zealand dollar", de: "Neuseeland-Dollar", fr: "dollar néo-zélandais" },
    Name { code: "PLN", en: "Polish złoty", de: "Polnischer Złoty", fr: "złoty polonais" },
    Name { code: "SEK", en: "Swedish krona", de: "Schwedische Krone", fr: "couronne suédoise" },
    Name { code: "SGD", en: "Singapore dollar", de: "Singapur-Dollar", fr: "dollar de Singapour" },
    Name { code: "TRY", en: "Turkish lira", de: "Türkische Lira", fr: "livre turque" },
    Name { code: "USD", en: "US dollar", de: "US-Dollar", fr: "dollar des États-Unis" },
];

fn find(table: &[Name], code: &str) -> Option<Name> {
    table
        .iter()
        .find(|entry| entry.code.eq_ignore_ascii_case(code))
        .copied()
}

/// Returns a localized ISO 3166-1 alpha-2 country name, falling back to the supplied code.
pub(crate) fn country_name(code: &str, locale: &str) -> String {
    let locale = Locale::parse(locale);
    find(COUNTRIES, code).map_or_else(
        || code.to_ascii_uppercase(),
        |name| name.localized(&locale).to_owned(),
    )
}

/// Returns a localized ISO 639-1 language name, falling back to the supplied code.
pub(crate) fn language_name(code: &str, locale: &str) -> String {
    let locale = Locale::parse(locale);
    find(LANGUAGES, code).map_or_else(
        || code.to_ascii_lowercase(),
        |name| name.localized(&locale).to_owned(),
    )
}

/// Returns a localized common ISO 4217 currency name.
pub(crate) fn currency_name(code: &str, locale: &str) -> String {
    let locale = Locale::parse(locale);
    find(CURRENCIES, code).map_or_else(
        || code.to_ascii_uppercase(),
        |name| name.localized(&locale).to_owned(),
    )
}

/// Returns the common symbol for an ISO currency code.
pub(crate) fn currency_symbol(code: &str, _locale: &str) -> String {
    number::currency_symbol(code)
}

/// Returns a localized display name for a locale tag.
pub(crate) fn locale_name(code: &str, locale: &str) -> String {
    let parsed = Locale::parse(code);
    let language = language_name(parsed.language(), locale);
    match parsed.region() {
        Some(region) => format!("{language} ({})", country_name(region, locale)),
        None => language,
    }
}

/// Returns a common localized label for a timezone, or its IANA spelling.
pub(crate) fn timezone_name(timezone: &str, locale: &str) -> String {
    let language = Locale::parse(locale);
    match (timezone, language.language()) {
        ("UTC" | "Etc/UTC", "de") => "Koordinierte Weltzeit".to_owned(),
        ("UTC" | "Etc/UTC", "fr") => "temps universel coordonné".to_owned(),
        ("UTC" | "Etc/UTC", _) => "Coordinated Universal Time".to_owned(),
        ("America/New_York", "de") => "Nordamerikanische Ostküstenzeit".to_owned(),
        ("America/New_York", "fr") => "heure de l’Est nord-américain".to_owned(),
        ("America/New_York", _) => "Eastern Time".to_owned(),
        ("America/Los_Angeles", "de") => "Nordamerikanische Pazifikzeit".to_owned(),
        ("America/Los_Angeles", "fr") => "heure du Pacifique nord-américain".to_owned(),
        ("America/Los_Angeles", _) => "Pacific Time".to_owned(),
        ("Europe/London", "de") => "Britische Zeit".to_owned(),
        ("Europe/London", "fr") => "heure du Royaume-Uni".to_owned(),
        ("Europe/London", _) => "United Kingdom Time".to_owned(),
        ("Europe/Paris", "de") => "Mitteleuropäische Zeit".to_owned(),
        ("Europe/Paris", "fr") => "heure d’Europe centrale".to_owned(),
        ("Europe/Paris", _) => "Central European Time".to_owned(),
        _ => timezone.to_owned(),
    }
}

/// Returns common IANA timezone identifiers for a major ISO 3166-1 alpha-2 country code.
pub(crate) fn country_timezones(code: &str) -> Value {
    let zones: &[&str] = match code.to_ascii_uppercase().as_str() {
        "AU" => &["Australia/Sydney", "Australia/Melbourne", "Australia/Perth"],
        "BR" => &["America/Sao_Paulo", "America/Manaus", "America/Belem"],
        "CA" => &[
            "America/Toronto",
            "America/Vancouver",
            "America/Edmonton",
            "America/Winnipeg",
        ],
        "CH" => &["Europe/Zurich"],
        "CN" => &["Asia/Shanghai", "Asia/Urumqi"],
        "DE" => &["Europe/Berlin"],
        "ES" => &["Europe/Madrid", "Atlantic/Canary"],
        "FR" => &["Europe/Paris"],
        "GB" => &["Europe/London"],
        "IN" => &["Asia/Kolkata"],
        "IT" => &["Europe/Rome"],
        "JP" => &["Asia/Tokyo"],
        "MX" => &["America/Mexico_City", "America/Cancun", "America/Tijuana"],
        "NZ" => &["Pacific/Auckland", "Pacific/Chatham"],
        "RU" => &[
            "Europe/Moscow",
            "Asia/Yekaterinburg",
            "Asia/Novosibirsk",
            "Asia/Vladivostok",
        ],
        "US" => &[
            "America/New_York",
            "America/Chicago",
            "America/Denver",
            "America/Los_Angeles",
            "Pacific/Honolulu",
        ],
        _ => &[],
    };
    Value::list(zones.iter().copied().map(Value::from))
}
