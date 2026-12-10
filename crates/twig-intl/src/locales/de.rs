// Generated from ICU 78.3 (CLDR 48.0); do not edit.

use super::{
    CurrencyNames, CurrencySymbols, DateData, LanguageNames, LocaleData, LocaleNames, MonthNames, Names,
    NamesData, NumberData, RegionNames, WeekdayNames, ZoneNames,
};

#[rustfmt::skip]
static DE_NUMBER_CURRENCY_SYMBOLS: CurrencySymbols = CurrencySymbols::new(&[
    (7u16, "AU$"), (19u16, "R$"), (25u16, "CA$"), (29u16, "CN¥"),
    (43u16, "€"), (46u16, "£"), (54u16, "HK$"), (60u16, "₪"),
    (61u16, "₹"), (67u16, "¥"), (73u16, "₩"), (94u16, "MX$"),
    (102u16, "NZ$"), (132u16, "฿"), (139u16, "NT$"), (143u16, "$"),
    (147u16, "₫"), (150u16, "FCFA"), (151u16, "EC$"), (152u16, "Cg."),
    (154u16, "F CFA"), (155u16, "CFPF"),
]);

#[rustfmt::skip]
const DE_NUMBER: NumberData = NumberData {
    decimal: ',',
    grouping: '.',
    minus: "-",
    infinity: "∞",
    nan: "NaN",
    percent_sign: "%",
    min_grouping_digits: 1u8,
    currency_decimal: ',',
    currency_grouping: '.',
    percent_positive: "{number} {percent}",
    percent_negative: "{minus}{number} {percent}",
    currency_positive: "{number} {currency}",
    currency_negative: "{minus}{number} {currency}",
    currency_symbols: &DE_NUMBER_CURRENCY_SYMBOLS,
};

#[rustfmt::skip]
const DE_DATE_MONTHS_FORMAT_WIDE: MonthNames = MonthNames::new([
    "Januar", "Februar", "März", "April",
    "Mai", "Juni", "Juli", "August",
    "September", "Oktober", "November", "Dezember",
]);

#[rustfmt::skip]
const DE_DATE_MONTHS_FORMAT_ABBREVIATED: MonthNames = MonthNames::new([
    "Jan.", "Feb.", "März", "Apr.",
    "Mai", "Juni", "Juli", "Aug.",
    "Sept.", "Okt.", "Nov.", "Dez.",
]);

#[rustfmt::skip]
const DE_DATE_MONTHS_STANDALONE_ABBREVIATED: MonthNames = MonthNames::new([
    "Jan", "Feb", "Mär", "Apr",
    "Mai", "Jun", "Jul", "Aug",
    "Sep", "Okt", "Nov", "Dez",
]);

#[rustfmt::skip]
const DE_DATE_WEEKDAYS_WIDE: WeekdayNames = WeekdayNames::new([
    "Sonntag", "Montag", "Dienstag", "Mittwoch",
    "Donnerstag", "Freitag", "Samstag",
]);

#[rustfmt::skip]
const DE_DATE_WEEKDAYS_ABBREVIATED: WeekdayNames = WeekdayNames::new([
    "So.", "Mo.", "Di.", "Mi.",
    "Do.", "Fr.", "Sa.",
]);

#[rustfmt::skip]
const DE_DATE_DATE_PATTERNS: [&str; 4] = ["dd'.'MM'.'yy", "dd'.'MM'.'yyyy", "d'. 'MMMM' 'yyyy", "EEEE', 'd'. 'MMMM' 'yyyy"];

#[rustfmt::skip]
const DE_DATE_TIME_PATTERNS: [&str; 4] = ["HH':'mm", "HH':'mm':'ss", "HH':'mm':'ss' 'z", "HH':'mm':'ss' 'zzzz"];

#[rustfmt::skip]
const DE_DATE_DATETIME_PATTERNS: [&str; 4] = ["{date}, {time}", "{date}, {time}", "{date} um {time}", "{date} um {time}"];

#[rustfmt::skip]
const DE_DATE: DateData = DateData {
    months_format_wide: DE_DATE_MONTHS_FORMAT_WIDE,
    months_format_abbreviated: DE_DATE_MONTHS_FORMAT_ABBREVIATED,
    months_standalone_wide: DE_DATE_MONTHS_FORMAT_WIDE,
    months_standalone_abbreviated: DE_DATE_MONTHS_STANDALONE_ABBREVIATED,
    weekdays_wide: DE_DATE_WEEKDAYS_WIDE,
    weekdays_abbreviated: DE_DATE_WEEKDAYS_ABBREVIATED,
    first_weekday: 1u8,
    am: "AM",
    pm: "PM",
    date_patterns: DE_DATE_DATE_PATTERNS,
    flexible_am: "AM",
    flexible_pm: "PM",
    time_patterns: DE_DATE_TIME_PATTERNS,
    datetime_patterns: DE_DATE_DATETIME_PATTERNS,
};

#[rustfmt::skip]
static DE_NAMES_REGIONS: RegionNames = Names::new("Andorra|Vereinigte Arabische Emirate|Afghanistan|Antigua und Barbuda|Anguilla|Albanien|Armenien|Angola|Antarktis|Argentinien|Amerikanisch-Samoa|Österreich|Australien|Aruba|Ålandinseln|Aserbaidschan|Bosnien und Herzegowina|Barbados|Bangladesch|Belgien|Burkina Faso|Bulgarien|Bahrain|Burundi|Benin|St. Barthélemy|Bermuda|Brunei Darussalam|\
    Bolivien|Karibische Niederlande|Brasilien|Bahamas|Bhutan|Bouvetinsel|Botsuana|Belarus|Belize|Kanada|Kokosinseln|Kongo-Kinshasa|Zentralafrikanische Republik|Kongo-Brazzaville|Schweiz|Côte d’Ivoire|Cookinseln|Chile|Kamerun|China|Kolumbien|Costa Rica|Kuba|Cabo Verde|Curaçao|Weihnachtsinsel|Zypern|Tschechien|Deutschland|Dschibuti|Dänemark|\
    Dominica|Dominikanische Republik|Algerien|Ecuador|Estland|Ägypten|Westsahara|Eritrea|Spanien|Äthiopien|Finnland|Fidschi|Falklandinseln|Mikronesien|Färöer|Frankreich|Gabun|Vereinigtes Königreich|Grenada|Georgien|Französisch-Guayana|Guernsey|Ghana|Gibraltar|Grönland|Gambia|Guinea|Guadeloupe|Äquatorialguinea|Griechenland|\
    Südgeorgien und die Südlichen Sandwichinseln|Guatemala|Guam|Guinea-Bissau|Guyana|Sonderverwaltungsregion Hongkong|Heard und McDonaldinseln|Honduras|Kroatien|Haiti|Ungarn|Indonesien|Irland|Israel|Isle of Man|Indien|Britisches Territorium im Indischen Ozean|Irak|Iran|Island|Italien|Jersey|Jamaika|Jordanien|Japan|Kenia|Kirgisistan|\
    Kambodscha|Kiribati|Komoren|St. Kitts und Nevis|Nordkorea|Südkorea|Kuwait|Kaimaninseln|Kasachstan|Laos|Libanon|St. Lucia|Liechtenstein|Sri Lanka|Liberia|Lesotho|Litauen|Luxemburg|Lettland|Libyen|Marokko|Monaco|Republik Moldau|Montenegro|St. Martin|Madagaskar|Marshallinseln|Nordmazedonien|Mali|Myanmar|Mongolei|\
    Sonderverwaltungsregion Macau|Nördliche Marianen|Martinique|Mauretanien|Montserrat|Malta|Mauritius|Malediven|Malawi|Mexiko|Malaysia|Mosambik|Namibia|Neukaledonien|Niger|Norfolkinsel|Nigeria|Nicaragua|Niederlande|Norwegen|Nepal|Nauru|Niue|Neuseeland|Oman|Panama|Peru|Französisch-Polynesien|Papua-Neuguinea|Philippinen|Pakistan|Polen|\
    St. Pierre und Miquelon|Pitcairninseln|Puerto Rico|Palästinensische Autonomiegebiete|Portugal|Palau|Paraguay|Katar|Réunion|Rumänien|Serbien|Russland|Ruanda|Saudi-Arabien|Salomonen|Seychellen|Sudan|Schweden|Singapur|St. Helena|Slowenien|Spitzbergen und Jan Mayen|Slowakei|Sierra Leone|San Marino|Senegal|Somalia|Suriname|Südsudan|\
    São Tomé und Príncipe|El Salvador|Sint Maarten|Syrien|Eswatini|Turks- und Caicosinseln|Tschad|Französische Süd- und Antarktisgebiete|Togo|Thailand|Tadschikistan|Tokelau|Timor-Leste|Turkmenistan|Tunesien|Tonga|Türkei|Trinidad und Tobago|Tuvalu|Taiwan|Tansania|Ukraine|Uganda|Amerikanische Überseeinseln|Vereinigte Staaten|Uruguay|Usbekistan|\
    Vatikanstadt|St. Vincent und die Grenadinen|Venezuela|Britische Jungferninseln|Amerikanische Jungferninseln|Vietnam|Vanuatu|Wallis und Futuna|Samoa|Jemen|Mayotte|Südafrika|Sambia|Simbabwe");

