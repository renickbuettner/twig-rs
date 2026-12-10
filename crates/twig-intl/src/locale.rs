//! BCP 47 and POSIX locale parsing plus small, dependency-free locale tables.

/// The normalized locale used by the built-in formatters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Locale {
    language: String,
    region: Option<String>,
}

/// Locale-specific numeric and currency punctuation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NumberSymbols {
    /// Decimal separator.
    pub decimal: char,
    /// Grouping separator.
    pub grouping: char,
    /// Whether a currency symbol follows its amount.
    pub currency_suffix: bool,
    /// Whether a space separates a currency symbol and amount.
    pub currency_space: bool,
}

impl Locale {
    /// Parses common BCP 47 tags and POSIX locale names (`de_DE.UTF-8` included).
    pub fn parse(input: &str) -> Self {
        let base = input.split(['.', '@']).next().unwrap_or("en");
        let mut parts = base.split(['-', '_']).filter(|part| !part.is_empty());
        let language = parts.next().unwrap_or("en").to_ascii_lowercase();
        let region = parts
            .find(|part| {
                part.len() == 2 || part.len() == 3 && part.bytes().all(|b| b.is_ascii_digit())
            })
            .map(str::to_ascii_uppercase);
        Self { language, region }
    }

    /// The English locale.
    pub fn english() -> Self {
        Self::parse("en")
    }

    /// The normalized language subtag.
    pub fn language(&self) -> &str {
        &self.language
    }

    /// The normalized region subtag, when present.
    pub fn region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    /// Returns the normalized BCP 47 spelling.
    pub fn tag(&self) -> String {
        match &self.region {
            Some(region) => format!("{}-{region}", self.language),
            None => self.language.clone(),
        }
    }

    /// Selects number punctuation and currency placement.
    pub fn number_symbols(&self) -> NumberSymbols {
        match self.language.as_str() {
            "de" | "es" | "it" | "pt" | "nl" | "pl" | "ru" | "sv" | "da" | "nb" | "fi" | "cs"
            | "tr" => NumberSymbols {
                decimal: ',',
                grouping: if matches!(self.language.as_str(), "ru" | "sv" | "fi") {
                    ' '
                } else {
                    '.'
                },
                currency_suffix: true,
                currency_space: true,
            },
            "fr" => NumberSymbols {
                decimal: ',',
                grouping: ' ',
                currency_suffix: true,
                currency_space: true,
            },
            "ja" | "zh" | "ko" => NumberSymbols {
                decimal: '.',
                grouping: ',',
                currency_suffix: false,
                currency_space: false,
            },
            _ => NumberSymbols {
                decimal: '.',
                grouping: ',',
                currency_suffix: false,
                currency_space: false,
            },
        }
    }

    /// Localized full month name (month is 1-based); unknown languages use English.
    pub fn month_name(&self, month: usize) -> &'static str {
        let table = match self.language.as_str() {
            "de" => &MONTHS_DE,
            "fr" => &MONTHS_FR,
            "es" => &MONTHS_ES,
            "it" => &MONTHS_IT,
            _ => &MONTHS_EN,
        };
        month
            .checked_sub(1)
            .and_then(|i| table.get(i))
            .copied()
            .unwrap_or("")
    }

    /// Localized full weekday name; index 0 is Sunday.
    pub fn weekday_name(&self, weekday: usize) -> &'static str {
        let table = match self.language.as_str() {
            "de" => &WEEKDAYS_DE,
            "fr" => &WEEKDAYS_FR,
            "es" => &WEEKDAYS_ES,
            "it" => &WEEKDAYS_IT,
            _ => &WEEKDAYS_EN,
        };
        table.get(weekday).copied().unwrap_or("")
    }
}

impl Default for Locale {
    fn default() -> Self {
        Self::english()
    }
}

const MONTHS_EN: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const MONTHS_DE: [&str; 12] = [
    "Januar",
    "Februar",
    "März",
    "April",
    "Mai",
    "Juni",
    "Juli",
    "August",
    "September",
    "Oktober",
    "November",
    "Dezember",
];
const MONTHS_FR: [&str; 12] = [
    "janvier",
    "février",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "août",
    "septembre",
    "octobre",
    "novembre",
    "décembre",
];
const MONTHS_ES: [&str; 12] = [
    "enero",
    "febrero",
    "marzo",
    "abril",
    "mayo",
    "junio",
    "julio",
    "agosto",
    "septiembre",
    "octubre",
    "noviembre",
    "diciembre",
];
const MONTHS_IT: [&str; 12] = [
    "gennaio",
    "febbraio",
    "marzo",
    "aprile",
    "maggio",
    "giugno",
    "luglio",
    "agosto",
    "settembre",
    "ottobre",
    "novembre",
    "dicembre",
];
const WEEKDAYS_EN: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];
const WEEKDAYS_DE: [&str; 7] = [
    "Sonntag",
    "Montag",
    "Dienstag",
    "Mittwoch",
    "Donnerstag",
    "Freitag",
    "Samstag",
];
const WEEKDAYS_FR: [&str; 7] = [
    "dimanche", "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi",
];
const WEEKDAYS_ES: [&str; 7] = [
    "domingo",
    "lunes",
    "martes",
    "miércoles",
    "jueves",
    "viernes",
    "sábado",
];
const WEEKDAYS_IT: [&str; 7] = [
    "domenica",
    "lunedì",
    "martedì",
    "mercoledì",
    "giovedì",
    "venerdì",
    "sabato",
];
