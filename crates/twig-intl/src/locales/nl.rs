// Generated from ICU 78.3 (CLDR 48.0); do not edit.

use super::{
    CurrencyNames, CurrencySymbols, DateData, LanguageNames, LocaleData, LocaleNames, MonthNames, Names,
    NamesData, NumberData, RegionNames, WeekdayNames, ZoneNames,
};

#[rustfmt::skip]
static NL_NUMBER_CURRENCY_SYMBOLS: CurrencySymbols = CurrencySymbols::new(&[
    (7u16, "AU$"), (19u16, "R$"), (25u16, "C$"), (29u16, "CN¥"),
    (43u16, "€"), (44u16, "FJ$"), (46u16, "£"), (54u16, "HK$"),
    (60u16, "₪"), (61u16, "₹"), (67u16, "JP¥"), (73u16, "₩"),
    (94u16, "MX$"), (102u16, "NZ$"), (117u16, "SI$"), (132u16, "฿"),
    (139u16, "NT$"), (143u16, "US$"), (147u16, "₫"), (150u16, "FCFA"),
    (151u16, "EC$"), (152u16, "Cg."), (154u16, "F CFA"), (160u16, "ZiG"),
]);

#[rustfmt::skip]
const NL_NUMBER: NumberData = NumberData {
    decimal: ',',
    grouping: '.',
    minus: "-",
    infinity: "∞",
    nan: "NaN",
    percent_sign: "%",
    min_grouping_digits: 1u8,
    currency_decimal: ',',
    currency_grouping: '.',
    percent_positive: "{number}{percent}",
    percent_negative: "{minus}{number}{percent}",
    currency_positive: "{currency} {number}",
    currency_negative: "{currency} {minus}{number}",
    currency_symbols: &NL_NUMBER_CURRENCY_SYMBOLS,
};

#[rustfmt::skip]
const NL_DATE_MONTHS_FORMAT_WIDE: MonthNames = MonthNames::new([
    "januari", "februari", "maart", "april",
    "mei", "juni", "juli", "augustus",
    "september", "oktober", "november", "december",
]);

#[rustfmt::skip]
const NL_DATE_MONTHS_FORMAT_ABBREVIATED: MonthNames = MonthNames::new([
    "jan", "feb", "mrt", "apr",
    "mei", "jun", "jul", "aug",
    "sep", "okt", "nov", "dec",
]);

#[rustfmt::skip]
const NL_DATE_WEEKDAYS_WIDE: WeekdayNames = WeekdayNames::new([
    "zondag", "maandag", "dinsdag", "woensdag",
    "donderdag", "vrijdag", "zaterdag",
]);

#[rustfmt::skip]
const NL_DATE_WEEKDAYS_ABBREVIATED: WeekdayNames = WeekdayNames::new([
    "zo", "ma", "di", "wo",
    "do", "vr", "za",
]);

#[rustfmt::skip]
const NL_DATE_DATE_PATTERNS: [&str; 4] = ["dd'-'MM'-'yyyy", "d' 'MMM' 'yyyy", "d' 'MMMM' 'yyyy", "EEEE' 'd' 'MMMM' 'yyyy"];

#[rustfmt::skip]
const NL_DATE_TIME_PATTERNS: [&str; 4] = ["HH':'mm", "HH':'mm':'ss", "HH':'mm':'ss' 'z", "HH':'mm':'ss' 'zzzz"];

#[rustfmt::skip]
const NL_DATE_DATETIME_PATTERNS: [&str; 4] = ["{date}, {time}", "{date}, {time}", "{date} om {time}", "{date} om {time}"];