#[rustfmt::skip]
static DE_NAMES_LANGUAGES: LanguageNames = Names::new("Afar|Abchasisch|Avestisch|Afrikaans|Akan|Amharisch|Aragonesisch|Arabisch|Assamesisch|Awarisch|Aymara|Aserbaidschanisch|Baschkirisch|Belarussisch|Bulgarisch|Bhodschpuri|Bislama|Bambara|Bengalisch|Tibetisch|Bretonisch|Bosnisch|Katalanisch|Tschetschenisch|Chamorro|Korsisch|Cree|Tschechisch|Kirchenslawisch|Tschuwaschisch|Walisisch|Dänisch|\
    Deutsch|Dhivehi|Dzongkha|Ewe|Griechisch|Englisch|Esperanto|Spanisch|Estnisch|Baskisch|Persisch|Ful|Finnisch|Fidschi|Färöisch|Französisch|Westfriesisch|Irisch|Gälisch (Schottland)|Galicisch|Guaraní|Gujarati|Manx|Haussa|Hebräisch|Hindi|Hiri-Motu|Kroatisch|Haiti-Kreolisch|Ungarisch|Armenisch|Herero|Interlingua|Indonesisch|Interlingue|Igbo|\
    Yi|Inupiak|Indonesisch|Ido|Isländisch|Italienisch|Inuktitut|Hebräisch|Japanisch|Jiddisch|Javanisch|Javanisch|Georgisch|Kongolesisch|Kikuyu|Kwanyama|Kasachisch|Grönländisch|Khmer|Kannada|Koreanisch|Kanuri|Kaschmiri|Kurdisch|Komi|Kornisch|Kirgisisch|Latein|Luxemburgisch|Ganda|Limburgisch|Lingala|Laotisch|Litauisch|Luba-Katanga|Lettisch|\
    Malagasy|Marschallesisch|Māori|Mazedonisch|Malayalam|Mongolisch|Rumänisch|Marathi|Malaiisch|Maltesisch|Birmanisch|Nauruisch|Norwegisch (Bokmål)|Nord-Ndebele|Nepalesisch|Ndonga|Niederländisch|Norwegisch (Nynorsk)|Norwegisch|Süd-Ndebele|Navajo|Nyanja|Okzitanisch|Ojibwa|Oromo|Oriya|Ossetisch|Punjabi|Pali|Polnisch|Paschtu|Portugiesisch|\
    Quechua|Rätoromanisch|Rundi|Rumänisch|Russisch|Kinyarwanda|Sanskrit|Sardisch|Sindhi|Nordsamisch|Sango|Serbisch (Lateinisch)|Singhalesisch|Slowakisch|Slowenisch|Samoanisch|Shona|Somali|Albanisch|Serbisch|Swazi|Süd-Sotho|Sundanesisch|Schwedisch|Suaheli|Tamil|Telugu|Tadschikisch|Thailändisch|Tigrinya|Turkmenisch|Filipino|Tswana|Tongaisch|\
    Türkisch|Tsonga|Tatarisch|Akan|Tahitisch|Uigurisch|Ukrainisch|Urdu|Usbekisch|Venda|Vietnamesisch|Volapük|Wallonisch|Wolof|Xhosa|Jiddisch|Yoruba|Zhuang|Chinesisch|Zulu");

#[rustfmt::skip]
static DE_NAMES_CURRENCIES: CurrencyNames = Names::new("VAE-Dirham|Afghanischer Afghani|Albanischer Lek|Armenischer Dram|Niederländische-Antillen-Gulden|Angolanischer Kwanza|Argentinischer Peso|Australischer Dollar|Aruba-Florin|Aserbaidschan-Manat|Konvertible Mark Bosnien und Herzegowina|Barbados-Dollar|Bangladesch-Taka|Bulgarischer Lew|Bahrain-Dinar|Burundi-Franc|Bermuda-Dollar|Brunei-Dollar|\
    Bolivianischer Boliviano|Brasilianischer Real|Bahamas-Dollar|Bhutan-Ngultrum|Botswanischer Pula|Weißrussischer Rubel|Belize-Dollar|Kanadischer Dollar|Kongo-Franc|Schweizer Franken|Chilenischer Peso|Renminbi Yuan|Kolumbianischer Peso|Costa-Rica-Colón|Kubanischer Peso (konvertibel)|Kubanischer Peso|Cabo-Verde-Escudo|Tschechische Krone|\
    Dschibuti-Franc|Dänische Krone|Dominikanischer Peso|Algerischer Dinar|Ägyptisches Pfund|Eritreischer Nakfa|Äthiopischer Birr|Euro|Fidschi-Dollar|Falkland-Pfund|Britisches Pfund|Georgischer Lari|Ghanaischer Cedi|Gibraltar-Pfund|Gambia-Dalasi|Guinea-Franc|Guatemaltekischer Quetzal|Guyana-Dollar|Hongkong-Dollar|Honduras-Lempira|\
    Kroatischer Kuna|Haitianische Gourde|Ungarischer Forint|Indonesische Rupiah|Israelischer Neuer Schekel|Indische Rupie|Irakischer Dinar|Iranischer Rial|Isländische Krone|Jamaika-Dollar|Jordanischer Dinar|Japanischer Yen|Kenia-Schilling|Kirgisischer Som|Kambodschanischer Riel|Komoren-Franc|Nordkoreanischer Won|Südkoreanischer Won|\
    Kuwait-Dinar|Kaiman-Dollar|Kasachischer Tenge|Laotischer Kip|Libanesisches Pfund|Sri-Lanka-Rupie|Liberianischer Dollar|Loti|Libyscher Dinar|Marokkanischer Dirham|Moldau-Leu|Madagaskar-Ariary|Mazedonischer Denar|Myanmarischer Kyat|Mongolischer Tögrög|Macao-Pataca|Mauretanischer Ouguiya|Mauritius-Rupie|Malediven-Rufiyaa|Malawi-Kwacha|\
    Mexikanischer Peso|Malaysischer Ringgit|Mosambikanischer Metical|Namibia-Dollar|Nigerianischer Naira|Nicaragua-Córdoba|Norwegische Krone|Nepalesische Rupie|Neuseeland-Dollar|Omanischer Rial|Panamaischer Balboa|Peruanischer Sol|Papua-neuguineischer Kina|Philippinischer Peso|Pakistanische Rupie|Polnischer Złoty|Paraguayischer Guaraní|\
    Katar-Riyal|Rumänischer Leu|Serbischer Dinar|Russischer Rubel|Ruanda-Franc|Saudi-Rial|Salomonen-Dollar|Seychellen-Rupie|Sudanesisches Pfund|Schwedische Krone|Singapur-Dollar|St.-Helena-Pfund|Sierra-leonischer Leone|Sierra-leonischer Leone (1964–2022)|Somalia-Schilling|Suriname-Dollar|Südsudanesisches Pfund|São-toméischer Dobra|\
    El Salvador Colon|Syrisches Pfund|Swasiländischer Lilangeni|Thailändischer Baht|Tadschikistan-Somoni|Turkmenistan-Manat|Tunesischer Dinar|Tongaischer Paʻanga|Türkische Lira|Trinidad-und-Tobago-Dollar|Neuer Taiwan-Dollar|Tansania-Schilling|Ukrainische Hrywnja|Uganda-Schilling|US-Dollar|Uruguayischer Peso|Usbekistan-Sum|\
    Venezolanischer Bolívar|Vietnamesischer Dong|Vanuatu-Vatu|Samoanischer Tala|CFA-Franc (BEAC)|Ostkaribischer Dollar|Karibischer Gulden|Sonderziehungsrechte|CFA-Franc (BCEAO)|CFP-Franc|SUCRE|Jemen-Rial|Südafrikanischer Rand|Kwacha|Simbabwe-Gold|Simbabwe-Dollar (2009)");

