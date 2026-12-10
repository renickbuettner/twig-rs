// Generated from ICU 78.3 (CLDR 48.0); do not edit.

use super::{
    CurrencyNames, CurrencySymbols, DateData, LanguageNames, LocaleData, LocaleNames, MonthNames, Names,
    NamesData, NumberData, RegionNames, WeekdayNames, ZoneNames,
};

#[rustfmt::skip]
static EN_NUMBER_CURRENCY_SYMBOLS: CurrencySymbols = CurrencySymbols::new(&[
    (7u16, "A$"), (19u16, "R$"), (25u16, "CA$"), (29u16, "CN¥"),
    (43u16, "€"), (46u16, "£"), (54u16, "HK$"), (60u16, "₪"),
    (61u16, "₹"), (67u16, "¥"), (73u16, "₩"), (94u16, "MX$"),
    (102u16, "NZ$"), (107u16, "₱"), (139u16, "NT$"), (143u16, "$"),
    (147u16, "₫"), (150u16, "FCFA"), (151u16, "EC$"), (152u16, "Cg."),
    (154u16, "F CFA"), (155u16, "CFPF"),
]);

#[rustfmt::skip]
const EN_NUMBER: NumberData = NumberData {
    decimal: '.',
    grouping: ',',
    minus: "-",
    infinity: "∞",
    nan: "NaN",
    percent_sign: "%",
    min_grouping_digits: 1u8,
    currency_decimal: '.',
    currency_grouping: ',',
    percent_positive: "{number}{percent}",
    percent_negative: "{minus}{number}{percent}",
    currency_positive: "{currency}{number}",
    currency_negative: "{minus}{currency}{number}",
    currency_symbols: &EN_NUMBER_CURRENCY_SYMBOLS,
};

#[rustfmt::skip]
const EN_DATE_MONTHS_FORMAT_WIDE: MonthNames = MonthNames::new([
    "January", "February", "March", "April",
    "May", "June", "July", "August",
    "September", "October", "November", "December",
]);

#[rustfmt::skip]
const EN_DATE_MONTHS_FORMAT_ABBREVIATED: MonthNames = MonthNames::new([
    "Jan", "Feb", "Mar", "Apr",
    "May", "Jun", "Jul", "Aug",
    "Sep", "Oct", "Nov", "Dec",
]);

#[rustfmt::skip]
const EN_DATE_WEEKDAYS_WIDE: WeekdayNames = WeekdayNames::new([
    "Sunday", "Monday", "Tuesday", "Wednesday",
    "Thursday", "Friday", "Saturday",
]);

#[rustfmt::skip]
const EN_DATE_WEEKDAYS_ABBREVIATED: WeekdayNames = WeekdayNames::new([
    "Sun", "Mon", "Tue", "Wed",
    "Thu", "Fri", "Sat",
]);

#[rustfmt::skip]
const EN_DATE_DATE_PATTERNS: [&str; 4] = ["M'/'d'/'yy", "MMM' 'd', 'yyyy", "MMMM' 'd', 'yyyy", "EEEE', 'MMMM' 'd', 'yyyy"];

#[rustfmt::skip]
const EN_DATE_TIME_PATTERNS: [&str; 4] = ["h':'mm' 'a", "h':'mm':'ss' 'a", "h':'mm':'ss' 'a' 'z", "h':'mm':'ss' 'a' 'zzzz"];

#[rustfmt::skip]
const EN_DATE_DATETIME_PATTERNS: [&str; 4] = ["{date}, {time}", "{date}, {time}", "{date} at {time}", "{date} at {time}"];

#[rustfmt::skip]
const EN_DATE: DateData = DateData {
    months_format_wide: EN_DATE_MONTHS_FORMAT_WIDE,
    months_format_abbreviated: EN_DATE_MONTHS_FORMAT_ABBREVIATED,
    months_standalone_wide: EN_DATE_MONTHS_FORMAT_WIDE,
    months_standalone_abbreviated: EN_DATE_MONTHS_FORMAT_ABBREVIATED,
    weekdays_wide: EN_DATE_WEEKDAYS_WIDE,
    weekdays_abbreviated: EN_DATE_WEEKDAYS_ABBREVIATED,
    first_weekday: 0u8,
    am: "AM",
    pm: "PM",
    date_patterns: EN_DATE_DATE_PATTERNS,
    flexible_am: "AM",
    flexible_pm: "PM",
    time_patterns: EN_DATE_TIME_PATTERNS,
    datetime_patterns: EN_DATE_DATETIME_PATTERNS,
};