#[rustfmt::skip]
const NL_DATE: DateData = DateData {
    months_format_wide: NL_DATE_MONTHS_FORMAT_WIDE,
    months_format_abbreviated: NL_DATE_MONTHS_FORMAT_ABBREVIATED,
    months_standalone_wide: NL_DATE_MONTHS_FORMAT_WIDE,
    months_standalone_abbreviated: NL_DATE_MONTHS_FORMAT_ABBREVIATED,
    weekdays_wide: NL_DATE_WEEKDAYS_WIDE,
    weekdays_abbreviated: NL_DATE_WEEKDAYS_ABBREVIATED,
    first_weekday: 1u8,
    am: "a.m.",
    pm: "p.m.",
    date_patterns: NL_DATE_DATE_PATTERNS,
    flexible_am: "a.m.",
    flexible_pm: "p.m.",
    time_patterns: NL_DATE_TIME_PATTERNS,
    datetime_patterns: NL_DATE_DATETIME_PATTERNS,
};

#[rustfmt::skip]
static NL_NAMES_REGIONS: RegionNames = Names::new("Andorra|Verenigde Arabische Emiraten|Afghanistan|Antigua en Barbuda|Anguilla|Albanië|Armenië|Angola|Antarctica|Argentinië|Amerikaans-Samoa|Oostenrijk|Australië|Aruba|Åland|Azerbeidzjan|Bosnië en Herzegovina|Barbados|Bangladesh|België|Burkina Faso|Bulgarije|Bahrein|Burundi|Benin|Saint-Barthélemy|Bermuda|Brunei|Bolivia|Caribisch Nederland|\
    Brazilië|Bahama’s|Bhutan|Bouveteiland|Botswana|Belarus|Belize|Canada|Cocoseilanden|Congo-Kinshasa|Centraal-Afrikaanse Republiek|Congo-Brazzaville|Zwitserland|Ivoorkust|Cookeilanden|Chili|Kameroen|China|Colombia|Costa Rica|Cuba|Kaapverdië|Curaçao|Christmaseiland|Cyprus|Tsjechië|Duitsland|Djibouti|Denemarken|Dominica|Dominicaanse Republiek|\
    Algerije|Ecuador|Estland|Egypte|Westelijke Sahara|Eritrea|Spanje|Ethiopië|Finland|Fiji|Falklandeilanden|Micronesia|Faeröer|Frankrijk|Gabon|Verenigd Koninkrijk|Grenada|Georgië|Frans-Guyana|Guernsey|Ghana|Gibraltar|Groenland|Gambia|Guinee|Guadeloupe|Equatoriaal-Guinea|Griekenland|Zuid-Georgia en Zuidelijke Sandwicheilanden|Guatemala|Guam|\
    Guinee-Bissau|Guyana|Hongkong SAR van China|Heard en McDonaldeilanden|Honduras|Kroatië|Haïti|Hongarije|Indonesië|Ierland|Israël|Isle of Man|India|Brits Indische Oceaanterritorium|Irak|Iran|IJsland|Italië|Jersey|Jamaica|Jordanië|Japan|Kenia|Kirgizië|Cambodja|Kiribati|Comoren|Saint Kitts en Nevis|Noord-Korea|Zuid-Korea|Koeweit|\
    Kaaimaneilanden|Kazachstan|Laos|Libanon|Saint Lucia|Liechtenstein|Sri Lanka|Liberia|Lesotho|Litouwen|Luxemburg|Letland|Libië|Marokko|Monaco|Moldavië|Montenegro|Saint-Martin|Madagaskar|Marshalleilanden|Noord-Macedonië|Mali|Myanmar (Birma)|Mongolië|Macau SAR van China|Noordelijke Marianen|Martinique|Mauritanië|Montserrat|Malta|Mauritius|\
    Maldiven|Malawi|Mexico|Maleisië|Mozambique|Namibië|Nieuw-Caledonië|Niger|Norfolk|Nigeria|Nicaragua|Nederland|Noorwegen|Nepal|Nauru|Niue|Nieuw-Zeeland|Oman|Panama|Peru|Frans-Polynesië|Papoea-Nieuw-Guinea|Filipijnen|Pakistan|Polen|Saint-Pierre en Miquelon|Pitcairneilanden|Puerto Rico|Palestijnse gebieden|Portugal|Palau|Paraguay|Qatar|\
    Réunion|Roemenië|Servië|Rusland|Rwanda|Saoedi-Arabië|Salomonseilanden|Seychellen|Soedan|Zweden|Singapore|Sint-Helena|Slovenië|Spitsbergen en Jan Mayen|Slowakije|Sierra Leone|San Marino|Senegal|Somalië|Suriname|Zuid-Soedan|Sao Tomé en Principe|El Salvador|Sint-Maarten|Syrië|Eswatini|Turks- en Caicoseilanden|Tsjaad|\
    Franse Gebieden in de zuidelijke Indische Oceaan|Togo|Thailand|Tadzjikistan|Tokelau|Oost-Timor|Turkmenistan|Tunesië|Tonga|Turkije|Trinidad en Tobago|Tuvalu|Taiwan|Tanzania|Oekraïne|Oeganda|Kleine afgelegen eilanden van de Verenigde Staten|Verenigde Staten|Uruguay|Oezbekistan|Vaticaanstad|Saint Vincent en de Grenadines|Venezuela|\
    Britse Maagdeneilanden|Amerikaanse Maagdeneilanden|Vietnam|Vanuatu|Wallis en Futuna|Samoa|Jemen|Mayotte|Zuid-Afrika|Zambia|Zimbabwe");