#[rustfmt::skip]
static DE_NAMES_LANGUAGE_DIALECTS: LocaleNames = Names::new("Bulgarisch (Bulgarien)|Katalanisch (Spanien)|Tschechisch (Tschechien)|Dänisch (Dänemark)|Österreichisches Deutsch|Schweizer Hochdeutsch|Deutsch (Deutschland)|Griechisch (Griechenland)|Englisch (Vereinigtes Königreich)|Englisch (Vereinigte Staaten)|Spanisch (Spanien)|Spanisch (Mexiko)|Spanisch (Vereinigte Staaten)|Estnisch (Estland)|\
    Finnisch (Finnland)|Französisch (Belgien)|Französisch (Kanada)|Französisch (Schweiz)|Französisch (Frankreich)|Irisch (Irland)|Kroatisch (Kroatien)|Ungarisch (Ungarn)|Isländisch (Island)|Italienisch (Schweiz)|Italienisch (Italien)|Japanisch (Japan)|Litauisch (Litauen)|Lettisch (Lettland)|Maltesisch (Malta)|Norwegisch (Bokmål) (Norwegen)|\
    Flämisch|Niederländisch (Niederlande)|Polnisch (Polen)|Portugiesisch (Brasilien)|Portugiesisch (Portugal)|Rumänisch (Rumänien)|Russisch (Russland)|Slowakisch (Slowakei)|Slowenisch (Slowenien)|Serbisch (Kyrillisch, Serbien)|Serbisch (Lateinisch)|Schwedisch (Schweden)|Türkisch (Türkei)|Ukrainisch (Ukraine)|\
    Chinesisch (Sonderverwaltungsregion Hongkong)|Chinesisch (vereinfacht)|Chinesisch (Vereinfacht, China)|Chinesisch (traditionell)|Chinesisch (Traditionell, Sonderverwaltungsregion Hongkong)|Chinesisch (Traditionell, Sonderverwaltungsregion Macau)|Chinesisch (Traditionell, Taiwan)|Chinesisch (Sonderverwaltungsregion Macau)|\
    Chinesisch (Taiwan)");