#[rustfmt::skip]
static EN_NAMES_REGIONS: RegionNames = Names::new("Andorra|United Arab Emirates|Afghanistan|Antigua & Barbuda|Anguilla|Albania|Armenia|Angola|Antarctica|Argentina|American Samoa|Austria|Australia|Aruba|Åland Islands|Azerbaijan|Bosnia & Herzegovina|Barbados|Bangladesh|Belgium|Burkina Faso|Bulgaria|Bahrain|Burundi|Benin|St. Barthélemy|Bermuda|Brunei|Bolivia|Caribbean Netherlands|Brazil|\
    Bahamas|Bhutan|Bouvet Island|Botswana|Belarus|Belize|Canada|Cocos (Keeling) Islands|Congo - Kinshasa|Central African Republic|Congo - Brazzaville|Switzerland|Côte d’Ivoire|Cook Islands|Chile|Cameroon|China|Colombia|Costa Rica|Cuba|Cape Verde|Curaçao|Christmas Island|Cyprus|Czechia|Germany|Djibouti|Denmark|Dominica|Dominican Republic|\
    Algeria|Ecuador|Estonia|Egypt|Western Sahara|Eritrea|Spain|Ethiopia|Finland|Fiji|Falkland Islands|Micronesia|Faroe Islands|France|Gabon|United Kingdom|Grenada|Georgia|French Guiana|Guernsey|Ghana|Gibraltar|Greenland|Gambia|Guinea|Guadeloupe|Equatorial Guinea|Greece|South Georgia & South Sandwich Islands|Guatemala|Guam|Guinea-Bissau|\
    Guyana|Hong Kong SAR China|Heard & McDonald Islands|Honduras|Croatia|Haiti|Hungary|Indonesia|Ireland|Israel|Isle of Man|India|British Indian Ocean Territory|Iraq|Iran|Iceland|Italy|Jersey|Jamaica|Jordan|Japan|Kenya|Kyrgyzstan|Cambodia|Kiribati|Comoros|St. Kitts & Nevis|North Korea|South Korea|Kuwait|Cayman Islands|Kazakhstan|Laos|Lebanon|\
    St. Lucia|Liechtenstein|Sri Lanka|Liberia|Lesotho|Lithuania|Luxembourg|Latvia|Libya|Morocco|Monaco|Moldova|Montenegro|St. Martin|Madagascar|Marshall Islands|North Macedonia|Mali|Myanmar (Burma)|Mongolia|Macao SAR China|Northern Mariana Islands|Martinique|Mauritania|Montserrat|Malta|Mauritius|Maldives|Malawi|Mexico|Malaysia|Mozambique|\
    Namibia|New Caledonia|Niger|Norfolk Island|Nigeria|Nicaragua|Netherlands|Norway|Nepal|Nauru|Niue|New Zealand|Oman|Panama|Peru|French Polynesia|Papua New Guinea|Philippines|Pakistan|Poland|St. Pierre & Miquelon|Pitcairn Islands|Puerto Rico|Palestinian Territories|Portugal|Palau|Paraguay|Qatar|Réunion|Romania|Serbia|Russia|Rwanda|\
    Saudi Arabia|Solomon Islands|Seychelles|Sudan|Sweden|Singapore|St. Helena|Slovenia|Svalbard & Jan Mayen|Slovakia|Sierra Leone|San Marino|Senegal|Somalia|Suriname|South Sudan|São Tomé & Príncipe|El Salvador|Sint Maarten|Syria|Eswatini|Turks & Caicos Islands|Chad|French Southern Territories|Togo|Thailand|Tajikistan|Tokelau|Timor-Leste|\
    Turkmenistan|Tunisia|Tonga|Türkiye|Trinidad & Tobago|Tuvalu|Taiwan|Tanzania|Ukraine|Uganda|U.S. Outlying Islands|United States|Uruguay|Uzbekistan|Vatican City|St. Vincent & Grenadines|Venezuela|British Virgin Islands|U.S. Virgin Islands|Vietnam|Vanuatu|Wallis & Futuna|Samoa|Yemen|Mayotte|South Africa|Zambia|Zimbabwe");

#[rustfmt::skip]
static EN_NAMES_LANGUAGES: LanguageNames = Names::new("Afar|Abkhazian|Avestan|Afrikaans|Akan|Amharic|Aragonese|Arabic|Assamese|Avaric|Aymara|Azerbaijani|Bashkir|Belarusian|Bulgarian|Bhojpuri|Bislama|Bambara|Bangla|Tibetan|Breton|Bosnian|Catalan|Chechen|Chamorro|Corsican|Cree|Czech|Church Slavic|Chuvash|Welsh|Danish|German|Divehi|Dzongkha|Ewe|Greek|English|Esperanto|Spanish|Estonian|Basque|\
    Persian|Fula|Finnish|Fijian|Faroese|French|Western Frisian|Irish|Scottish Gaelic|Galician|Guarani|Gujarati|Manx|Hausa|Hebrew|Hindi|Hiri Motu|Croatian|Haitian Creole|Hungarian|Armenian|Herero|Interlingua|Indonesian|Interlingue|Igbo|Sichuan Yi|Inupiaq|Indonesian|Ido|Icelandic|Italian|Inuktitut|Hebrew|Japanese|Yiddish|Javanese|Javanese|\
    Georgian|Kongo|Kikuyu|Kuanyama|Kazakh|Kalaallisut|Khmer|Kannada|Korean|Kanuri|Kashmiri|Kurdish|Komi|Cornish|Kyrgyz|Latin|Luxembourgish|Ganda|Limburgish|Lingala|Lao|Lithuanian|Luba-Katanga|Latvian|Malagasy|Marshallese|Māori|Macedonian|Malayalam|Mongolian|Romanian|Marathi|Malay|Maltese|Burmese|Nauru|Norwegian Bokmål|North Ndebele|Nepali|\
    Ndonga|Dutch|Norwegian Nynorsk|Norwegian|South Ndebele|Navajo|Nyanja|Occitan|Ojibwa|Oromo|Odia|Ossetic|Punjabi|Pali|Polish|Pashto|Portuguese|Quechua|Romansh|Rundi|Romanian|Russian|Kinyarwanda|Sanskrit|Sardinian|Sindhi|Northern Sami|Sango|Serbian (Latin)|Sinhala|Slovak|Slovenian|Samoan|Shona|Somali|Albanian|Serbian|Swati|Southern Sotho|\
    Sundanese|Swedish|Swahili|Tamil|Telugu|Tajik|Thai|Tigrinya|Turkmen|Filipino|Tswana|Tongan|Turkish|Tsonga|Tatar|Akan|Tahitian|Uyghur|Ukrainian|Urdu|Uzbek|Venda|Vietnamese|Volapük|Walloon|Wolof|Xhosa|Yiddish|Yoruba|Zhuang|Chinese|Zulu");