#[rustfmt::skip]
static NL_NAMES_LANGUAGES: LanguageNames = Names::new("Afar|Abchazisch|Avestisch|Afrikaans|Akan|Amhaars|Aragonees|Arabisch|Assamees|Avarisch|Aymara|Azerbeidzjaans|Basjkiers|Belarussisch|Bulgaars|Bhojpuri|Bislama|Bambara|Bengaals|Tibetaans|Bretons|Bosnisch|Catalaans|Tsjetsjeens|Chamorro|Corsicaans|Cree|Tsjechisch|Kerkslavisch|Tsjoevasjisch|Welsh|Deens|Duits|Divehi|Dzongkha|Ewe|Grieks|Engels|\
    Esperanto|Spaans|Estisch|Baskisch|Perzisch|Fulah|Fins|Fijisch|Faeröers|Frans|Fries|Iers|Schots-Gaelisch|Galicisch|Guaraní|Gujarati|Manx|Hausa|Hebreeuws|Hindi|Hiri Motu|Kroatisch|Haïtiaans Creools|Hongaars|Armeens|Herero|Interlingua|Indonesisch|Interlingue|Igbo|Yi|Inupiaq|Indonesisch|Ido|IJslands|Italiaans|Inuktitut|Hebreeuws|Japans|\
    Jiddisch|Javaans|Javaans|Georgisch|Kongo|Gikuyu|Kuanyama|Kazachs|Groenlands|Khmer|Kannada|Koreaans|Kanuri|Kasjmiri|Koerdisch|Komi|Cornish|Kirgizisch|Latijn|Luxemburgs|Luganda|Limburgs|Lingala|Laotiaans|Litouws|Luba-Katanga|Lets|Malagassisch|Marshallees|Maori|Macedonisch|Malayalam|Mongools|Roemeens|Marathi|Maleis|Maltees|Birmaans|\
    Nauruaans|Noors - Bokmål|Noord-Ndebele|Nepalees|Ndonga|Nederlands|Noors - Nynorsk|Noors|Zuid-Ndbele|Navajo|Nyanja|Occitaans|Ojibwa|Afaan Oromo|Odia|Ossetisch|Punjabi|Pali|Pools|Pasjtoe|Portugees|Quechua|Reto-Romaans|Kirundi|Roemeens|Russisch|Kinyarwanda|Sanskriet|Sardijns|Sindhi|Noord-Samisch|Sango|Servisch (Latijns)|Singalees|Slowaaks|\
    Sloveens|Samoaans|Shona|Somalisch|Albanees|Servisch|Swazi|Zuid-Sotho|Soendanees|Zweeds|Swahili|Tamil|Telugu|Tadzjieks|Thai|Tigrinya|Turkmeens|Filipijns|Tswana|Tongaans|Turks|Tsonga|Tataars|Akan|Tahitiaans|Oeigoers|Oekraïens|Urdu|Oezbeeks|Venda|Vietnamees|Volapük|Waals|Wolof|Xhosa|Jiddisch|Yoruba|Zhuang|Chinees|Zoeloe");