#[rustfmt::skip]
static DE_NAMES_ZONES: ZoneNames = Names::new("Mittlere Greenwich-Zeit|Mittlere Greenwich-Zeit|Ostafrikanische Zeit|Mitteleuropäische Normalzeit|Ostafrikanische Zeit|Mittlere Greenwich-Zeit|Westafrikanische Zeit|Mittlere Greenwich-Zeit|Mittlere Greenwich-Zeit|Zentralafrikanische Zeit|Westafrikanische Zeit|Zentralafrikanische Zeit|Osteuropäische Zeit|Marokko (Ortszeit)|\
    Mitteleuropäische Zeit|Mittlere Greenwich-Zeit|Mittlere Greenwich-Zeit|Ostafrikanische Zeit|Ostafrikanische Zeit|Westafrikanische Zeit|Westsahara (Ortszeit)|Mittlere Greenwich-Zeit|Zentralafrikanische Zeit|Zentralafrikanische Zeit|Südafrikanische Zeit|Zentralafrikanische Zeit|Ostafrikanische Zeit|Zentralafrikanische Zeit|\
    Zentralafrikanische Zeit|Westafrikanische Zeit|Westafrikanische Zeit|Westafrikanische Zeit|Mittlere Greenwich-Zeit|Westafrikanische Zeit|Zentralafrikanische Zeit|Zentralafrikanische Zeit|Westafrikanische Zeit|Zentralafrikanische Zeit|Südafrikanische Zeit|Südafrikanische Zeit|Ostafrikanische Zeit|Mittlere Greenwich-Zeit|\
    Ostafrikanische Zeit|Westafrikanische Zeit|Westafrikanische Zeit|Mittlere Greenwich-Zeit|Mittlere Greenwich-Zeit|Westafrikanische Zeit|Mittlere Greenwich-Zeit|Osteuropäische Normalzeit|Mitteleuropäische Normalzeit|Zentralafrikanische Zeit|Hawaii-Aleuten-Zeit|Alaska-Zeit|Atlantik-Normalzeit|Atlantik-Normalzeit|Brasília-Normalzeit|\
    Argentinische Normalzeit|Argentinische Normalzeit|Argentinische Normalzeit|Argentinische Normalzeit|Argentinische Normalzeit|Argentinische Normalzeit|Argentinische Normalzeit|Atlantik-Normalzeit|Paraguayische Zeit|Brasília-Normalzeit|Nordamerikanische Zentral-Normalzeit|Atlantik-Normalzeit|Brasília-Normalzeit|\
    Nordamerikanische Zentral-Normalzeit|Atlantik-Normalzeit|Amazonas-Normalzeit|Kolumbianische Normalzeit|Rocky-Mountains-Zeit|Argentinische Normalzeit|Rocky-Mountains-Zeit|Amazonas-Normalzeit|Nordamerikanische Ostküsten-Normalzeit|Venezuela-Zeit|Argentinische Normalzeit|Französisch-Guayana-Zeit|Nordamerikanische Ostküsten-Normalzeit|\
    Nordamerikanische Zentralzeit|Nordamerikanische Zentral-Normalzeit|Rocky-Mountains-Zeit|Nordamerikanische Ostküsten-Normalzeit|Argentinische Normalzeit|Nordamerikanische Zentral-Normalzeit|Chilenische Zeit|Rocky-Mountains-Normalzeit|Amazonas-Normalzeit|Atlantik-Normalzeit|Mittlere Greenwich-Zeit|Yukon-Zeit|Rocky-Mountains-Normalzeit|\
    Rocky-Mountains-Zeit|Nordamerikanische Ostküstenzeit|Atlantik-Normalzeit|Rocky-Mountains-Zeit|Acre-Normalzeit|Nordamerikanische Zentral-Normalzeit|Rocky-Mountains-Normalzeit|Brasília-Normalzeit|Atlantik-Zeit|Westgrönland-Zeit|Atlantik-Zeit|Nordamerikanische Ostküstenzeit|Atlantik-Normalzeit|Atlantik-Normalzeit|\
    Nordamerikanische Zentral-Normalzeit|Ecuadorianische Zeit|Guyana-Zeit|Atlantik-Zeit|Kubanische Zeit|Mexikanische Pazifik-Normalzeit|Nordamerikanische Zentralzeit|Nordamerikanische Ostküstenzeit|Nordamerikanische Ostküstenzeit|Nordamerikanische Zentralzeit|Nordamerikanische Ostküstenzeit|Nordamerikanische Ostküstenzeit|\
    Nordamerikanische Ostküstenzeit|Nordamerikanische Ostküstenzeit|Rocky-Mountains-Zeit|Nordamerikanische Ostküstenzeit|Nordamerikanische Ostküsten-Normalzeit|Argentinische Normalzeit|Alaska-Zeit|Nordamerikanische Ostküstenzeit|Atlantik-Normalzeit|Bolivianische Zeit|Peruanische Normalzeit|Nordamerikanische Westküstenzeit|\
    Nordamerikanische Ostküstenzeit|Atlantik-Normalzeit|Brasília-Normalzeit|Nordamerikanische Zentral-Normalzeit|Amazonas-Normalzeit|Atlantik-Normalzeit|Atlantik-Normalzeit|Nordamerikanische Zentralzeit|Mexikanische Pazifik-Normalzeit|Argentinische Normalzeit|Nordamerikanische Zentralzeit|Nordamerikanische Zentral-Normalzeit|Alaska-Zeit|\
    Nordamerikanische Zentral-Normalzeit|St.-Pierre-und-Miquelon-Zeit|Atlantik-Zeit|Nordamerikanische Zentral-Normalzeit|Uruguayische Normalzeit|Atlantik-Normalzeit|Nordamerikanische Ostküstenzeit|Nordamerikanische Ostküstenzeit|Alaska-Zeit|Fernando-de-Noronha-Normalzeit|Nordamerikanische Zentralzeit|Nordamerikanische Zentralzeit|\
    Nordamerikanische Zentralzeit|Nordamerikanische Zentralzeit|Nordamerikanische Ostküsten-Normalzeit|Suriname-Zeit|Rocky-Mountains-Normalzeit|Nordamerikanische Ostküstenzeit|Atlantik-Normalzeit|Amazonas-Normalzeit|Atlantik-Normalzeit|Punta Arenas (Ortszeit)|Nordamerikanische Zentralzeit|Brasília-Normalzeit|\
    Nordamerikanische Zentral-Normalzeit|Nordamerikanische Zentralzeit|Acre-Normalzeit|Brasília-Normalzeit|Chilenische Zeit|Atlantik-Normalzeit|Brasília-Normalzeit|Ostgrönland-Zeit|Alaska-Zeit|Atlantik-Normalzeit|Neufundland-Zeit|Atlantik-Normalzeit|Atlantik-Normalzeit|Atlantik-Normalzeit|Atlantik-Normalzeit|\
    Nordamerikanische Zentral-Normalzeit|Nordamerikanische Zentral-Normalzeit|Atlantik-Zeit|Nordamerikanische Westküstenzeit|Nordamerikanische Ostküstenzeit|Atlantik-Normalzeit|Nordamerikanische Westküstenzeit|Yukon-Zeit|Nordamerikanische Zentralzeit|Alaska-Zeit|Westaustralische Normalzeit|Davis-Zeit|Dumont-d’Urville-Zeit|\
    Ostaustralische Zeit|Mawson-Zeit|Neuseeland-Zeit|Palmer (Ortszeit)|Rothera-Zeit|Syowa-Zeit|Troll (Ortszeit)|Wostok-Zeit|Mitteleuropäische Zeit|Arabische Normalzeit|Ostkasachische Zeit|Jordanien (Ortszeit)|Kamtschatka-Normalzeit|Westkasachische Zeit|Westkasachische Zeit|Turkmenische Normalzeit|Westkasachische Zeit|Arabische Normalzeit|\
    Arabische Normalzeit|Aserbeidschanische Normalzeit|Indochina-Zeit|Krasnojarsker Normalzeit|Osteuropäische Zeit|Kirgisische Zeit|Brunei-Darussalam-Zeit|Indische Normalzeit|Jakutsker Normalzeit|Indische Normalzeit|Syrien (Ortszeit)|Bangladesch-Normalzeit|Osttimor-Zeit|Golf-Zeit|Tadschikische Zeit|Osteuropäische Zeit|Osteuropäische Zeit|\
    Osteuropäische Zeit|Hongkong-Normalzeit|Chowd-Normalzeit|Irkutsker Normalzeit|Westindonesische Zeit|Ostindonesische Zeit|Israelische Zeit|Afghanistan-Zeit|Kamtschatka-Normalzeit|Pakistanische Normalzeit|Nepalesische Zeit|Jakutsker Normalzeit|Krasnojarsker Normalzeit|Malaysische Zeit|Malaysische Zeit|Arabische Normalzeit|\
    Chinesische Normalzeit|Magadan-Normalzeit|Zentralindonesische Zeit|Philippinische Normalzeit|Golf-Zeit|Osteuropäische Zeit|Krasnojarsker Normalzeit|Krasnojarsker Normalzeit|Omsker Normalzeit|Westkasachische Zeit|Indochina-Zeit|Westindonesische Zeit|Koreanische Normalzeit|Arabische Normalzeit|Ostkasachische Zeit|Westkasachische Zeit|\
    Myanmar-Zeit|Arabische Normalzeit|Indochina-Zeit|Magadan-Normalzeit|Usbekische Normalzeit|Koreanische Normalzeit|Chinesische Normalzeit|Singapurische Normalzeit|Magadan-Normalzeit|Taipeh-Normalzeit|Usbekische Normalzeit|Georgische Normalzeit|Iranische Normalzeit|Bhutan-Zeit|Japanische Normalzeit|Krasnojarsker Normalzeit|\
    Ulaanbaatar-Normalzeit|Ürümqi (Ortszeit)|Wladiwostoker Normalzeit|Indochina-Zeit|Wladiwostoker Normalzeit|Jakutsker Normalzeit|Jekaterinburger Normalzeit|Armenische Normalzeit|Azoren-Zeit|Atlantik-Zeit|Westeuropäische Zeit|Cabo-Verde-Normalzeit|Westeuropäische Zeit|Westeuropäische Zeit|Mittlere Greenwich-Zeit|Südgeorgische Zeit|\
    Mittlere Greenwich-Zeit|Falklandinseln-Normalzeit|Zentralaustralische Zeit|Ostaustralische Normalzeit|Zentralaustralische Zeit|Zentralaustralische Normalzeit|Zentral-/Westaustralische Normalzeit|Ostaustralische Zeit|Ostaustralische Normalzeit|Lord-Howe-Zeit|Ostaustralische Zeit|Westaustralische Normalzeit|Ostaustralische Zeit|\
    Mitteleuropäische Zeit|Mitteleuropäische Zeit|Samara-Normalzeit|Osteuropäische Zeit|Mitteleuropäische Zeit|Mitteleuropäische Zeit|Mitteleuropäische Zeit|Mitteleuropäische Zeit|Osteuropäische Zeit|Mitteleuropäische Zeit|Mitteleuropäische Zeit|Osteuropäische Zeit|Mitteleuropäische Zeit|Irland (Ortszeit)|Mitteleuropäische Zeit|\
    Guernsey (Ortszeit)|Osteuropäische Zeit|Isle of Man (Ortszeit)|Türkische Normalzeit|Jersey (Ortszeit)|Osteuropäische Normalzeit|Osteuropäische Zeit|Moskauer Normalzeit|Westeuropäische Zeit|Mitteleuropäische Zeit|Vereinigtes Königreich (Ortszeit)|Mitteleuropäische Zeit|Mitteleuropäische Zeit|Mitteleuropäische Zeit|Osteuropäische Zeit|\
    Moskauer Normalzeit|Mitteleuropäische Zeit|Moskauer Normalzeit|Mitteleuropäische Zeit|Mitteleuropäische Zeit|Mitteleuropäische Zeit|Mitteleuropäische Zeit|Osteuropäische Zeit|Mitteleuropäische Zeit|Samara-Normalzeit|Mitteleuropäische Zeit|Mitteleuropäische Zeit|Samara-Normalzeit|Moskauer Normalzeit|Mitteleuropäische Zeit|\
    Osteuropäische Zeit|Mitteleuropäische Zeit|Osteuropäische Zeit|Mitteleuropäische Zeit|Samara-Normalzeit|Mitteleuropäische Zeit|Mitteleuropäische Zeit|Mitteleuropäische Zeit|Osteuropäische Zeit|Moskauer Normalzeit|Mitteleuropäische Zeit|Mitteleuropäische Zeit|Mitteleuropäische Zeit|Ostafrikanische Zeit|Indischer-Ozean-Zeit|\
    Weihnachtsinsel-Zeit|Kokosinseln-Zeit|Ostafrikanische Zeit|Französische-Süd-und-Antarktisgebiete-Zeit|Seychellen-Zeit|Malediven-Zeit|Mauritius-Normalzeit|Ostafrikanische Zeit|Réunion-Zeit|Apia-Normalzeit|Neuseeland-Zeit|Bougainville (Ortszeit)|Chatham-Zeit|Osterinsel-Zeit|Vanuatu-Normalzeit|Phoenixinseln-Zeit|Tokelau-Zeit|\
    Fidschi-Normalzeit|Tuvalu-Zeit|Galapagos-Zeit|Gambier-Zeit|Salomonen-Zeit|Chamorro-Zeit|Hawaii-Aleuten-Normalzeit|Linieninseln-Zeit|Kosrae-Zeit|Marshallinseln-Zeit|Marshallinseln-Zeit|Marquesas-Zeit|Samoa-Normalzeit|Nauru-Zeit|Niue-Zeit|Norfolkinsel-Zeit|Neukaledonische Normalzeit|Samoa-Normalzeit|Palau-Zeit|Pitcairninseln-Zeit|\
    Pohnpei-Zeit|Papua-Neuguinea-Zeit|Cookinseln-Normalzeit|Chamorro-Zeit|Tahiti-Zeit|Gilbert-Inseln-Zeit|Tongaische Normalzeit|Chuuk-Zeit|Wake-Insel-Zeit|Wallis-und-Futuna-Zeit");

#[rustfmt::skip]
const DE_NAMES: NamesData = NamesData {
    regions: &DE_NAMES_REGIONS,
    languages: &DE_NAMES_LANGUAGES,
    currencies: &DE_NAMES_CURRENCIES,
    language_dialects: &DE_NAMES_LANGUAGE_DIALECTS,
    locale_pattern: "{0} ({1})",
    utc_name: "Koordinierte Weltzeit",
    gmt_positive: "GMT+{hour}:{minute}",
    gmt_negative: "GMT-{hour}:{minute}",
    zones: &DE_NAMES_ZONES,
    gmt_zero: "GMT+00:00",
};

#[rustfmt::skip]
const DE_BASE: LocaleData = LocaleData { number: DE_NUMBER, date: DE_DATE, names: DE_NAMES };

#[rustfmt::skip]
pub(super) static DE: LocaleData = DE_BASE;

#[rustfmt::skip]
const DE_DE_AT_NUMBER: NumberData = NumberData {
    grouping: ' ',
    currency_positive: "{currency} {number}",
    currency_negative: "{minus}{currency} {number}",
    ..DE_NUMBER
};