#[rustfmt::skip]
static EN_NAMES_CURRENCIES: CurrencyNames = Names::new("United Arab Emirates Dirham|Afghan Afghani|Albanian Lek|Armenian Dram|Netherlands Antillean Guilder|Angolan Kwanza|Argentine Peso|Australian Dollar|Aruban Florin|Azerbaijani Manat|Bosnia-Herzegovina Convertible Mark|Barbadian Dollar|Bangladeshi Taka|Bulgarian Lev|Bahraini Dinar|Burundian Franc|Bermudan Dollar|Brunei Dollar|\
    Bolivian Boliviano|Brazilian Real|Bahamian Dollar|Bhutanese Ngultrum|Botswanan Pula|Belarusian Ruble|Belize Dollar|Canadian Dollar|Congolese Franc|Swiss Franc|Chilean Peso|Chinese Yuan|Colombian Peso|Costa Rican Colón|Cuban Convertible Peso|Cuban Peso|Cape Verdean Escudo|Czech Koruna|Djiboutian Franc|Danish Krone|Dominican Peso|\
    Algerian Dinar|Egyptian Pound|Eritrean Nakfa|Ethiopian Birr|Euro|Fijian Dollar|Falkland Islands Pound|British Pound|Georgian Lari|Ghanaian Cedi|Gibraltar Pound|Gambian Dalasi|Guinean Franc|Guatemalan Quetzal|Guyanaese Dollar|Hong Kong Dollar|Honduran Lempira|Croatian Kuna|Haitian Gourde|Hungarian Forint|Indonesian Rupiah|\
    Israeli New Shekel|Indian Rupee|Iraqi Dinar|Iranian Rial|Icelandic Króna|Jamaican Dollar|Jordanian Dinar|Japanese Yen|Kenyan Shilling|Kyrgyz Som|Cambodian Riel|Comorian Franc|North Korean Won|South Korean Won|Kuwaiti Dinar|Cayman Islands Dollar|Kazakhstani Tenge|Laotian Kip|Lebanese Pound|Sri Lankan Rupee|Liberian Dollar|Lesotho Loti|\
    Libyan Dinar|Moroccan Dirham|Moldovan Leu|Malagasy Ariary|Macedonian Denar|Myanmar Kyat|Mongolian Tugrik|Macanese Pataca|Mauritanian Ouguiya|Mauritian Rupee|Maldivian Rufiyaa|Malawian Kwacha|Mexican Peso|Malaysian Ringgit|Mozambican Metical|Namibian Dollar|Nigerian Naira|Nicaraguan Córdoba|Norwegian Krone|Nepalese Rupee|\
    New Zealand Dollar|Omani Rial|Panamanian Balboa|Peruvian Sol|Papua New Guinean Kina|Philippine Peso|Pakistani Rupee|Polish Zloty|Paraguayan Guarani|Qatari Riyal|Romanian Leu|Serbian Dinar|Russian Ruble|Rwandan Franc|Saudi Riyal|Solomon Islands Dollar|Seychellois Rupee|Sudanese Pound|Swedish Krona|Singapore Dollar|St. Helena Pound|\
    Sierra Leonean Leone|Sierra Leonean Leone (1964—2022)|Somali Shilling|Surinamese Dollar|South Sudanese Pound|São Tomé & Príncipe Dobra|Salvadoran Colón|Syrian Pound|Swazi Lilangeni|Thai Baht|Tajikistani Somoni|Turkmenistani Manat|Tunisian Dinar|Tongan Paʻanga|Turkish Lira|Trinidad & Tobago Dollar|New Taiwan Dollar|Tanzanian Shilling|\
    Ukrainian Hryvnia|Ugandan Shilling|US Dollar|Uruguayan Peso|Uzbekistani Som|Venezuelan Bolívar|Vietnamese Dong|Vanuatu Vatu|Samoan Tala|Central African CFA Franc|East Caribbean Dollar|Caribbean guilder|Special Drawing Rights|West African CFA Franc|CFP Franc|Sucre|Yemeni Rial|South African Rand|Zambian Kwacha|Zimbabwean Gold|\
    Zimbabwean Dollar (2009–2024)");

#[rustfmt::skip]
static EN_NAMES_LANGUAGE_DIALECTS: LocaleNames = Names::new("Bulgarian (Bulgaria)|Catalan (Spain)|Czech (Czechia)|Danish (Denmark)|Austrian German|Swiss High German|German (Germany)|Greek (Greece)|British English|American English|European Spanish|Mexican Spanish|Spanish (United States)|Estonian (Estonia)|Finnish (Finland)|French (Belgium)|Canadian French|Swiss French|French (France)|\
    Irish (Ireland)|Croatian (Croatia)|Hungarian (Hungary)|Icelandic (Iceland)|Italian (Switzerland)|Italian (Italy)|Japanese (Japan)|Lithuanian (Lithuania)|Latvian (Latvia)|Maltese (Malta)|Norwegian Bokmål (Norway)|Flemish|Dutch (Netherlands)|Polish (Poland)|Brazilian Portuguese|European Portuguese|Romanian (Romania)|Russian (Russia)|\
    Slovak (Slovakia)|Slovenian (Slovenia)|Serbian (Cyrillic, Serbia)|Serbian (Latin)|Swedish (Sweden)|Turkish (Türkiye)|Ukrainian (Ukraine)|Chinese (Hong Kong SAR China)|Simplified Chinese|Chinese (Simplified, China)|Traditional Chinese|Chinese (Traditional, Hong Kong SAR China)|Chinese (Traditional, Macao SAR China)|\
    Chinese (Traditional, Taiwan)|Chinese (Macao SAR China)|Chinese (Taiwan)");