#[rustfmt::skip]
static NL_NAMES_CURRENCIES: CurrencyNames = Names::new("Verenigde Arabische Emiraten-dirham|Afghaanse afghani|Albanese lek|Armeense dram|Nederlands-Antilliaanse gulden|Angolese kwanza|Argentijnse peso|Australische dollar|Arubaanse gulden|Azerbeidzjaanse manat|Bosnische convertibele mark|Barbadaanse dollar|Bengalese taka|Bulgaarse lev|Bahreinse dinar|Burundese frank|Bermuda-dollar|\
    Bruneise dollar|Boliviaanse boliviano|Braziliaanse real|Bahamaanse dollar|Bhutaanse ngultrum|Botswaanse pula|Belarussische roebel|Belizaanse dollar|Canadese dollar|Congolese frank|Zwitserse frank|Chileense peso|Chinese yuan|Colombiaanse peso|Costa Ricaanse colon|Cubaanse convertibele peso|Cubaanse peso|Kaapverdische escudo|\
    Tsjechische kroon|Djiboutiaanse frank|Deense kroon|Dominicaanse peso|Algerijnse dinar|Egyptisch pond|Eritrese nakfa|Ethiopische birr|Euro|Fiji-dollar|Falklandeilands pond|Britse pond|Georgische lari|Ghanese cedi|Gibraltarees pond|Gambiaanse dalasi|Guinese frank|Guatemalteekse quetzal|Guyaanse dollar|Hongkongse dollar|Hondurese lempira|\
    Kroatische kuna|Haïtiaanse gourde|Hongaarse forint|Indonesische roepia|Israëlische nieuwe shekel|Indiase roepie|Iraakse dinar|Iraanse rial|IJslandse kroon|Jamaicaanse dollar|Jordaanse dinar|Japanse yen|Keniaanse shilling|Kirgizische som|Cambodjaanse riel|Comorese frank|Noord-Koreaanse won|Zuid-Koreaanse won|Koeweitse dinar|\
    Kaaimaneilandse dollar|Kazachse tenge|Laotiaanse kip|Libanees pond|Sri Lankaanse roepie|Liberiaanse dollar|Lesothaanse loti|Libische dinar|Marokkaanse dirham|Moldavische leu|Malagassische ariary|Macedonische denar|Myanmarese kyat|Mongoolse tugrik|Macause pataca|Mauritaanse ouguiya|Mauritiaanse roepie|Maldivische rufiyaa|Malawische kwacha|\
    Mexicaanse peso|Maleisische ringgit|Mozambikaanse metical|Namibische dollar|Nigeriaanse naira|Nicaraguaanse córdoba|Noorse kroon|Nepalese roepie|Nieuw-Zeelandse dollar|Omaanse rial|Panamese balboa|Peruaanse sol|Papoea-Nieuw-Guinese kina|Filipijnse peso|Pakistaanse roepie|Poolse zloty|Paraguayaanse guarani|Qatarese rial|Roemeense leu|\
    Servische dinar|Russische roebel|Rwandese frank|Saoedi-Arabische riyal|Salomon-dollar|Seychelse roepie|Soedanees pond|Zweedse kroon|Singaporese dollar|Sint-Heleens pond|Sierra Leoonse leone|Sierra Leoonse leone (1964–2022)|Somalische shilling|Surinaamse dollar|Zuid-Soedanees pond|Santomese dobra|Salvadoraanse colón|Syrisch pond|\
    Swazische lilangeni|Thaise baht|Tadzjiekse somoni|Turkmeense manat|Tunesische dinar|Tongaanse paʻanga|Turkse lira|Trinidad en Tobago-dollar|Nieuwe Taiwanese dollar|Tanzaniaanse shilling|Oekraïense hryvnia|Oegandese shilling|Amerikaanse dollar|Uruguayaanse peso|Oezbeekse sum|Venezolaanse bolivar|Vietnamese dong|Vanuatuaanse vatu|\
    Samoaanse tala|CFA-frank|Oost-Caribische dollar|Caribische gulden|Special Drawing Rights|CFA-franc BCEAO|CFP-frank|Sucre|Jemenitische rial|Zuid-Afrikaanse rand|Zambiaanse kwacha|Zimbabwe Gold|Zimbabwaanse dollar (2009)");