#[rustfmt::skip]
const DE_DATE_MONTHS_FORMAT_WIDE_1: MonthNames = MonthNames::new([
    "Jänner", "Februar", "März", "April",
    "Mai", "Juni", "Juli", "August",
    "September", "Oktober", "November", "Dezember",
]);

#[rustfmt::skip]
const DE_DATE_MONTHS_FORMAT_ABBREVIATED_1: MonthNames = MonthNames::new([
    "Jän.", "Feb.", "März", "Apr.",
    "Mai", "Juni", "Juli", "Aug.",
    "Sep.", "Okt.", "Nov.", "Dez.",
]);

#[rustfmt::skip]
const DE_DATE_MONTHS_STANDALONE_ABBREVIATED_1: MonthNames = MonthNames::new([
    "Jän", "Feb", "Mär", "Apr",
    "Mai", "Jun", "Jul", "Aug",
    "Sep", "Okt", "Nov", "Dez",
]);

#[rustfmt::skip]
const DE_DE_AT_DATE: DateData = DateData {
    months_format_wide: DE_DATE_MONTHS_FORMAT_WIDE_1,
    months_format_abbreviated: DE_DATE_MONTHS_FORMAT_ABBREVIATED_1,
    months_standalone_wide: DE_DATE_MONTHS_FORMAT_WIDE_1,
    months_standalone_abbreviated: DE_DATE_MONTHS_STANDALONE_ABBREVIATED_1,
    ..DE_DATE
};

#[rustfmt::skip]
static DE_NAMES_REGIONS_1: RegionNames = Names::new("Andorra|Vereinigte Arabische Emirate|Afghanistan|Antigua und Barbuda|Anguilla|Albanien|Armenien|Angola|Antarktis|Argentinien|Amerikanisch-Samoa|Österreich|Australien|Aruba|Ålandinseln|Aserbaidschan|Bosnien und Herzegowina|Barbados|Bangladesch|Belgien|Burkina Faso|Bulgarien|Bahrain|Burundi|Benin|St. Barthélemy|Bermuda|Brunei Darussalam|\
    Bolivien|Karibische Niederlande|Brasilien|Bahamas|Bhutan|Bouvetinsel|Botsuana|Belarus|Belize|Kanada|Kokosinseln|Kongo-Kinshasa|Zentralafrikanische Republik|Kongo-Brazzaville|Schweiz|Côte d’Ivoire|Cookinseln|Chile|Kamerun|China|Kolumbien|Costa Rica|Kuba|Cabo Verde|Curaçao|Weihnachtsinsel|Zypern|Tschechien|Deutschland|Dschibuti|Dänemark|\
    Dominica|Dominikanische Republik|Algerien|Ecuador|Estland|Ägypten|Westsahara|Eritrea|Spanien|Äthiopien|Finnland|Fidschi|Falklandinseln|Mikronesien|Färöer|Frankreich|Gabun|Vereinigtes Königreich|Grenada|Georgien|Französisch-Guayana|Guernsey|Ghana|Gibraltar|Grönland|Gambia|Guinea|Guadeloupe|Äquatorialguinea|Griechenland|\
    Südgeorgien und die Südlichen Sandwichinseln|Guatemala|Guam|Guinea-Bissau|Guyana|Sonderverwaltungsregion Hongkong|Heard und McDonaldinseln|Honduras|Kroatien|Haiti|Ungarn|Indonesien|Irland|Israel|Isle of Man|Indien|Britisches Territorium im Indischen Ozean|Irak|Iran|Island|Italien|Jersey|Jamaika|Jordanien|Japan|Kenia|Kirgisistan|\
    Kambodscha|Kiribati|Komoren|St. Kitts und Nevis|Nordkorea|Südkorea|Kuwait|Kaimaninseln|Kasachstan|Laos|Libanon|St. Lucia|Liechtenstein|Sri Lanka|Liberia|Lesotho|Litauen|Luxemburg|Lettland|Libyen|Marokko|Monaco|Republik Moldau|Montenegro|St. Martin|Madagaskar|Marshallinseln|Nordmazedonien|Mali|Myanmar|Mongolei|\
    Sonderverwaltungsregion Macau|Nördliche Marianen|Martinique|Mauretanien|Montserrat|Malta|Mauritius|Malediven|Malawi|Mexiko|Malaysia|Mosambik|Namibia|Neukaledonien|Niger|Norfolkinsel|Nigeria|Nicaragua|Niederlande|Norwegen|Nepal|Nauru|Niue|Neuseeland|Oman|Panama|Peru|Französisch-Polynesien|Papua-Neuguinea|Philippinen|Pakistan|Polen|\
    St. Pierre und Miquelon|Pitcairninseln|Puerto Rico|Palästinensische Autonomiegebiete|Portugal|Palau|Paraguay|Katar|Réunion|Rumänien|Serbien|Russland|Ruanda|Saudi-Arabien|Salomonen|Seychellen|Sudan|Schweden|Singapur|St. Helena|Slowenien|Svalbard und Jan Mayen|Slowakei|Sierra Leone|San Marino|Senegal|Somalia|Suriname|Südsudan|\
    São Tomé und Príncipe|El Salvador|Sint Maarten|Syrien|Eswatini|Turks- und Caicosinseln|Tschad|Französische Süd- und Antarktisgebiete|Togo|Thailand|Tadschikistan|Tokelau|Timor-Leste|Turkmenistan|Tunesien|Tonga|Türkei|Trinidad und Tobago|Tuvalu|Taiwan|Tansania|Ukraine|Uganda|Amerikanische Überseeinseln|Vereinigte Staaten|Uruguay|Usbekistan|\
    Vatikanstadt|St. Vincent und die Grenadinen|Venezuela|Britische Jungferninseln|Amerikanische Jungferninseln|Vietnam|Vanuatu|Wallis und Futuna|Samoa|Jemen|Mayotte|Südafrika|Sambia|Simbabwe");

#[rustfmt::skip]
static DE_NAMES_LANGUAGES_1: LanguageNames = Names::new("Afar|Abchasisch|Avestisch|Afrikaans|Akan|Amharisch|Aragonesisch|Arabisch|Assamesisch|Awarisch|Aymara|Aserbaidschanisch|Baschkirisch|Belarussisch|Bulgarisch|Bhodschpuri|Bislama|Bambara|Bengalisch|Tibetisch|Bretonisch|Bosnisch|Katalanisch|Tschetschenisch|Chamorro|Korsisch|Cree|Tschechisch|Kirchenslawisch|Tschuwaschisch|Walisisch|Dänisch|\
    Deutsch|Dhivehi|Dzongkha|Ewe|Griechisch|Englisch|Esperanto|Spanisch|Estnisch|Baskisch|Persisch|Ful|Finnisch|Fidschi|Färöisch|Französisch|Westfriesisch|Irisch|Gälisch (Schottland)|Galicisch|Guaraní|Gujarati|Manx|Hausa|Hebräisch|Hindi|Hiri-Motu|Kroatisch|Haiti-Kreolisch|Ungarisch|Armenisch|Herero|Interlingua|Indonesisch|Interlingue|Igbo|Yi|\
    Inupiak|Indonesisch|Ido|Isländisch|Italienisch|Inuktitut|Hebräisch|Japanisch|Jiddisch|Javanisch|Javanisch|Georgisch|Kongolesisch|Kikuyu|Kwanyama|Kasachisch|Grönländisch|Khmer|Kannada|Koreanisch|Kanuri|Kaschmiri|Kurdisch|Komi|Kornisch|Kirgisisch|Latein|Luxemburgisch|Ganda|Limburgisch|Lingala|Laotisch|Litauisch|Luba-Katanga|Lettisch|\
    Malagasy|Marschallesisch|Māori|Mazedonisch|Malayalam|Mongolisch|Rumänisch|Marathi|Malaiisch|Maltesisch|Birmanisch|Nauruisch|Norwegisch (Bokmål)|Nord-Ndebele|Nepalesisch|Ndonga|Niederländisch|Norwegisch (Nynorsk)|Norwegisch|Süd-Ndebele|Navajo|Nyanja|Okzitanisch|Ojibwa|Oromo|Oriya|Ossetisch|Punjabi|Pali|Polnisch|Paschtu|Portugiesisch|\
    Quechua|Rätoromanisch|Rundi|Rumänisch|Russisch|Kinyarwanda|Sanskrit|Sardisch|Sindhi|Nordsamisch|Sango|Serbisch (Lateinisch)|Singhalesisch|Slowakisch|Slowenisch|Samoanisch|Shona|Somali|Albanisch|Serbisch|Swazi|Süd-Sotho|Sundanesisch|Schwedisch|Suaheli|Tamil|Telugu|Tadschikisch|Thailändisch|Tigrinya|Turkmenisch|Filipino|Tswana|Tongaisch|\
    Türkisch|Tsonga|Tatarisch|Akan|Tahitisch|Uigurisch|Ukrainisch|Urdu|Usbekisch|Venda|Vietnamesisch|Volapük|Wallonisch|Wolof|Xhosa|Jiddisch|Yoruba|Zhuang|Chinesisch|Zulu");