#[rustfmt::skip]
static EN_NAMES_ZONES: ZoneNames = Names::new("Greenwich Mean Time|Greenwich Mean Time|East Africa Time|Central European Standard Time|East Africa Time|Greenwich Mean Time|West Africa Time|Greenwich Mean Time|Greenwich Mean Time|Central Africa Time|West Africa Time|Central Africa Time|Eastern European Time|Morocco Time|Central European Time|Greenwich Mean Time|Greenwich Mean Time|\
    East Africa Time|East Africa Time|West Africa Time|Western Sahara Time|Greenwich Mean Time|Central Africa Time|Central Africa Time|South Africa Standard Time|Central Africa Time|East Africa Time|Central Africa Time|Central Africa Time|West Africa Time|West Africa Time|West Africa Time|Greenwich Mean Time|West Africa Time|\
    Central Africa Time|Central Africa Time|West Africa Time|Central Africa Time|South Africa Standard Time|South Africa Standard Time|East Africa Time|Greenwich Mean Time|East Africa Time|West Africa Time|West Africa Time|Greenwich Mean Time|Greenwich Mean Time|West Africa Time|Greenwich Mean Time|Eastern European Standard Time|\
    Central European Standard Time|Central Africa Time|Hawaii-Aleutian Time|Alaska Time|Atlantic Standard Time|Atlantic Standard Time|Brasilia Standard Time|Argentina Standard Time|Argentina Standard Time|Argentina Standard Time|Argentina Standard Time|Argentina Standard Time|Argentina Standard Time|Argentina Standard Time|\
    Atlantic Standard Time|Paraguay Time|Brasilia Standard Time|Central Standard Time|Atlantic Standard Time|Brasilia Standard Time|Central Standard Time|Atlantic Standard Time|Amazon Standard Time|Colombia Standard Time|Mountain Time|Argentina Standard Time|Mountain Time|Amazon Standard Time|Eastern Standard Time|Venezuela Time|\
    Argentina Standard Time|French Guiana Time|Eastern Standard Time|Central Time|Central Standard Time|Mountain Time|Eastern Standard Time|Argentina Standard Time|Central Standard Time|Chile Time|Mountain Standard Time|Amazon Standard Time|Atlantic Standard Time|Greenwich Mean Time|Yukon Time|Mountain Standard Time|Mountain Time|\
    Eastern Time|Atlantic Standard Time|Mountain Time|Acre Standard Time|Central Standard Time|Mountain Standard Time|Brasilia Standard Time|Atlantic Time|West Greenland Time|Atlantic Time|Eastern Time|Atlantic Standard Time|Atlantic Standard Time|Central Standard Time|Ecuador Time|Guyana Time|Atlantic Time|Cuba Time|\
    Mexican Pacific Standard Time|Central Time|Eastern Time|Eastern Time|Central Time|Eastern Time|Eastern Time|Eastern Time|Eastern Time|Mountain Time|Eastern Time|Eastern Standard Time|Argentina Standard Time|Alaska Time|Eastern Time|Atlantic Standard Time|Bolivia Time|Peru Standard Time|Pacific Time|Eastern Time|Atlantic Standard Time|\
    Brasilia Standard Time|Central Standard Time|Amazon Standard Time|Atlantic Standard Time|Atlantic Standard Time|Central Time|Mexican Pacific Standard Time|Argentina Standard Time|Central Time|Central Standard Time|Alaska Time|Central Standard Time|St. Pierre & Miquelon Time|Atlantic Time|Central Standard Time|Uruguay Standard Time|\
    Atlantic Standard Time|Eastern Time|Eastern Time|Alaska Time|Fernando de Noronha Standard Time|Central Time|Central Time|Central Time|Central Time|Eastern Standard Time|Suriname Time|Mountain Standard Time|Eastern Time|Atlantic Standard Time|Amazon Standard Time|Atlantic Standard Time|Punta Arenas Time|Central Time|Brasilia Standard Time|\
    Central Standard Time|Central Time|Acre Standard Time|Brasilia Standard Time|Chile Time|Atlantic Standard Time|Brasilia Standard Time|East Greenland Time|Alaska Time|Atlantic Standard Time|Newfoundland Time|Atlantic Standard Time|Atlantic Standard Time|Atlantic Standard Time|Atlantic Standard Time|Central Standard Time|\
    Central Standard Time|Atlantic Time|Pacific Time|Eastern Time|Atlantic Standard Time|Pacific Time|Yukon Time|Central Time|Alaska Time|Australian Western Standard Time|Davis Time|Dumont d’Urville Time|Australian Eastern Time|Mawson Time|New Zealand Time|Palmer Land Time|Rothera Time|Syowa Time|Troll Station Time|Vostok Time|\
    Central European Time|Arabian Standard Time|East Kazakhstan Time|Jordan Time|Kamchatka Standard Time|West Kazakhstan Time|West Kazakhstan Time|Turkmenistan Standard Time|West Kazakhstan Time|Arabian Standard Time|Arabian Standard Time|Azerbaijan Standard Time|Indochina Time|Krasnoyarsk Standard Time|Eastern European Time|Kyrgyzstan Time|\
    Brunei Time|India Standard Time|Yakutsk Standard Time|India Standard Time|Syria Time|Bangladesh Standard Time|Timor-Leste Time|Gulf Standard Time|Tajikistan Time|Eastern European Time|Eastern European Time|Eastern European Time|Hong Kong Standard Time|Khovd Standard Time|Irkutsk Standard Time|Western Indonesia Time|Eastern Indonesia Time|\
    Israel Time|Afghanistan Time|Kamchatka Standard Time|Pakistan Standard Time|Nepal Time|Yakutsk Standard Time|Krasnoyarsk Standard Time|Malaysia Time|Malaysia Time|Arabian Standard Time|China Standard Time|Magadan Standard Time|Central Indonesia Time|Philippine Standard Time|Gulf Standard Time|Eastern European Time|\
    Krasnoyarsk Standard Time|Krasnoyarsk Standard Time|Omsk Standard Time|West Kazakhstan Time|Indochina Time|Western Indonesia Time|Korean Standard Time|Arabian Standard Time|East Kazakhstan Time|West Kazakhstan Time|Myanmar Time|Arabian Standard Time|Indochina Time|Magadan Standard Time|Uzbekistan Standard Time|Korean Standard Time|\
    China Standard Time|Singapore Standard Time|Magadan Standard Time|Taiwan Standard Time|Uzbekistan Standard Time|Georgia Standard Time|Iran Standard Time|Bhutan Time|Japan Standard Time|Krasnoyarsk Standard Time|Ulaanbaatar Standard Time|Ürümqi Time|Vladivostok Standard Time|Indochina Time|Vladivostok Standard Time|Yakutsk Standard Time|\
    Yekaterinburg Standard Time|Armenia Standard Time|Azores Time|Atlantic Time|Western European Time|Cape Verde Standard Time|Western European Time|Western European Time|Greenwich Mean Time|South Georgia Time|Greenwich Mean Time|Falkland Islands Standard Time|Australian Central Time|Australian Eastern Standard Time|Australian Central Time|\
    Australian Central Standard Time|Australian Central Western Standard Time|Australian Eastern Time|Australian Eastern Standard Time|Lord Howe Time|Australian Eastern Time|Australian Western Standard Time|Australian Eastern Time|Central European Time|Central European Time|Samara Standard Time|Eastern European Time|Central European Time|\
    Central European Time|Central European Time|Central European Time|Eastern European Time|Central European Time|Central European Time|Eastern European Time|Central European Time|Ireland Time|Central European Time|Guernsey Time|Eastern European Time|Isle of Man Time|Türkiye Standard Time|Jersey Time|Eastern European Standard Time|\
    Eastern European Time|Moscow Standard Time|Western European Time|Central European Time|United Kingdom Time|Central European Time|Central European Time|Central European Time|Eastern European Time|Moscow Standard Time|Central European Time|Moscow Standard Time|Central European Time|Central European Time|Central European Time|\
    Central European Time|Eastern European Time|Central European Time|Samara Standard Time|Central European Time|Central European Time|Samara Standard Time|Moscow Standard Time|Central European Time|Eastern European Time|Central European Time|Eastern European Time|Central European Time|Samara Standard Time|Central European Time|\
    Central European Time|Central European Time|Eastern European Time|Moscow Standard Time|Central European Time|Central European Time|Central European Time|East Africa Time|Indian Ocean Time|Christmas Island Time|Cocos Islands Time|East Africa Time|French Southern & Antarctic Time|Seychelles Time|Maldives Time|Mauritius Standard Time|\
    East Africa Time|Réunion Time|Samoa Standard Time|New Zealand Time|Bougainville Time|Chatham Time|Easter Island Time|Vanuatu Standard Time|Phoenix Islands Time|Tokelau Time|Fiji Standard Time|Tuvalu Time|Galapagos Time|Gambier Time|Solomon Islands Time|Chamorro Standard Time|Hawaii-Aleutian Standard Time|Line Islands Time|Kosrae Time|\
    Marshall Islands Time|Marshall Islands Time|Marquesas Time|American Samoa Standard Time|Nauru Time|Niue Time|Norfolk Island Time|New Caledonia Standard Time|American Samoa Standard Time|Palau Time|Pitcairn Time|Pohnpei Time|Papua New Guinea Time|Cook Islands Standard Time|Chamorro Standard Time|Tahiti Time|Gilbert Islands Time|\
    Tonga Standard Time|Chuuk Time|Wake Island Time|Wallis & Futuna Time");