#[rustfmt::skip]
static NL_NAMES_LANGUAGE_DIALECTS: LocaleNames = Names::new("Bulgaars (Bulgarije)|Catalaans (Spanje)|Tsjechisch (Tsjechië)|Deens (Denemarken)|Duits (Oostenrijk)|Duits (Zwitserland)|Duits (Duitsland)|Grieks (Griekenland)|Engels (Verenigd Koninkrijk)|Engels (Verenigde Staten)|Spaans (Spanje)|Spaans (Mexico)|Spaans (Verenigde Staten)|Estisch (Estland)|Fins (Finland)|Frans (België)|Frans (Canada)|\
    Frans (Zwitserland)|Frans (Frankrijk)|Iers (Ierland)|Kroatisch (Kroatië)|Hongaars (Hongarije)|IJslands (IJsland)|Italiaans (Zwitserland)|Italiaans (Italië)|Japans (Japan)|Litouws (Litouwen)|Lets (Letland)|Maltees (Malta)|Noors - Bokmål (Noorwegen)|Vlaams|Nederlands (Nederland)|Pools (Polen)|Portugees (Brazilië)|Portugees (Portugal)|\
    Roemeens (Roemenië)|Russisch (Rusland)|Slowaaks (Slowakije)|Sloveens (Slovenië)|Servisch (Cyrillisch, Servië)|Servisch (Latijns)|Zweeds (Zweden)|Turks (Turkije)|Oekraïens (Oekraïne)|Chinees (Hongkong SAR van China)|Chinees (vereenvoudigd)|Chinees (vereenvoudigd, China)|Chinees (traditioneel)|Chinees (traditioneel, Hongkong SAR van China)|\
    Chinees (traditioneel, Macau SAR van China)|Chinees (traditioneel, Taiwan)|Chinees (Macau SAR van China)|Chinees (Taiwan)");