#[rustfmt::skip]
const DE_DE_AT_NAMES: NamesData = NamesData {
    regions: &DE_NAMES_REGIONS_1,
    languages: &DE_NAMES_LANGUAGES_1,
    ..DE_NAMES
};

#[rustfmt::skip]
pub(super) static DE_AT: LocaleData = LocaleData { number: DE_DE_AT_NUMBER, date: DE_DE_AT_DATE, names: DE_DE_AT_NAMES };

#[rustfmt::skip]
static DE_NUMBER_CURRENCY_SYMBOLS_1: CurrencySymbols = CurrencySymbols::new(&[
    (7u16, "AU$"), (19u16, "R$"), (25u16, "CA$"), (29u16, "CN¥"),
    (46u16, "£"), (54u16, "HK$"), (60u16, "₪"), (61u16, "₹"),
    (67u16, "¥"), (73u16, "₩"), (94u16, "MX$"), (102u16, "NZ$"),
    (132u16, "฿"), (139u16, "NT$"), (143u16, "$"), (147u16, "₫"),
    (150u16, "FCFA"), (151u16, "EC$"), (152u16, "Cg."), (154u16, "F CFA"),
    (155u16, "CFPF"),
]);

#[rustfmt::skip]
const DE_DE_CH_NUMBER: NumberData = NumberData {
    decimal: '.',
    grouping: '\'',
    currency_decimal: '.',
    currency_grouping: '\'',
    percent_positive: "{number}{percent}",
    percent_negative: "{minus}{number}{percent}",
    currency_positive: "{currency} {number}",
    currency_negative: "{currency}{minus}{number}",
    currency_symbols: &DE_NUMBER_CURRENCY_SYMBOLS_1,
    ..DE_NUMBER
};

#[rustfmt::skip]
static DE_NAMES_REGIONS_2: RegionNames = Names::new("Andorra|Vereinigte Arabische Emirate|Afghanistan|Antigua und Barbuda|Anguilla|Albanien|Armenien|Angola|Antarktis|Argentinien|Amerikanisch-Samoa|Österreich|Australien|Aruba|Ålandinseln|Aserbaidschan|Bosnien und Herzegowina|Barbados|Bangladesch|Belgien|Burkina Faso|Bulgarien|Bahrain|Burundi|Benin|St. Barthélemy|Bermuda|Brunei|Bolivien|\
    Karibische Niederlande|Brasilien|Bahamas|Bhutan|Bouvetinsel|Botswana|Belarus|Belize|Kanada|Kokosinseln|Kongo-Kinshasa|Zentralafrikanische Republik|Kongo-Brazzaville|Schweiz|Côte d’Ivoire|Cookinseln|Chile|Kamerun|China|Kolumbien|Costa Rica|Kuba|Kapverden|Curaçao|Weihnachtsinsel|Zypern|Tschechien|Deutschland|Dschibuti|Dänemark|Dominica|\
    Dominikanische Republik|Algerien|Ecuador|Estland|Ägypten|Westsahara|Eritrea|Spanien|Äthiopien|Finnland|Fidschi|Falklandinseln|Mikronesien|Färöer|Frankreich|Gabun|Vereinigtes Königreich|Grenada|Georgien|Französisch-Guayana|Guernsey|Ghana|Gibraltar|Grönland|Gambia|Guinea|Guadeloupe|Äquatorialguinea|Griechenland|\
    Südgeorgien und die Südlichen Sandwichinseln|Guatemala|Guam|Guinea-Bissau|Guyana|Sonderverwaltungsregion Hongkong|Heard und McDonaldinseln|Honduras|Kroatien|Haiti|Ungarn|Indonesien|Irland|Israel|Isle of Man|Indien|Britisches Territorium im Indischen Ozean|Irak|Iran|Island|Italien|Jersey|Jamaika|Jordanien|Japan|Kenia|Kirgisistan|\
    Kambodscha|Kiribati|Komoren|St. Kitts und Nevis|Nordkorea|Südkorea|Kuwait|Kaimaninseln|Kasachstan|Laos|Libanon|St. Lucia|Liechtenstein|Sri Lanka|Liberia|Lesotho|Litauen|Luxemburg|Lettland|Libyen|Marokko|Monaco|Republik Moldau|Montenegro|St. Martin|Madagaskar|Marshallinseln|Nordmazedonien|Mali|Myanmar|Mongolei|\
    Sonderverwaltungsregion Macau|Nördliche Marianen|Martinique|Mauretanien|Montserrat|Malta|Mauritius|Malediven|Malawi|Mexiko|Malaysia|Mosambik|Namibia|Neukaledonien|Niger|Norfolkinsel|Nigeria|Nicaragua|Niederlande|Norwegen|Nepal|Nauru|Niue|Neuseeland|Oman|Panama|Peru|Französisch-Polynesien|Papua-Neuguinea|Philippinen|Pakistan|Polen|\
    St. Pierre und Miquelon|Pitcairninseln|Puerto Rico|Palästinensische Autonomiegebiete|Portugal|Palau|Paraguay|Katar|Réunion|Rumänien|Serbien|Russland|Ruanda|Saudi-Arabien|Salomon-Inseln|Seychellen|Sudan|Schweden|Singapur|St. Helena|Slowenien|Spitzbergen und Jan Mayen|Slowakei|Sierra Leone|San Marino|Senegal|Somalia|Suriname|Südsudan|\
    São Tomé und Príncipe|El Salvador|Sint Maarten|Syrien|Eswatini|Turks- und Caicosinseln|Tschad|Französische Süd- und Antarktisgebiete|Togo|Thailand|Tadschikistan|Tokelau|Osttimor|Turkmenistan|Tunesien|Tonga|Türkei|Trinidad und Tobago|Tuvalu|Taiwan|Tansania|Ukraine|Uganda|Amerikanische Überseeinseln|Vereinigte Staaten|Uruguay|Usbekistan|\
    Vatikanstadt|St. Vincent und die Grenadinen|Venezuela|Britische Jungferninseln|Amerikanische Jungferninseln|Vietnam|Vanuatu|Wallis und Futuna|Samoa|Jemen|Mayotte|Südafrika|Sambia|Zimbabwe");