#[rustfmt::skip]
const EN_NAMES: NamesData = NamesData {
    regions: &EN_NAMES_REGIONS,
    languages: &EN_NAMES_LANGUAGES,
    currencies: &EN_NAMES_CURRENCIES,
    language_dialects: &EN_NAMES_LANGUAGE_DIALECTS,
    locale_pattern: "{0} ({1})",
    utc_name: "Coordinated Universal Time",
    gmt_positive: "GMT+{hour}:{minute}",
    gmt_negative: "GMT-{hour}:{minute}",
    zones: &EN_NAMES_ZONES,
    gmt_zero: "GMT+00:00",
};

#[rustfmt::skip]
const EN_BASE: LocaleData = LocaleData { number: EN_NUMBER, date: EN_DATE, names: EN_NAMES };

#[rustfmt::skip]
pub(super) static EN: LocaleData = EN_BASE;

#[rustfmt::skip]
static EN_NUMBER_CURRENCY_SYMBOLS_1: CurrencySymbols = CurrencySymbols::new(&[
    (7u16, "A$"), (19u16, "R$"), (25u16, "CA$"), (29u16, "CN¥"),
    (43u16, "€"), (46u16, "£"), (54u16, "HK$"), (60u16, "₪"),
    (61u16, "₹"), (67u16, "JP¥"), (73u16, "₩"), (94u16, "MX$"),
    (102u16, "NZ$"), (107u16, "₱"), (139u16, "NT$"), (143u16, "US$"),
    (147u16, "₫"), (150u16, "FCFA"), (151u16, "EC$"), (152u16, "Cg."),
    (154u16, "F CFA"), (155u16, "CFPF"),
]);

#[rustfmt::skip]
const EN_EN_GB_NUMBER: NumberData = NumberData {
    currency_symbols: &EN_NUMBER_CURRENCY_SYMBOLS_1,
    ..EN_NUMBER
};

#[rustfmt::skip]
const EN_DATE_MONTHS_FORMAT_ABBREVIATED_1: MonthNames = MonthNames::new([
    "Jan", "Feb", "Mar", "Apr",
    "May", "Jun", "Jul", "Aug",
    "Sept", "Oct", "Nov", "Dec",
]);

#[rustfmt::skip]
const EN_DATE_DATE_PATTERNS_1: [&str; 4] = ["dd'/'MM'/'yyyy", "d' 'MMM' 'yyyy", "d' 'MMMM' 'yyyy", "EEEE', 'd' 'MMMM' 'yyyy"];

#[rustfmt::skip]
const EN_DATE_TIME_PATTERNS_1: [&str; 4] = ["HH':'mm", "HH':'mm':'ss", "HH':'mm':'ss' 'z", "HH':'mm':'ss' 'zzzz"];

#[rustfmt::skip]
const EN_EN_GB_DATE: DateData = DateData {
    months_format_abbreviated: EN_DATE_MONTHS_FORMAT_ABBREVIATED_1,
    months_standalone_abbreviated: EN_DATE_MONTHS_FORMAT_ABBREVIATED_1,
    first_weekday: 1u8,
    am: "am",
    pm: "pm",
    date_patterns: EN_DATE_DATE_PATTERNS_1,
    flexible_am: "am",
    flexible_pm: "pm",
    time_patterns: EN_DATE_TIME_PATTERNS_1,
    ..EN_DATE
};