#[rustfmt::skip]
static NL_NAMES_ZONES: ZoneNames = Names::new("Greenwich Mean Time|Greenwich Mean Time|Oost-Afrikaanse tijd|Midden-Europese standaardtijd|Oost-Afrikaanse tijd|Greenwich Mean Time|West-Afrikaanse tijd|Greenwich Mean Time|Greenwich Mean Time|Centraal-Afrikaanse tijd|West-Afrikaanse tijd|Centraal-Afrikaanse tijd|Oost-Europese tijd|tijd in Marokko|Midden-Europese tijd|Greenwich Mean Time|\
    Greenwich Mean Time|Oost-Afrikaanse tijd|Oost-Afrikaanse tijd|West-Afrikaanse tijd|tijd in Westelijke Sahara|Greenwich Mean Time|Centraal-Afrikaanse tijd|Centraal-Afrikaanse tijd|Zuid-Afrikaanse tijd|Centraal-Afrikaanse tijd|Oost-Afrikaanse tijd|Centraal-Afrikaanse tijd|Centraal-Afrikaanse tijd|West-Afrikaanse tijd|West-Afrikaanse tijd|\
    West-Afrikaanse tijd|Greenwich Mean Time|West-Afrikaanse tijd|Centraal-Afrikaanse tijd|Centraal-Afrikaanse tijd|West-Afrikaanse tijd|Centraal-Afrikaanse tijd|Zuid-Afrikaanse tijd|Zuid-Afrikaanse tijd|Oost-Afrikaanse tijd|Greenwich Mean Time|Oost-Afrikaanse tijd|West-Afrikaanse tijd|West-Afrikaanse tijd|Greenwich Mean Time|\
    Greenwich Mean Time|West-Afrikaanse tijd|Greenwich Mean Time|Oost-Europese standaardtijd|Midden-Europese standaardtijd|Centraal-Afrikaanse tijd|Hawaii-Aleoetische tijd|Alaska-tijd|Atlantic-standaardtijd|Atlantic-standaardtijd|Braziliaanse standaardtijd|Argentijnse standaardtijd|Argentijnse standaardtijd|Argentijnse standaardtijd|\
    Argentijnse standaardtijd|Argentijnse standaardtijd|Argentijnse standaardtijd|Argentijnse standaardtijd|Atlantic-standaardtijd|Paraguayaanse tijd|Braziliaanse standaardtijd|Central-standaardtijd|Atlantic-standaardtijd|Braziliaanse standaardtijd|Central-standaardtijd|Atlantic-standaardtijd|Amazone-standaardtijd|Colombiaanse standaardtijd|\
    Mountain-tijd|Argentijnse standaardtijd|Mountain-tijd|Amazone-standaardtijd|Eastern-standaardtijd|Venezolaanse tijd|Argentijnse standaardtijd|Frans-Guyaanse tijd|Eastern-standaardtijd|Central-tijd|Central-standaardtijd|Mountain-tijd|Eastern-standaardtijd|Argentijnse standaardtijd|Central-standaardtijd|Chileense tijd|\
    Mountain-standaardtijd|Amazone-standaardtijd|Atlantic-standaardtijd|Greenwich Mean Time|Yukon-tijd|Mountain-standaardtijd|Mountain-tijd|Eastern-tijd|Atlantic-standaardtijd|Mountain-tijd|Acre-standaardtijd|Central-standaardtijd|Mountain-standaardtijd|Braziliaanse standaardtijd|Atlantic-tijd|West-Groenlandse tijd|Atlantic-tijd|Eastern-tijd|\
    Atlantic-standaardtijd|Atlantic-standaardtijd|Central-standaardtijd|Ecuadoraanse tijd|Guyaanse tijd|Atlantic-tijd|Cubaanse tijd|Mexicaanse Pacific-standaardtijd|Central-tijd|Eastern-tijd|Eastern-tijd|Central-tijd|Eastern-tijd|Eastern-tijd|Eastern-tijd|Eastern-tijd|Mountain-tijd|Eastern-tijd|Eastern-standaardtijd|Argentijnse standaardtijd|\
    Alaska-tijd|Eastern-tijd|Atlantic-standaardtijd|Boliviaanse tijd|Peruaanse standaardtijd|Pacific-tijd|Eastern-tijd|Atlantic-standaardtijd|Braziliaanse standaardtijd|Central-standaardtijd|Amazone-standaardtijd|Atlantic-standaardtijd|Atlantic-standaardtijd|Central-tijd|Mexicaanse Pacific-standaardtijd|Argentijnse standaardtijd|Central-tijd|\
    Central-standaardtijd|Alaska-tijd|Central-standaardtijd|Saint Pierre en Miquelon-tijd|Atlantic-tijd|Central-standaardtijd|Uruguayaanse standaardtijd|Atlantic-standaardtijd|Eastern-tijd|Eastern-tijd|Alaska-tijd|Fernando de Noronha-standaardtijd|Central-tijd|Central-tijd|Central-tijd|Central-tijd|Eastern-standaardtijd|Surinaamse tijd|\
    Mountain-standaardtijd|Eastern-tijd|Atlantic-standaardtijd|Amazone-standaardtijd|Atlantic-standaardtijd|tijd in Punta Arenas|Central-tijd|Braziliaanse standaardtijd|Central-standaardtijd|Central-tijd|Acre-standaardtijd|Braziliaanse standaardtijd|Chileense tijd|Atlantic-standaardtijd|Braziliaanse standaardtijd|Oost-Groenlandse tijd|\
    Alaska-tijd|Atlantic-standaardtijd|Newfoundland-tijd|Atlantic-standaardtijd|Atlantic-standaardtijd|Atlantic-standaardtijd|Atlantic-standaardtijd|Central-standaardtijd|Central-standaardtijd|Atlantic-tijd|Pacific-tijd|Eastern-tijd|Atlantic-standaardtijd|Pacific-tijd|Yukon-tijd|Central-tijd|Alaska-tijd|West-Australische standaardtijd|\
    Davis-tijd|Dumont-d’Urville-tijd|Oost-Australische tijd|Mawson-tijd|Nieuw-Zeelandse tijd|tijd in Palmer|Rothera-tijd|Syowa-tijd|tijd in Troll|Vostok-tijd|Midden-Europese tijd|Arabische standaardtijd|Oost-Kazachse tijd|tijd in Jordanië|Petropavlovsk-Kamtsjatski-standaardtijd|West-Kazachse tijd|West-Kazachse tijd|Turkmeense standaardtijd|\
    West-Kazachse tijd|Arabische standaardtijd|Arabische standaardtijd|Azerbeidzjaanse standaardtijd|Indochinese tijd|Krasnojarsk-standaardtijd|Oost-Europese tijd|Kirgizische tijd|Bruneise tijd|Indiase tijd|Jakoetsk-standaardtijd|Indiase tijd|tijd in Syrië|Bengalese standaardtijd|Oost-Timorese tijd|Golf-standaardtijd|Tadzjiekse tijd|\
    Oost-Europese tijd|Oost-Europese tijd|Oost-Europese tijd|Hongkongse standaardtijd|Hovd-standaardtijd|Irkoetsk-standaardtijd|West-Indonesische tijd|Oost-Indonesische tijd|Israëlische tijd|Afghaanse tijd|Petropavlovsk-Kamtsjatski-standaardtijd|Pakistaanse standaardtijd|Nepalese tijd|Jakoetsk-standaardtijd|Krasnojarsk-standaardtijd|\
    Maleisische tijd|Maleisische tijd|Arabische standaardtijd|Chinese standaardtijd|Magadan-standaardtijd|Centraal-Indonesische tijd|Filipijnse standaardtijd|Golf-standaardtijd|Oost-Europese tijd|Krasnojarsk-standaardtijd|Krasnojarsk-standaardtijd|Omsk-standaardtijd|West-Kazachse tijd|Indochinese tijd|West-Indonesische tijd|\
    Koreaanse standaardtijd|Arabische standaardtijd|Oost-Kazachse tijd|West-Kazachse tijd|Myanmarese tijd|Arabische standaardtijd|Indochinese tijd|Magadan-standaardtijd|Oezbeekse standaardtijd|Koreaanse standaardtijd|Chinese standaardtijd|Singaporese standaardtijd|Magadan-standaardtijd|Taipei-standaardtijd|Oezbeekse standaardtijd|\
    Georgische standaardtijd|Iraanse standaardtijd|Bhutaanse tijd|Japanse standaardtijd|Krasnojarsk-standaardtijd|Ulaanbaatar-standaardtijd|tijd in Ürümqi|Vladivostok-standaardtijd|Indochinese tijd|Vladivostok-standaardtijd|Jakoetsk-standaardtijd|Jekaterinenburg-standaardtijd|Armeense standaardtijd|Azoren-tijd|Atlantic-tijd|\
    West-Europese tijd|Kaapverdische standaardtijd|West-Europese tijd|West-Europese tijd|Greenwich Mean Time|Zuid-Georgische tijd|Greenwich Mean Time|Falklandeilandse standaardtijd|Midden-Australische tijd|Oost-Australische standaardtijd|Midden-Australische tijd|Midden-Australische standaardtijd|Midden-Australische westelijke standaardtijd|\
    Oost-Australische tijd|Oost-Australische standaardtijd|Lord Howe-eilandse tijd|Oost-Australische tijd|West-Australische standaardtijd|Oost-Australische tijd|Midden-Europese tijd|Midden-Europese tijd|Samara-standaardtijd|Oost-Europese tijd|Midden-Europese tijd|Midden-Europese tijd|Midden-Europese tijd|Midden-Europese tijd|\
    Oost-Europese tijd|Midden-Europese tijd|Midden-Europese tijd|Oost-Europese tijd|Midden-Europese tijd|tijd in Ierland|Midden-Europese tijd|tijd in Guernsey|Oost-Europese tijd|tijd in Isle of Man|Turkse standaardtijd|tijd in Jersey|Oost-Europese standaardtijd|Oost-Europese tijd|Moskou-standaardtijd|West-Europese tijd|Midden-Europese tijd|\
    tijd in Verenigd Koninkrijk|Midden-Europese tijd|Midden-Europese tijd|Midden-Europese tijd|Oost-Europese tijd|Moskou-standaardtijd|Midden-Europese tijd|Moskou-standaardtijd|Midden-Europese tijd|Midden-Europese tijd|Midden-Europese tijd|Midden-Europese tijd|Oost-Europese tijd|Midden-Europese tijd|Samara-standaardtijd|Midden-Europese tijd|\
    Midden-Europese tijd|Samara-standaardtijd|Moskou-standaardtijd|Midden-Europese tijd|Oost-Europese tijd|Midden-Europese tijd|Oost-Europese tijd|Midden-Europese tijd|Samara-standaardtijd|Midden-Europese tijd|Midden-Europese tijd|Midden-Europese tijd|Oost-Europese tijd|Moskou-standaardtijd|Midden-Europese tijd|Midden-Europese tijd|\
    Midden-Europese tijd|Oost-Afrikaanse tijd|Indische Oceaan-tijd|Christmaseilandse tijd|Cocoseilandse tijd|Oost-Afrikaanse tijd|Franse zuidelijke en Antarctische tijd|Seychelse tijd|Maldivische tijd|Mauritiaanse standaardtijd|Oost-Afrikaanse tijd|Réunionse tijd|Apia-standaardtijd|Nieuw-Zeelandse tijd|tijd in Bougainville|Chatham-tijd|\
    Paaseilandse tijd|Vanuatuaanse standaardtijd|Phoenixeilandse tijd|Tokelau-eilandse tijd|Fijische standaardtijd|Tuvaluaanse tijd|Galapagoseilandse tijd|Gambiereilandse tijd|Salomonseilandse tijd|Chamorro-tijd|Hawaii-Aleoetische standaardtijd|Line-eilandse tijd|Kosraese tijd|Marshalleilandse tijd|Marshalleilandse tijd|\
    Marquesaseilandse tijd|Samoaanse standaardtijd|Nauruaanse tijd|Niuese tijd|Norfolkeilandse tijd|Nieuw-Caledonische standaardtijd|Samoaanse standaardtijd|Belause tijd|Pitcairneilandse tijd|Pohnpei-tijd|Papoea-Nieuw-Guineese tijd|Cookeilandse standaardtijd|Chamorro-tijd|Tahitiaanse tijd|Gilberteilandse tijd|Tongaanse standaardtijd|\
    Chuukse tijd|Wake-eilandse tijd|Wallis en Futunase tijd");