#[rustfmt::skip]
static DE_NAMES_CURRENCIES_1: CurrencyNames = Names::new("VAE-Dirham|Afghanischer Afghani|Albanischer Lek|Armenischer Dram|Niederländische-Antillen-Gulden|Angolanischer Kwanza|Argentinischer Peso|Australischer Dollar|Aruba-Florin|Aserbaidschan-Manat|Konvertible Mark Bosnien und Herzegowina|Barbados-Dollar|Bangladesch-Taka|Bulgarischer Lew|Bahrain-Dinar|Burundi-Franc|Bermuda-Dollar|Brunei-Dollar|\
    Bolivianischer Boliviano|Brasilianischer Real|Bahamas-Dollar|Bhutan-Ngultrum|Botswanischer Pula|Weissrussischer Rubel|Belize-Dollar|Kanadischer Dollar|Kongo-Franc|Schweizer Franken|Chilenischer Peso|Renminbi Yuan|Kolumbianischer Peso|Costa-Rica-Colón|Kubanischer Peso (konvertibel)|Kubanischer Peso|Cabo-Verde-Escudo|Tschechische Krone|\
    Dschibuti-Franc|Dänische Krone|Dominikanischer Peso|Algerischer Dinar|Ägyptisches Pfund|Eritreischer Nakfa|Äthiopischer Birr|Euro|Fidschi-Dollar|Falkland-Pfund|Britisches Pfund|Georgischer Lari|Ghanaischer Cedi|Gibraltar-Pfund|Gambia-Dalasi|Guinea-Franc|Guatemaltekischer Quetzal|Guyana-Dollar|Hongkong-Dollar|Honduras-Lempira|\
    Kroatischer Kuna|Haitianische Gourde|Ungarischer Forint|Indonesische Rupiah|Israelischer Neuer Schekel|Indische Rupie|Irakischer Dinar|Iranischer Rial|Isländische Krone|Jamaika-Dollar|Jordanischer Dinar|Japanischer Yen|Kenia-Schilling|Kirgisischer Som|Kambodschanischer Riel|Komoren-Franc|Nordkoreanischer Won|Südkoreanischer Won|\
    Kuwait-Dinar|Kaiman-Dollar|Kasachischer Tenge|Laotischer Kip|Libanesisches Pfund|Sri-Lanka-Rupie|Liberianischer Dollar|Loti|Libyscher Dinar|Marokkanischer Dirham|Moldau-Leu|Madagaskar-Ariary|Mazedonischer Denar|Myanmarischer Kyat|Mongolischer Tögrög|Macao-Pataca|Mauretanischer Ouguiya|Mauritius-Rupie|Malediven-Rufiyaa|Malawi-Kwacha|\
    Mexikanischer Peso|Malaysischer Ringgit|Mosambikanischer Metical|Namibia-Dollar|Nigerianischer Naira|Nicaragua-Córdoba|Norwegische Krone|Nepalesische Rupie|Neuseeland-Dollar|Omanischer Rial|Panamaischer Balboa|Peruanischer Sol|Papua-neuguineischer Kina|Philippinischer Peso|Pakistanische Rupie|Polnischer Złoty|Paraguayischer Guaraní|\
    Katar-Riyal|Rumänischer Leu|Serbischer Dinar|Russischer Rubel|Ruanda-Franc|Saudi-Rial|Salomonen-Dollar|Seychellen-Rupie|Sudanesisches Pfund|Schwedische Krone|Singapur-Dollar|St.-Helena-Pfund|Sierra-leonischer Leone|Sierra-leonischer Leone (1964–2022)|Somalia-Schilling|Suriname-Dollar|Südsudanesisches Pfund|São-toméischer Dobra (2018)|\
    El Salvador Colon|Syrisches Pfund|Swasiländischer Lilangeni|Thailändischer Baht|Tadschikistan-Somoni|Turkmenistan-Manat|Tunesischer Dinar|Tongaischer Paʻanga|Türkische Lira|Trinidad-und-Tobago-Dollar|Neuer Taiwan-Dollar|Tansania-Schilling|Ukrainische Hrywnja|Uganda-Schilling|US-Dollar|Uruguayischer Peso|Usbekistan-Sum|\
    Venezolanischer Bolívar|Vietnamesischer Dong|Vanuatu-Vatu|Samoanischer Tala|CFA-Franc (BEAC)|Ostkaribischer Dollar|Karibischer Gulden|Sonderziehungsrechte|CFA-Franc (BCEAO)|CFP-Franc|SUCRE|Jemen-Rial|Südafrikanischer Rand|Kwacha|Simbabwe-Gold|Simbabwe-Dollar (2009)");