#[rustfmt::skip]
static EN_NAMES_REGIONS_1: RegionNames = Names::new("Andorra|United Arab Emirates|Afghanistan|Antigua & Barbuda|Anguilla|Albania|Armenia|Angola|Antarctica|Argentina|American Samoa|Austria|Australia|Aruba|Åland Islands|Azerbaijan|Bosnia & Herzegovina|Barbados|Bangladesh|Belgium|Burkina Faso|Bulgaria|Bahrain|Burundi|Benin|St Barthélemy|Bermuda|Brunei|Bolivia|Caribbean Netherlands|Brazil|\
    Bahamas|Bhutan|Bouvet Island|Botswana|Belarus|Belize|Canada|Cocos (Keeling) Islands|Congo - Kinshasa|Central African Republic|Congo - Brazzaville|Switzerland|Côte d’Ivoire|Cook Islands|Chile|Cameroon|China|Colombia|Costa Rica|Cuba|Cape Verde|Curaçao|Christmas Island|Cyprus|Czechia|Germany|Djibouti|Denmark|Dominica|Dominican Republic|\
    Algeria|Ecuador|Estonia|Egypt|Western Sahara|Eritrea|Spain|Ethiopia|Finland|Fiji|Falkland Islands|Micronesia|Faroe Islands|France|Gabon|United Kingdom|Grenada|Georgia|French Guiana|Guernsey|Ghana|Gibraltar|Greenland|Gambia|Guinea|Guadeloupe|Equatorial Guinea|Greece|South Georgia & South Sandwich Islands|Guatemala|Guam|Guinea-Bissau|\
    Guyana|Hong Kong SAR China|Heard & McDonald Islands|Honduras|Croatia|Haiti|Hungary|Indonesia|Ireland|Israel|Isle of Man|India|British Indian Ocean Territory|Iraq|Iran|Iceland|Italy|Jersey|Jamaica|Jordan|Japan|Kenya|Kyrgyzstan|Cambodia|Kiribati|Comoros|St Kitts & Nevis|North Korea|South Korea|Kuwait|Cayman Islands|Kazakhstan|Laos|Lebanon|\
    St Lucia|Liechtenstein|Sri Lanka|Liberia|Lesotho|Lithuania|Luxembourg|Latvia|Libya|Morocco|Monaco|Moldova|Montenegro|St Martin|Madagascar|Marshall Islands|North Macedonia|Mali|Myanmar (Burma)|Mongolia|Macao SAR China|Northern Mariana Islands|Martinique|Mauritania|Montserrat|Malta|Mauritius|Maldives|Malawi|Mexico|Malaysia|Mozambique|\
    Namibia|New Caledonia|Niger|Norfolk Island|Nigeria|Nicaragua|Netherlands|Norway|Nepal|Nauru|Niue|New Zealand|Oman|Panama|Peru|French Polynesia|Papua New Guinea|Philippines|Pakistan|Poland|St Pierre & Miquelon|Pitcairn Islands|Puerto Rico|Palestinian Territories|Portugal|Palau|Paraguay|Qatar|Réunion|Romania|Serbia|Russia|Rwanda|\
    Saudi Arabia|Solomon Islands|Seychelles|Sudan|Sweden|Singapore|St Helena|Slovenia|Svalbard & Jan Mayen|Slovakia|Sierra Leone|San Marino|Senegal|Somalia|Suriname|South Sudan|São Tomé & Príncipe|El Salvador|Sint Maarten|Syria|Eswatini|Turks & Caicos Islands|Chad|French Southern Territories|Togo|Thailand|Tajikistan|Tokelau|Timor-Leste|\
    Turkmenistan|Tunisia|Tonga|Türkiye|Trinidad & Tobago|Tuvalu|Taiwan|Tanzania|Ukraine|Uganda|US Outlying Islands|United States|Uruguay|Uzbekistan|Vatican City|St Vincent & the Grenadines|Venezuela|British Virgin Islands|US Virgin Islands|Vietnam|Vanuatu|Wallis & Futuna|Samoa|Yemen|Mayotte|South Africa|Zambia|Zimbabwe");

#[rustfmt::skip]
static EN_NAMES_LANGUAGES_1: LanguageNames = Names::new("Afar|Abkhazian|Avestan|Afrikaans|Akan|Amharic|Aragonese|Arabic|Assamese|Avaric|Aymara|Azerbaijani|Bashkir|Belarusian|Bulgarian|Bhojpuri|Bislama|Bambara|Bangla|Tibetan|Breton|Bosnian|Catalan|Chechen|Chamorro|Corsican|Cree|Czech|Church Slavic|Chuvash|Welsh|Danish|German|Divehi|Dzongkha|Ewe|Greek|English|Esperanto|Spanish|Estonian|Basque|\
    Persian|Fulah|Finnish|Fijian|Faroese|French|Western Frisian|Irish|Scottish Gaelic|Galician|Guarani|Gujarati|Manx|Hausa|Hebrew|Hindi|Hiri Motu|Croatian|Haitian Creole|Hungarian|Armenian|Herero|Interlingua|Indonesian|Interlingue|Igbo|Sichuan Yi|Inupiaq|Indonesian|Ido|Icelandic|Italian|Inuktitut|Hebrew|Japanese|Yiddish|Javanese|Javanese|\
    Georgian|Kongo|Kikuyu|Kuanyama|Kazakh|Kalaallisut|Khmer|Kannada|Korean|Kanuri|Kashmiri|Kurdish|Komi|Cornish|Kyrgyz|Latin|Luxembourgish|Ganda|Limburgish|Lingala|Lao|Lithuanian|Luba-Katanga|Latvian|Malagasy|Marshallese|Māori|Macedonian|Malayalam|Mongolian|Romanian|Marathi|Malay|Maltese|Burmese|Nauru|Norwegian Bokmål|North Ndebele|Nepali|\
    Ndonga|Dutch|Norwegian Nynorsk|Norwegian|South Ndebele|Navajo|Nyanja|Occitan|Ojibwa|Oromo|Odia|Ossetic|Punjabi|Pali|Polish|Pashto|Portuguese|Quechua|Romansh|Rundi|Romanian|Russian|Kinyarwanda|Sanskrit|Sardinian|Sindhi|Northern Sami|Sango|Serbian (Latin)|Sinhala|Slovak|Slovenian|Samoan|Shona|Somali|Albanian|Serbian|Swati|Southern Sotho|\
    Sundanese|Swedish|Swahili|Tamil|Telugu|Tajik|Thai|Tigrinya|Turkmen|Filipino|Tswana|Tongan|Turkish|Tsonga|Tatar|Akan|Tahitian|Uyghur|Ukrainian|Urdu|Uzbek|Venda|Vietnamese|Volapük|Walloon|Wolof|Xhosa|Yiddish|Yoruba|Zhuang|Chinese|Zulu");