#[rustfmt::skip]
const NL_NAMES: NamesData = NamesData {
    regions: &NL_NAMES_REGIONS,
    languages: &NL_NAMES_LANGUAGES,
    currencies: &NL_NAMES_CURRENCIES,
    language_dialects: &NL_NAMES_LANGUAGE_DIALECTS,
    locale_pattern: "{0} ({1})",
    utc_name: "gecoördineerde wereldtijd",
    gmt_positive: "GMT+{hour}:{minute}",
    gmt_negative: "GMT-{hour}:{minute}",
    zones: &NL_NAMES_ZONES,
    gmt_zero: "GMT+00:00",
};

#[rustfmt::skip]
const NL_BASE: LocaleData = LocaleData { number: NL_NUMBER, date: NL_DATE, names: NL_NAMES };

#[rustfmt::skip]
pub(super) static NL: LocaleData = NL_BASE;

#[rustfmt::skip]
const NL_DATE_DATE_PATTERNS_1: [&str; 4] = ["d'/'MM'/'yyyy", "d' 'MMM' 'yyyy", "d' 'MMMM' 'yyyy", "EEEE' 'd' 'MMMM' 'yyyy"];

#[rustfmt::skip]
const NL_NL_BE_DATE: DateData = DateData {
    date_patterns: NL_DATE_DATE_PATTERNS_1,
    ..NL_DATE
};

#[rustfmt::skip]
pub(super) static NL_BE: LocaleData = LocaleData { date: NL_NL_BE_DATE, ..NL_BASE };