#[rustfmt::skip]
static DE_NAMES_ZONES_1: ZoneNames = Names::new("Mittlere Greenwich-Zeit|Mittlere Greenwich-Zeit|Ostafrikanische Zeit|Mitteleuropäische Normalzeit|Ostafrikanische Zeit|Mittlere Greenwich-Zeit|Westafrikanische Zeit|Mittlere Greenwich-Zeit|Mittlere Greenwich-Zeit|Zentralafrikanische Zeit|Westafrikanische Zeit|Zentralafrikanische Zeit|Osteuropäische Zeit|Marokko (Ortszeit)|\
    Mitteleuropäische Zeit|Mittlere Greenwich-Zeit|Mittlere Greenwich-Zeit|Ostafrikanische Zeit|Ostafrikanische Zeit|Westafrikanische Zeit|Westsahara (Ortszeit)|Mittlere Greenwich-Zeit|Zentralafrikanische Zeit|Zentralafrikanische Zeit|Südafrikanische Zeit|Zentralafrikanische Zeit|Ostafrikanische Zeit|Zentralafrikanische Zeit|\
    Zentralafrikanische Zeit|Westafrikanische Zeit|Westafrikanische Zeit|Westafrikanische Zeit|Mittlere Greenwich-Zeit|Westafrikanische Zeit|Zentralafrikanische Zeit|Zentralafrikanische Zeit|Westafrikanische Zeit|Zentralafrikanische Zeit|Südafrikanische Zeit|Südafrikanische Zeit|Ostafrikanische Zeit|Mittlere Greenwich-Zeit|\
    Ostafrikanische Zeit|Westafrikanische Zeit|Westafrikanische Zeit|Mittlere Greenwich-Zeit|Mittlere Greenwich-Zeit|Westafrikanische Zeit|Mittlere Greenwich-Zeit|Osteuropäische Normalzeit|Mitteleuropäische Normalzeit|Zentralafrikanische Zeit|Hawaii-Aleuten-Zeit|Alaska-Zeit|Atlantik-Normalzeit|Atlantik-Normalzeit|Brasília-Normalzeit|\
    Argentinische Normalzeit|Argentinische Normalzeit|Argentinische Normalzeit|Argentinische Normalzeit|Argentinische Normalzeit|Argentinische Normalzeit|Argentinische Normalzeit|Atlantik-Normalzeit|Paraguayische Zeit|Brasília-Normalzeit|Nordamerikanische Zentral-Normalzeit|Atlantik-Normalzeit|Brasília-Normalzeit|\
    Nordamerikanische Zentral-Normalzeit|Atlantik-Normalzeit|Amazonas-Normalzeit|Kolumbianische Normalzeit|Rocky-Mountains-Zeit|Argentinische Normalzeit|Rocky-Mountains-Zeit|Amazonas-Normalzeit|Nordamerikanische Ostküsten-Normalzeit|Venezuela-Zeit|Argentinische Normalzeit|Französisch-Guayana-Zeit|Nordamerikanische Ostküsten-Normalzeit|\
    Nordamerikanische Zentralzeit|Nordamerikanische Zentral-Normalzeit|Rocky-Mountains-Zeit|Nordamerikanische Ostküsten-Normalzeit|Argentinische Normalzeit|Nordamerikanische Zentral-Normalzeit|Chilenische Zeit|Rocky-Mountains-Normalzeit|Amazonas-Normalzeit|Atlantik-Normalzeit|Mittlere Greenwich-Zeit|Yukon-Zeit|Rocky-Mountains-Normalzeit|\
    Rocky-Mountains-Zeit|Nordamerikanische Ostküstenzeit|Atlantik-Normalzeit|Rocky-Mountains-Zeit|Acre-Normalzeit|Nordamerikanische Zentral-Normalzeit|Rocky-Mountains-Normalzeit|Brasília-Normalzeit|Atlantik-Zeit|Westgrönland-Zeit|Atlantik-Zeit|Nordamerikanische Ostküstenzeit|Atlantik-Normalzeit|Atlantik-Normalzeit|\
    Nordamerikanische Zentral-Normalzeit|Ecuadorianische Zeit|Guyana-Zeit|Atlantik-Zeit|Kubanische Zeit|Mexikanische Pazifik-Normalzeit|Nordamerikanische Zentralzeit|Nordamerikanische Ostküstenzeit|Nordamerikanische Ostküstenzeit|Nordamerikanische Zentralzeit|Nordamerikanische Ostküstenzeit|Nordamerikanische Ostküstenzeit|\
    Nordamerikanische Ostküstenzeit|Nordamerikanische Ostküstenzeit|Rocky-Mountains-Zeit|Nordamerikanische Ostküstenzeit|Nordamerikanische Ostküsten-Normalzeit|Argentinische Normalzeit|Alaska-Zeit|Nordamerikanische Ostküstenzeit|Atlantik-Normalzeit|Bolivianische Zeit|Peruanische Normalzeit|Nordamerikanische Westküstenzeit|\
    Nordamerikanische Ostküstenzeit|Atlantik-Normalzeit|Brasília-Normalzeit|Nordamerikanische Zentral-Normalzeit|Amazonas-Normalzeit|Atlantik-Normalzeit|Atlantik-Normalzeit|Nordamerikanische Zentralzeit|Mexikanische Pazifik-Normalzeit|Argentinische Normalzeit|Nordamerikanische Zentralzeit|Nordamerikanische Zentral-Normalzeit|Alaska-Zeit|\
    Nordamerikanische Zentral-Normalzeit|St.-Pierre-und-Miquelon-Zeit|Atlantik-Zeit|Nordamerikanische Zentral-Normalzeit|Uruguayische Normalzeit|Atlantik-Normalzeit|Nordamerikanische Ostküstenzeit|Nordamerikanische Ostküstenzeit|Alaska-Zeit|Fernando-de-Noronha-Normalzeit|Nordamerikanische Zentralzeit|Nordamerikanische Zentralzeit|\
    Nordamerikanische Zentralzeit|Nordamerikanische Zentralzeit|Nordamerikanische Ostküsten-Normalzeit|Suriname-Zeit|Rocky-Mountains-Normalzeit|Nordamerikanische Ostküstenzeit|Atlantik-Normalzeit|Amazonas-Normalzeit|Atlantik-Normalzeit|Punta Arenas (Ortszeit)|Nordamerikanische Zentralzeit|Brasília-Normalzeit|\
    Nordamerikanische Zentral-Normalzeit|Nordamerikanische Zentralzeit|Acre-Normalzeit|Brasília-Normalzeit|Chilenische Zeit|Atlantik-Normalzeit|Brasília-Normalzeit|Ostgrönland-Zeit|Alaska-Zeit|Atlantik-Normalzeit|Neufundland-Zeit|Atlantik-Normalzeit|Atlantik-Normalzeit|Atlantik-Normalzeit|Atlantik-Normalzeit|\
    Nordamerikanische Zentral-Normalzeit|Nordamerikanische Zentral-Normalzeit|Atlantik-Zeit|Nordamerikanische Westküstenzeit|Nordamerikanische Ostküstenzeit|Atlantik-Normalzeit|Nordamerikanische Westküstenzeit|Yukon-Zeit|Nordamerikanische Zentralzeit|Alaska-Zeit|Westaustralische Normalzeit|Davis-Zeit|Dumont-d’Urville-Zeit|\
    Ostaustralische Zeit|Mawson-Zeit|Neuseeland-Zeit|Palmer (Ortszeit)|Rothera-Zeit|Syowa-Zeit|Troll (Ortszeit)|Wostok-Zeit|Mitteleuropäische Zeit|Arabische Normalzeit|Ostkasachische Zeit|Jordanien (Ortszeit)|Kamtschatka-Normalzeit|Westkasachische Zeit|Westkasachische Zeit|Turkmenische Normalzeit|Westkasachische Zeit|Arabische Normalzeit|\
    Arabische Normalzeit|Aserbeidschanische Normalzeit|Indochina-Zeit|Krasnojarsker Normalzeit|Osteuropäische Zeit|Kirgisische Zeit|Brunei-Zeit|Indische Normalzeit|Jakutsker Normalzeit|Indische Normalzeit|Syrien (Ortszeit)|Bangladesch-Normalzeit|Osttimor-Zeit|Golf-Zeit|Tadschikische Zeit|Osteuropäische Zeit|Osteuropäische Zeit|\
    Osteuropäische Zeit|Hongkong-Normalzeit|Chowd-Normalzeit|Irkutsker Normalzeit|Westindonesische Zeit|Ostindonesische Zeit|Israelische Zeit|Afghanistan-Zeit|Kamtschatka-Normalzeit|Pakistanische Normalzeit|Nepalesische Zeit|Jakutsker Normalzeit|Krasnojarsker Normalzeit|Malaysische Zeit|Malaysische Zeit|Arabische Normalzeit|\
    Chinesische Normalzeit|Magadan-Normalzeit|Zentralindonesische Zeit|Philippinische Normalzeit|Golf-Zeit|Osteuropäische Zeit|Krasnojarsker Normalzeit|Krasnojarsker Normalzeit|Omsker Normalzeit|Westkasachische Zeit|Indochina-Zeit|Westindonesische Zeit|Koreanische Normalzeit|Arabische Normalzeit|Ostkasachische Zeit|Westkasachische Zeit|\
    Myanmar-Zeit|Arabische Normalzeit|Indochina-Zeit|Magadan-Normalzeit|Usbekische Normalzeit|Koreanische Normalzeit|Chinesische Normalzeit|Singapurische Normalzeit|Magadan-Normalzeit|Taipeh-Normalzeit|Usbekische Normalzeit|Georgische Normalzeit|Iranische Normalzeit|Bhutan-Zeit|Japanische Normalzeit|Krasnojarsker Normalzeit|\
    Ulaanbaatar-Normalzeit|Ürümqi (Ortszeit)|Wladiwostoker Normalzeit|Indochina-Zeit|Wladiwostoker Normalzeit|Jakutsker Normalzeit|Jekaterinburger Normalzeit|Armenische Normalzeit|Azoren-Zeit|Atlantik-Zeit|Westeuropäische Zeit|Cabo-Verde-Normalzeit|Westeuropäische Zeit|Westeuropäische Zeit|Mittlere Greenwich-Zeit|Südgeorgische Zeit|\
    Mittlere Greenwich-Zeit|Falklandinseln-Normalzeit|Zentralaustralische Zeit|Ostaustralische Normalzeit|Zentralaustralische Zeit|Zentralaustralische Normalzeit|Zentral-/Westaustralische Normalzeit|Ostaustralische Zeit|Ostaustralische Normalzeit|Lord-Howe-Zeit|Ostaustralische Zeit|Westaustralische Normalzeit|Ostaustralische Zeit|\
    Mitteleuropäische Zeit|Mitteleuropäische Zeit|Samara-Normalzeit|Osteuropäische Zeit|Mitteleuropäische Zeit|Mitteleuropäische Zeit|Mitteleuropäische Zeit|Mitteleuropäische Zeit|Osteuropäische Zeit|Mitteleuropäische Zeit|Mitteleuropäische Zeit|Osteuropäische Zeit|Mitteleuropäische Zeit|Irland (Ortszeit)|Mitteleuropäische Zeit|\
    Guernsey (Ortszeit)|Osteuropäische Zeit|Isle of Man (Ortszeit)|Türkische Normalzeit|Jersey (Ortszeit)|Osteuropäische Normalzeit|Osteuropäische Zeit|Moskauer Normalzeit|Westeuropäische Zeit|Mitteleuropäische Zeit|Vereinigtes Königreich (Ortszeit)|Mitteleuropäische Zeit|Mitteleuropäische Zeit|Mitteleuropäische Zeit|Osteuropäische Zeit|\
    Moskauer Normalzeit|Mitteleuropäische Zeit|Moskauer Normalzeit|Mitteleuropäische Zeit|Mitteleuropäische Zeit|Mitteleuropäische Zeit|Mitteleuropäische Zeit|Osteuropäische Zeit|Mitteleuropäische Zeit|Samara-Normalzeit|Mitteleuropäische Zeit|Mitteleuropäische Zeit|Samara-Normalzeit|Moskauer Normalzeit|Mitteleuropäische Zeit|\
    Osteuropäische Zeit|Mitteleuropäische Zeit|Osteuropäische Zeit|Mitteleuropäische Zeit|Samara-Normalzeit|Mitteleuropäische Zeit|Mitteleuropäische Zeit|Mitteleuropäische Zeit|Osteuropäische Zeit|Moskauer Normalzeit|Mitteleuropäische Zeit|Mitteleuropäische Zeit|Mitteleuropäische Zeit|Ostafrikanische Zeit|Indischer-Ozean-Zeit|\
    Weihnachtsinsel-Zeit|Kokosinseln-Zeit|Ostafrikanische Zeit|Französische-Süd-und-Antarktisgebiete-Zeit|Seychellen-Zeit|Malediven-Zeit|Mauritius-Normalzeit|Ostafrikanische Zeit|Réunion-Zeit|Apia-Normalzeit|Neuseeland-Zeit|Bougainville (Ortszeit)|Chatham-Zeit|Osterinsel-Zeit|Vanuatu-Normalzeit|Phoenixinseln-Zeit|Tokelau-Zeit|\
    Fidschi-Normalzeit|Tuvalu-Zeit|Galapagos-Zeit|Gambier-Zeit|Salomoninseln-Zeit|Chamorro-Zeit|Hawaii-Aleuten-Normalzeit|Linieninseln-Zeit|Kosrae-Zeit|Marshallinseln-Zeit|Marshallinseln-Zeit|Marquesas-Zeit|Samoa-Normalzeit|Nauru-Zeit|Niue-Zeit|Norfolkinsel-Zeit|Neukaledonische Normalzeit|Samoa-Normalzeit|Palau-Zeit|Pitcairninseln-Zeit|\
    Pohnpei-Zeit|Papua-Neuguinea-Zeit|Cookinseln-Normalzeit|Chamorro-Zeit|Tahiti-Zeit|Gilbert-Inseln-Zeit|Tongaische Normalzeit|Chuuk-Zeit|Wake-Insel-Zeit|Wallis-und-Futuna-Zeit");

#[rustfmt::skip]
const DE_DE_CH_NAMES: NamesData = NamesData {
    regions: &DE_NAMES_REGIONS_2,
    currencies: &DE_NAMES_CURRENCIES_1,
    zones: &DE_NAMES_ZONES_1,
    ..DE_NAMES
};

#[rustfmt::skip]
pub(super) static DE_CH: LocaleData = LocaleData { number: DE_DE_CH_NUMBER, names: DE_DE_CH_NAMES, ..DE_BASE };