#[rustfmt::skip]
static EN_NAMES_CURRENCIES_1: CurrencyNames = Names::new("United Arab Emirates Dirham|Afghan Afghani|Albanian Lek|Armenian Dram|Netherlands Antillean Guilder|Angolan Kwanza|Argentine Peso|Australian Dollar|Aruban Florin|Azerbaijani Manat|Bosnia-Herzegovina Convertible Mark|Barbadian Dollar|Bangladeshi Taka|Bulgarian Lev|Bahraini Dinar|Burundian Franc|Bermudian Dollar|Brunei Dollar|\
    Bolivian Boliviano|Brazilian Real|Bahamian Dollar|Bhutanese Ngultrum|Botswanan Pula|Belarusian Rouble|Belize Dollar|Canadian Dollar|Congolese Franc|Swiss Franc|Chilean Peso|Chinese Yuan|Colombian Peso|Costa Rican Colón|Cuban Convertible Peso|Cuban Peso|Cape Verdean Escudo|Czech Koruna|Djiboutian Franc|Danish Krone|Dominican Peso|\
    Algerian Dinar|Egyptian Pound|Eritrean Nakfa|Ethiopian Birr|Euro|Fijian Dollar|Falkland Islands Pound|British Pound|Georgian Lari|Ghanaian Cedi|Gibraltar Pound|Gambian Dalasi|Guinean Franc|Guatemalan Quetzal|Guyanaese Dollar|Hong Kong Dollar|Honduran Lempira|Croatian Kuna|Haitian Gourde|Hungarian Forint|Indonesian Rupiah|\
    Israeli New Shekel|Indian Rupee|Iraqi Dinar|Iranian Rial|Icelandic Króna|Jamaican Dollar|Jordanian Dinar|Japanese Yen|Kenyan Shilling|Kyrgyz Som|Cambodian Riel|Comorian Franc|North Korean Won|South Korean Won|Kuwaiti Dinar|Cayman Islands Dollar|Kazakhstani Tenge|Laotian Kip|Lebanese Pound|Sri Lankan Rupee|Liberian Dollar|Lesotho Loti|\
    Libyan Dinar|Moroccan Dirham|Moldovan Leu|Malagasy Ariary|Macedonian Denar|Myanmar Kyat|Mongolian Tugrik|Macanese Pataca|Mauritanian Ouguiya|Mauritian Rupee|Maldivian Rufiyaa|Malawian Kwacha|Mexican Peso|Malaysian Ringgit|Mozambican Metical|Namibian Dollar|Nigerian Naira|Nicaraguan Córdoba|Norwegian Krone|Nepalese Rupee|\
    New Zealand Dollar|Omani Rial|Panamanian Balboa|Peruvian Sol|Papua New Guinean Kina|Philippine Peso|Pakistani Rupee|Polish Zloty|Paraguayan Guarani|Qatari Riyal|Romanian Leu|Serbian Dinar|Russian Rouble|Rwandan Franc|Saudi Riyal|Solomon Islands Dollar|Seychellois Rupee|Sudanese Pound|Swedish Krona|Singapore Dollar|St Helena Pound|\
    Sierra Leonean Leone|Sierra Leonean Leone (1964—2022)|Somali Shilling|Surinamese Dollar|South Sudanese Pound|São Tomé & Príncipe Dobra|Salvadoran Colón|Syrian Pound|Swazi Lilangeni|Thai Baht|Tajikistani Somoni|Turkmenistani Manat|Tunisian Dinar|Tongan Paʻanga|Turkish Lira|Trinidad & Tobago Dollar|New Taiwan Dollar|Tanzanian Shilling|\
    Ukrainian Hryvnia|Ugandan Shilling|US Dollar|Uruguayan Peso|Uzbekistani Som|Venezuelan Bolívar|Vietnamese Dong|Vanuatu Vatu|Samoan Tala|Central African CFA Franc|East Caribbean Dollar|Caribbean guilder|Special Drawing Rights|West African CFA Franc|CFP Franc|Sucre|Yemeni Rial|South African Rand|Zambian Kwacha|Zimbabwean Gold|\
    Zimbabwean Dollar (2009–2024)");

#[rustfmt::skip]
static EN_NAMES_ZONES_1: ZoneNames = Names::new("Greenwich Mean Time|Greenwich Mean Time|East Africa Time|Central European Standard Time|East Africa Time|Greenwich Mean Time|West Africa Time|Greenwich Mean Time|Greenwich Mean Time|Central Africa Time|West Africa Time|Central Africa Time|Eastern European Time|Morocco Time|Central European Time|Greenwich Mean Time|Greenwich Mean Time|\
    East Africa Time|East Africa Time|West Africa Time|Western Sahara Time|Greenwich Mean Time|Central Africa Time|Central Africa Time|South Africa Standard Time|Central Africa Time|East Africa Time|Central Africa Time|Central Africa Time|West Africa Time|West Africa Time|West Africa Time|Greenwich Mean Time|West Africa Time|\
    Central Africa Time|Central Africa Time|West Africa Time|Central Africa Time|South Africa Standard Time|South Africa Standard Time|East Africa Time|Greenwich Mean Time|East Africa Time|West Africa Time|West Africa Time|Greenwich Mean Time|Greenwich Mean Time|West Africa Time|Greenwich Mean Time|Eastern European Standard Time|\
    Central European Standard Time|Central Africa Time|Hawaii-Aleutian Time|Alaska Time|Atlantic Standard Time|Atlantic Standard Time|Brasilia Standard Time|Argentina Standard Time|Argentina Standard Time|Argentina Standard Time|Argentina Standard Time|Argentina Standard Time|Argentina Standard Time|Argentina Standard Time|\
    Atlantic Standard Time|Paraguay Time|Brasilia Standard Time|Central Standard Time|Atlantic Standard Time|Brasilia Standard Time|Central Standard Time|Atlantic Standard Time|Amazon Standard Time|Colombia Standard Time|Mountain Time|Argentina Standard Time|Mountain Time|Amazon Standard Time|Eastern Standard Time|Venezuela Time|\
    Argentina Standard Time|French Guiana Time|Eastern Standard Time|Central Time|Central Standard Time|Mountain Time|Eastern Standard Time|Argentina Standard Time|Central Standard Time|Chile Time|Mountain Standard Time|Amazon Standard Time|Atlantic Standard Time|Greenwich Mean Time|Yukon Time|Mountain Standard Time|Mountain Time|\
    Eastern Time|Atlantic Standard Time|Mountain Time|Acre Standard Time|Central Standard Time|Mountain Standard Time|Brasilia Standard Time|Atlantic Time|West Greenland Time|Atlantic Time|Eastern Time|Atlantic Standard Time|Atlantic Standard Time|Central Standard Time|Ecuador Time|Guyana Time|Atlantic Time|Cuba Time|\
    Mexican Pacific Standard Time|Central Time|Eastern Time|Eastern Time|Central Time|Eastern Time|Eastern Time|Eastern Time|Eastern Time|Mountain Time|Eastern Time|Eastern Standard Time|Argentina Standard Time|Alaska Time|Eastern Time|Atlantic Standard Time|Bolivia Time|Peru Standard Time|Pacific Time|Eastern Time|Atlantic Standard Time|\
    Brasilia Standard Time|Central Standard Time|Amazon Standard Time|Atlantic Standard Time|Atlantic Standard Time|Central Time|Mexican Pacific Standard Time|Argentina Standard Time|Central Time|Central Standard Time|Alaska Time|Central Standard Time|St Pierre & Miquelon Time|Atlantic Time|Central Standard Time|Uruguay Standard Time|\
    Atlantic Standard Time|Eastern Time|Eastern Time|Alaska Time|Fernando de Noronha Standard Time|Central Time|Central Time|Central Time|Central Time|Eastern Standard Time|Suriname Time|Mountain Standard Time|Eastern Time|Atlantic Standard Time|Amazon Standard Time|Atlantic Standard Time|Punta Arenas Time|Central Time|Brasilia Standard Time|\
    Central Standard Time|Central Time|Acre Standard Time|Brasilia Standard Time|Chile Time|Atlantic Standard Time|Brasilia Standard Time|East Greenland Time|Alaska Time|Atlantic Standard Time|Newfoundland Time|Atlantic Standard Time|Atlantic Standard Time|Atlantic Standard Time|Atlantic Standard Time|Central Standard Time|\
    Central Standard Time|Atlantic Time|Pacific Time|Eastern Time|Atlantic Standard Time|Pacific Time|Yukon Time|Central Time|Alaska Time|Australian Western Standard Time|Davis Time|Dumont d’Urville Time|Australian Eastern Time|Mawson Time|New Zealand Time|Palmer Land Time|Rothera Time|Syowa Time|Troll Station Time|Vostok Time|\
    Central European Time|Arabian Standard Time|East Kazakhstan Time|Jordan Time|Kamchatka Standard Time|West Kazakhstan Time|West Kazakhstan Time|Turkmenistan Standard Time|West Kazakhstan Time|Arabian Standard Time|Arabian Standard Time|Azerbaijan Standard Time|Indochina Time|Krasnoyarsk Standard Time|Eastern European Time|Kyrgyzstan Time|\
    Brunei Time|India Standard Time|Yakutsk Standard Time|India Standard Time|Syria Time|Bangladesh Standard Time|Timor-Leste Time|Gulf Standard Time|Tajikistan Time|Eastern European Time|Eastern European Time|Eastern European Time|Hong Kong Standard Time|Khovd Standard Time|Irkutsk Standard Time|Western Indonesia Time|Eastern Indonesia Time|\
    Israel Time|Afghanistan Time|Kamchatka Standard Time|Pakistan Standard Time|Nepal Time|Yakutsk Standard Time|Krasnoyarsk Standard Time|Malaysia Time|Malaysia Time|Arabian Standard Time|China Standard Time|Magadan Standard Time|Central Indonesia Time|Philippine Standard Time|Gulf Standard Time|Eastern European Time|\
    Krasnoyarsk Standard Time|Krasnoyarsk Standard Time|Omsk Standard Time|West Kazakhstan Time|Indochina Time|Western Indonesia Time|Korean Standard Time|Arabian Standard Time|East Kazakhstan Time|West Kazakhstan Time|Myanmar Time|Arabian Standard Time|Indochina Time|Magadan Standard Time|Uzbekistan Standard Time|Korean Standard Time|\
    China Standard Time|Singapore Standard Time|Magadan Standard Time|Taiwan Standard Time|Uzbekistan Standard Time|Georgia Standard Time|Iran Standard Time|Bhutan Time|Japan Standard Time|Krasnoyarsk Standard Time|Ulaanbaatar Standard Time|Ürümqi Time|Vladivostok Standard Time|Indochina Time|Vladivostok Standard Time|Yakutsk Standard Time|\
    Yekaterinburg Standard Time|Armenia Standard Time|Azores Time|Atlantic Time|Western European Time|Cape Verde Standard Time|Western European Time|Western European Time|Greenwich Mean Time|South Georgia Time|Greenwich Mean Time|Falkland Islands Standard Time|Australian Central Time|Australian Eastern Standard Time|Australian Central Time|\
    Australian Central Standard Time|Australian Central Western Standard Time|Australian Eastern Time|Australian Eastern Standard Time|Lord Howe Time|Australian Eastern Time|Australian Western Standard Time|Australian Eastern Time|Central European Time|Central European Time|Samara Standard Time|Eastern European Time|Central European Time|\
    Central European Time|Central European Time|Central European Time|Eastern European Time|Central European Time|Central European Time|Eastern European Time|Central European Time|Ireland Time|Central European Time|Guernsey Time|Eastern European Time|Isle of Man Time|Türkiye Standard Time|Jersey Time|Eastern European Standard Time|\
    Eastern European Time|Moscow Standard Time|Western European Time|Central European Time|United Kingdom Time|Central European Time|Central European Time|Central European Time|Eastern European Time|Moscow Standard Time|Central European Time|Moscow Standard Time|Central European Time|Central European Time|Central European Time|\
    Central European Time|Eastern European Time|Central European Time|Samara Standard Time|Central European Time|Central European Time|Samara Standard Time|Moscow Standard Time|Central European Time|Eastern European Time|Central European Time|Eastern European Time|Central European Time|Samara Standard Time|Central European Time|\
    Central European Time|Central European Time|Eastern European Time|Moscow Standard Time|Central European Time|Central European Time|Central European Time|East Africa Time|Indian Ocean Time|Christmas Island Time|Cocos Islands Time|East Africa Time|French Southern & Antarctic Time|Seychelles Time|Maldives Time|Mauritius Standard Time|\
    East Africa Time|Réunion Time|Samoa Standard Time|New Zealand Time|Bougainville Time|Chatham Time|Easter Island Time|Vanuatu Standard Time|Phoenix Islands Time|Tokelau Time|Fiji Standard Time|Tuvalu Time|Galapagos Time|Gambier Time|Solomon Islands Time|Chamorro Standard Time|Hawaii-Aleutian Standard Time|Line Islands Time|Kosrae Time|\
    Marshall Islands Time|Marshall Islands Time|Marquesas Time|American Samoa Standard Time|Nauru Time|Niue Time|Norfolk Island Time|New Caledonia Standard Time|American Samoa Standard Time|Palau Time|Pitcairn Time|Pohnpei Time|Papua New Guinea Time|Cook Islands Standard Time|Chamorro Standard Time|Tahiti Time|Gilbert Islands Time|\
    Tonga Standard Time|Chuuk Time|Wake Island Time|Wallis & Futuna Time");

#[rustfmt::skip]
const EN_EN_GB_NAMES: NamesData = NamesData {
    regions: &EN_NAMES_REGIONS_1,
    languages: &EN_NAMES_LANGUAGES_1,
    currencies: &EN_NAMES_CURRENCIES_1,
    zones: &EN_NAMES_ZONES_1,
    ..EN_NAMES
};

#[rustfmt::skip]
pub(super) static EN_GB: LocaleData = LocaleData { number: EN_EN_GB_NUMBER, date: EN_EN_GB_DATE, names: EN_EN_GB_NAMES };
