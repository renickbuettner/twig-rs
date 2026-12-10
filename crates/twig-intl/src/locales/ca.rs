// Generated from ICU 78.3 (CLDR 48.0); do not edit.

use super::{
    CurrencyNames, CurrencySymbols, DateData, LanguageNames, LocaleData, LocaleNames, MonthNames, Names,
    NamesData, NumberData, RegionNames, WeekdayNames, ZoneNames,
};

#[rustfmt::skip]
static CA_NUMBER_CURRENCY_SYMBOLS: CurrencySymbols = CurrencySymbols::new(&[
    (7u16, "AU$"), (43u16, "€"), (46u16, "£"), (54u16, "HK$"),
    (60u16, "₪"), (61u16, "₹"), (67u16, "¥"), (73u16, "₩"),
    (102u16, "NZ$"), (132u16, "฿"), (139u16, "NT$"), (147u16, "₫"),
    (150u16, "FCFA"), (154u16, "F CFA"), (155u16, "CFPF"),
]);

#[rustfmt::skip]
const CA_NUMBER: NumberData = NumberData {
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
    currency_symbols: &CA_NUMBER_CURRENCY_SYMBOLS,
};

#[rustfmt::skip]
const CA_DATE_MONTHS_FORMAT_WIDE: MonthNames = MonthNames::new([
    "de gener", "de febrer", "de març", "d’abril",
    "de maig", "de juny", "de juliol", "d’agost",
    "de setembre", "d’octubre", "de novembre", "de desembre",
]);

#[rustfmt::skip]
const CA_DATE_MONTHS_FORMAT_ABBREVIATED: MonthNames = MonthNames::new([
    "de gen.", "de febr.", "de març", "d’abr.",
    "de maig", "de juny", "de jul.", "d’ag.",
    "de set.", "d’oct.", "de nov.", "de des.",
]);

#[rustfmt::skip]
const CA_DATE_MONTHS_STANDALONE_WIDE: MonthNames = MonthNames::new([
    "gener", "febrer", "març", "abril",
    "maig", "juny", "juliol", "agost",
    "setembre", "octubre", "novembre", "desembre",
]);

#[rustfmt::skip]
const CA_DATE_MONTHS_STANDALONE_ABBREVIATED: MonthNames = MonthNames::new([
    "gen.", "febr.", "març", "abr.",
    "maig", "juny", "jul.", "ag.",
    "set.", "oct.", "nov.", "des.",
]);

#[rustfmt::skip]
const CA_DATE_WEEKDAYS_WIDE: WeekdayNames = WeekdayNames::new([
    "diumenge", "dilluns", "dimarts", "dimecres",
    "dijous", "divendres", "dissabte",
]);

#[rustfmt::skip]
const CA_DATE_WEEKDAYS_ABBREVIATED: WeekdayNames = WeekdayNames::new([
    "dg.", "dl.", "dt.", "dc.",
    "dj.", "dv.", "ds.",
]);

#[rustfmt::skip]
const CA_DATE_DATE_PATTERNS: [&str; 4] = ["d'/'M'/'yy", "d' 'MMM' 'yyyy", "d' 'MMMM' del 'yyyy", "EEEE', 'd' 'MMMM' del 'yyyy"];

#[rustfmt::skip]
const CA_DATE_TIME_PATTERNS: [&str; 4] = ["H':'mm", "H':'mm':'ss", "H':'mm':'ss' 'z", "H':'mm':'ss' ('zzzz')'"];

#[rustfmt::skip]
const CA_DATE_DATETIME_PATTERNS: [&str; 4] = ["{date} {time}", "{date}, {time}", "{date}, a les {time}", "{date}, a les {time}"];

#[rustfmt::skip]
const CA_DATE: DateData = DateData {
    months_format_wide: CA_DATE_MONTHS_FORMAT_WIDE,
    months_format_abbreviated: CA_DATE_MONTHS_FORMAT_ABBREVIATED,
    months_standalone_wide: CA_DATE_MONTHS_STANDALONE_WIDE,
    months_standalone_abbreviated: CA_DATE_MONTHS_STANDALONE_ABBREVIATED,
    weekdays_wide: CA_DATE_WEEKDAYS_WIDE,
    weekdays_abbreviated: CA_DATE_WEEKDAYS_ABBREVIATED,
    first_weekday: 1u8,
    am: "a. m.",
    pm: "p. m.",
    date_patterns: CA_DATE_DATE_PATTERNS,
    flexible_am: "a. m.",
    flexible_pm: "p. m.",
    time_patterns: CA_DATE_TIME_PATTERNS,
    datetime_patterns: CA_DATE_DATETIME_PATTERNS,
};

#[rustfmt::skip]
static CA_NAMES_REGIONS: RegionNames = Names::new("Andorra|Emirats Àrabs Units|Afganistan|Antigua i Barbuda|Anguilla|Albània|Armènia|Angola|Antàrtida|Argentina|Samoa Americana|Àustria|Austràlia|Aruba|Illes Åland|Azerbaidjan|Bòsnia i Hercegovina|Barbados|Bangladesh|Bèlgica|Burkina Faso|Bulgària|Bahrain|Burundi|Benín|Saint-Barthélemy|Bermudes|Brunei|Bolívia|Carib Neerlandès|Brasil|Bahames|\
    Bhutan|Illa Bouvet|Botswana|Belarús|Belize|Canadà|Illes Cocos (Keeling)|Congo - Kinshasa|República Centreafricana|Congo - Brazzaville|Suïssa|Côte d’Ivoire|Illes Cook|Xile|Camerun|Xina|Colòmbia|Costa Rica|Cuba|Cap Verd|Curaçao|Illa Christmas|Xipre|Txèquia|Alemanya|Djibouti|Dinamarca|Dominica|República Dominicana|Algèria|Equador|Estònia|\
    Egipte|Sàhara Occidental|Eritrea|Espanya|Etiòpia|Finlàndia|Fiji|Illes Falkland|Micronèsia|Illes Fèroe|França|Gabon|Regne Unit|Grenada|Geòrgia|Guaiana Francesa|Guernsey|Ghana|Gibraltar|Groenlàndia|Gàmbia|Guinea|Guadalupe|Guinea Equatorial|Grècia|Illes Geòrgia del Sud i Sandwich del Sud|Guatemala|Guam|Guinea Bissau|Guyana|\
    Hong Kong (RAE Xina)|Illes Heard i McDonald|Hondures|Croàcia|Haití|Hongria|Indonèsia|Irlanda|Israel|Illa de Man|Índia|Territori Britànic de l’Oceà Índic|Iraq|Iran|Islàndia|Itàlia|Jersey|Jamaica|Jordània|Japó|Kenya|Kirguizstan|Cambodja|Kiribati|Comores|Saint Kitts i Nevis|Corea del Nord|Corea del Sud|Kuwait|Illes Caiman|Kazakhstan|Lao|\
    Líban|Saint Lucia|Liechtenstein|Sri Lanka|Libèria|Lesotho|Lituània|Luxemburg|Letònia|Líbia|Marroc|Mònaco|Moldàvia|Montenegro|Saint Martin|Madagascar|Illes Marshall|Macedònia del Nord|Mali|Myanmar (Birmània)|Mongòlia|Macau (RAE Xina)|Illes Marianes del Nord|Martinica|Mauritània|Montserrat|Malta|Maurici|Maldives|Malawi|Mèxic|Malàisia|\
    Moçambic|Namíbia|Nova Caledònia|Níger|Illa Norfolk|Nigèria|Nicaragua|Països Baixos|Noruega|Nepal|Nauru|Niue|Nova Zelanda|Oman|Panamà|Perú|Polinèsia Francesa|Papua Nova Guinea|Filipines|Pakistan|Polònia|Saint-Pierre-et-Miquelon|Illes Pitcairn|Puerto Rico|Territoris palestins|Portugal|Palau|Paraguai|Qatar|Illa de la Reunió|Romania|Sèrbia|\
    Rússia|Ruanda|Aràbia Saudí|Illes Salomó|Seychelles|Sudan|Suècia|Singapur|Santa Helena|Eslovènia|Svalbard i Jan Mayen|Eslovàquia|Sierra Leone|San Marino|Senegal|Somàlia|Surinam|Sudan del Sud|São Tomé i Príncipe|El Salvador|Sint Maarten|Síria|Eswatini|Illes Turks i Caicos|Txad|Terres Australs Antàrtiques Franceses|Togo|Tailàndia|\
    Tadjikistan|Tokelau|Timor-Leste|Turkmenistan|Tunísia|Tonga|Turquia|Trinidad i Tobago|Tuvalu|Taiwan|Tanzània|Ucraïna|Uganda|Illes Menors Allunyades dels Estats Units|Estats Units|Uruguai|Uzbekistan|Ciutat del Vaticà|Saint Vincent i les Grenadines|Veneçuela|Illes Verges Britàniques|Illes Verges dels Estats Units|Vietnam|Vanuatu|\
    Wallis i Futuna|Samoa|Iemen|Mayotte|Sud-àfrica|Zàmbia|Zimbàbue");

#[rustfmt::skip]
static CA_NAMES_LANGUAGES: LanguageNames = Names::new("àfar|abkhaz|avèstic|afrikaans|àkan|amhàric|aragonès|àrab|assamès|àvar|aimara|azerbaidjanès|baixkir|belarús|búlgar|bhojpuri|bislama|bambara|bengalí|tibetà|bretó|bosnià|català|txetxè|chamorro|cors|cree|txec|eslau eclesiàstic|txuvaix|gal·lès|danès|alemany|divehi|dzongka|ewe|grec|anglès|esperanto|espanyol|estonià|basc|persa|ful|finès|fijià|\
    feroès|francès|frisó occidental|irlandès|gaèlic escocès|gallec|guaraní|gujarati|manx|haussa|hebreu|hindi|hiri motu|croat|crioll d’Haití|hongarès|armeni|herero|interlingua|indonesi|interlingue|igbo|yi sichuan|inupiak|indonesi|ido|islandès|italià|inuktitut|hebreu|japonès|ídix|javanès|javanès|georgià|kongo|kikuiu|kuanyama|kazakh|groenlandès|\
    khmer|kannada|coreà|kanuri|caixmiri|kurd|komi|còrnic|kirguís|llatí|luxemburguès|ganda|limburguès|lingala|laosià|lituà|luba katanga|letó|malgaix|marshallès|maori|macedoni|malaiàlam|mongol|romanès|marathi|malai|maltès|birmà|nauruà|noruec bokmål|ndebele septentrional|nepalès|ndonga|neerlandès|noruec nynorsk|noruec|ndebele meridional|navaho|\
    nyanja|occità|ojibwa|oromo|oriya|osseta|panjabi|pali|polonès|paixtu|portuguès|quítxua|retoromànic|rundi|romanès|rus|ruandès|sànscrit|sard|sindi|sami septentrional|sango|serbi (llatí)|singalès|eslovac|eslovè|samoà|shona|somali|albanès|serbi|swazi|sotho meridional|sondanès|suec|suahili|tàmil|telugu|tadjik|tai|tigrinya|turcman|filipí|\
    setswana|tongalès|turc|tsonga|tàtar|àkan|tahitià|uigur|ucraïnès|urdú|uzbek|venda|vietnamita|volapük|való|wòlof|xosa|ídix|ioruba|zhuang|xinès|zulu");

#[rustfmt::skip]
static CA_NAMES_CURRENCIES: CurrencyNames = Names::new("dírham dels Emirats Àrabs Units|afgani afganès|lek|dram|florí de les Antilles Neerlandeses|kwanza angolès|peso argentí|dòlar australià|florí d’Aruba|manat azerbaidjanès|marc convertible de Bòsnia i Hercegovina|dòlar de Barbados|taka|lev|dinar de Bahrain|franc de Burundi|dòlar de les Bermudes|dòlar de Brunei|bolivià|real brasiler|\
    dòlar de les Bahames|ngultrum de Bhutan|pula de Botswana|ruble belarús|dòlar de Belize|dòlar canadenc|franc congolès|franc suís|peso xilè|iuan|peso colombià|colon costa-riqueny|peso convertible cubà|peso cubà|escut de Cap Verd|corona txeca|franc de Djibouti|corona danesa|peso dominicà|dinar algerià|lliura egípcia|nakfa eritreu|birr etíop|\
    euro|dòlar fijià|lliura de les illes Malvines|lliura esterlina|lari|cedi ghanès|lliura de Gibraltar|dalasi gambià|franc guineà|quetzal|dòlar de Guyana|dòlar de Hong Kong|lempira|kuna|gourde|fòrint|rupia indonèsia|nou xéquel israelià|rupia índia|dinar iraquià|rial iranià|corona islandesa|dòlar jamaicà|dinar jordà|ien|xíling kenyà|\
    som kirguís|riel cambodjà|franc de les Comores|won nord-coreà|won sud-coreà|dinar kuwaitià|dòlar de les illes Caiman|tenge|kip laosià|lliura libanesa|rupia de Sri Lanka|dòlar liberià|loti|dinar libi|dírham marroquí|leu moldau|ariary malgaix|dinar macedoni|kyat de Myanmar|tögrög mongol|pataca de Macau|ouguiya maurità|rupia mauriciana|\
    rupia de les Maldives|kwacha malawià|peso mexicà|ringgit|metical moçambiquès|dòlar namibià|naira nigerià|córdoba nicaragüenc|corona noruega|rupia nepalesa|dòlar neozelandès|rial omanita|balboa|sol|kina|peso filipí|rupia pakistanesa|zloty|guaraní|rial de Qatar|leu romanès|dinar serbi|ruble|franc de Ruanda|rial saudita|\
    dòlar de les illes Salomó|rupia de les Seychelles|lliura sudanesa|corona sueca|dòlar de Singapur|lliura de Santa Helena|leone de Sierra Leone|leone de Sierra Leone (1964—2022)|xíling somali|dòlar de Surinam|lliura del Sudan del Sud|dobra de São Tomé i Príncipe|colon salvadorenc|lliura siriana|lilangeni swazi|baht|somoni tadjik|\
    manat turcman|dinar tunisià|pa‘anga tongà|lira turca|dòlar de Trinitat i Tobago|nou dòlar de Taiwan|xíling tanzà|hrívnia|xíling ugandès|dòlar dels Estats Units|peso uruguaià|som uzbek|bolívar veneçolà|dong vietnamita|vatu de Vanuatu|tala samoà|franc CFA BEAC|dòlar del Carib Oriental|florí de les Antilles|drets especials de gir|\
    franc CFA BCEAO|franc CFP|XSU|rial iemenita|rand sud-africà|kwacha zambià|or de Zimbàbue|dòlar zimbabuès (2009)");

#[rustfmt::skip]
static CA_NAMES_LANGUAGE_DIALECTS: LocaleNames = Names::new("búlgar (Bulgària)|català (Espanya)|txec (Txèquia)|danès (Dinamarca)|alemany austríac|alemany estàndard suís|alemany (Alemanya)|grec (Grècia)|anglès britànic|anglès americà|espanyol europeu|espanyol de Mèxic|espanyol (Estats Units)|estonià (Estònia)|finès (Finlàndia)|francès (Bèlgica)|francès canadenc|francès suís|francès (França)|\
    irlandès (Irlanda)|croat (Croàcia)|hongarès (Hongria)|islandès (Islàndia)|italià (Suïssa)|italià (Itàlia)|japonès (Japó)|lituà (Lituània)|letó (Letònia)|maltès (Malta)|noruec bokmål (Noruega)|flamenc|neerlandès (Països Baixos)|polonès (Polònia)|portuguès del Brasil|portuguès de Portugal|romanès (Romania)|rus (Rússia)|eslovac (Eslovàquia)|\
    eslovè (Eslovènia)|serbi (ciríl·lic, Sèrbia)|serbi (llatí)|suec (Suècia)|turc (Turquia)|ucraïnès (Ucraïna)|xinès (Hong Kong [RAE Xina])|xinès simplificat|xinès (simplificat, Xina)|xinès tradicional|xinès (tradicional, Hong Kong [RAE Xina])|xinès (tradicional, Macau [RAE Xina])|xinès (tradicional, Taiwan)|xinès (Macau [RAE Xina])|\
    xinès (Taiwan)");

#[rustfmt::skip]
static CA_NAMES_ZONES: ZoneNames = Names::new("Hora del meridià de Greenwich|Hora del meridià de Greenwich|Hora de l’Àfrica oriental|Hora estàndard d’Europa central|Hora de l’Àfrica oriental|Hora del meridià de Greenwich|Hora de l’Àfrica occidental|Hora del meridià de Greenwich|Hora del meridià de Greenwich|Hora de l’Àfrica central|Hora de l’Àfrica occidental|Hora de l’Àfrica central|\
    Hora d’Europa oriental|Hora de: Marroc|Hora d’Europa central|Hora del meridià de Greenwich|Hora del meridià de Greenwich|Hora de l’Àfrica oriental|Hora de l’Àfrica oriental|Hora de l’Àfrica occidental|Hora de: Sàhara Occidental|Hora del meridià de Greenwich|Hora de l’Àfrica central|Hora de l’Àfrica central|\
    Hora estàndard de l’Àfrica meridional|Hora de l’Àfrica central|Hora de l’Àfrica oriental|Hora de l’Àfrica central|Hora de l’Àfrica central|Hora de l’Àfrica occidental|Hora de l’Àfrica occidental|Hora de l’Àfrica occidental|Hora del meridià de Greenwich|Hora de l’Àfrica occidental|Hora de l’Àfrica central|Hora de l’Àfrica central|\
    Hora de l’Àfrica occidental|Hora de l’Àfrica central|Hora estàndard de l’Àfrica meridional|Hora estàndard de l’Àfrica meridional|Hora de l’Àfrica oriental|Hora del meridià de Greenwich|Hora de l’Àfrica oriental|Hora de l’Àfrica occidental|Hora de l’Àfrica occidental|Hora del meridià de Greenwich|Hora del meridià de Greenwich|\
    Hora de l’Àfrica occidental|Hora del meridià de Greenwich|Hora estàndard d’Europa oriental|Hora estàndard d’Europa central|Hora de l’Àfrica central|Hora de Hawaii-Aleutianes|Hora d’Alaska|Hora estàndard de l’Atlàntic|Hora estàndard de l’Atlàntic|Hora estàndard de Brasília|Hora estàndard de l’Argentina|Hora estàndard de l’Argentina|\
    Hora estàndard de l’Argentina|Hora estàndard de l’Argentina|Hora estàndard de l’Argentina|Hora estàndard de l’Argentina|Hora estàndard de l’Argentina|Hora estàndard de l’Atlàntic|Hora del Paraguai|Hora estàndard de Brasília|Hora estàndard central d’Amèrica del Nord|Hora estàndard de l’Atlàntic|Hora estàndard de Brasília|\
    Hora estàndard central d’Amèrica del Nord|Hora estàndard de l’Atlàntic|Hora estàndard de l’Amazones|Hora estàndard de Colòmbia|Hora de muntanya d’Amèrica del Nord|Hora estàndard de l’Argentina|Hora de muntanya d’Amèrica del Nord|Hora estàndard de l’Amazones|Hora estàndard oriental d’Amèrica del Nord|Hora de Veneçuela|\
    Hora estàndard de l’Argentina|Hora de la Guaiana Francesa|Hora estàndard oriental d’Amèrica del Nord|Hora central d’Amèrica del Nord|Hora estàndard central d’Amèrica del Nord|Hora de muntanya d’Amèrica del Nord|Hora estàndard oriental d’Amèrica del Nord|Hora estàndard de l’Argentina|Hora estàndard central d’Amèrica del Nord|Hora de Xile|\
    Hora estàndard de muntanya d’Amèrica del Nord|Hora estàndard de l’Amazones|Hora estàndard de l’Atlàntic|Hora del meridià de Greenwich|Hora de Yukon|Hora estàndard de muntanya d’Amèrica del Nord|Hora de muntanya d’Amèrica del Nord|Hora oriental d’Amèrica del Nord|Hora estàndard de l’Atlàntic|Hora de muntanya d’Amèrica del Nord|\
    Hora de: Eirunepé|Hora estàndard central d’Amèrica del Nord|Hora estàndard de muntanya d’Amèrica del Nord|Hora estàndard de Brasília|Hora de l’Atlàntic|Hora de l’Oest de Groenlàndia|Hora de l’Atlàntic|Hora oriental d’Amèrica del Nord|Hora estàndard de l’Atlàntic|Hora estàndard de l’Atlàntic|Hora estàndard central d’Amèrica del Nord|\
    Hora de l’Equador|Hora de Guyana|Hora de l’Atlàntic|Hora de Cuba|Hora estàndard del Pacífic de Mèxic|Hora central d’Amèrica del Nord|Hora oriental d’Amèrica del Nord|Hora oriental d’Amèrica del Nord|Hora central d’Amèrica del Nord|Hora oriental d’Amèrica del Nord|Hora oriental d’Amèrica del Nord|Hora oriental d’Amèrica del Nord|\
    Hora oriental d’Amèrica del Nord|Hora de muntanya d’Amèrica del Nord|Hora oriental d’Amèrica del Nord|Hora estàndard oriental d’Amèrica del Nord|Hora estàndard de l’Argentina|Hora d’Alaska|Hora oriental d’Amèrica del Nord|Hora estàndard de l’Atlàntic|Hora de Bolívia|Hora estàndard del Perú|Hora del Pacífic d’Amèrica del Nord|\
    Hora oriental d’Amèrica del Nord|Hora estàndard de l’Atlàntic|Hora estàndard de Brasília|Hora estàndard central d’Amèrica del Nord|Hora estàndard de l’Amazones|Hora estàndard de l’Atlàntic|Hora estàndard de l’Atlàntic|Hora central d’Amèrica del Nord|Hora estàndard del Pacífic de Mèxic|Hora estàndard de l’Argentina|\
    Hora central d’Amèrica del Nord|Hora estàndard central d’Amèrica del Nord|Hora d’Alaska|Hora estàndard central d’Amèrica del Nord|Hora de Saint-Pierre-et-Miquelon|Hora de l’Atlàntic|Hora estàndard central d’Amèrica del Nord|Hora estàndard de l’Uruguai|Hora estàndard de l’Atlàntic|Hora oriental d’Amèrica del Nord|\
    Hora oriental d’Amèrica del Nord|Hora d’Alaska|Hora estàndard de Fernando de Noronha|Hora central d’Amèrica del Nord|Hora central d’Amèrica del Nord|Hora central d’Amèrica del Nord|Hora central d’Amèrica del Nord|Hora estàndard oriental d’Amèrica del Nord|Hora de Surinam|Hora estàndard de muntanya d’Amèrica del Nord|\
    Hora oriental d’Amèrica del Nord|Hora estàndard de l’Atlàntic|Hora estàndard de l’Amazones|Hora estàndard de l’Atlàntic|Hora de: Punta Arenas|Hora central d’Amèrica del Nord|Hora estàndard de Brasília|Hora estàndard central d’Amèrica del Nord|Hora central d’Amèrica del Nord|Hora de: Rio Branco|Hora estàndard de Brasília|Hora de Xile|\
    Hora estàndard de l’Atlàntic|Hora estàndard de Brasília|Hora de l’Est de Groenlàndia|Hora d’Alaska|Hora estàndard de l’Atlàntic|Hora de Terranova|Hora estàndard de l’Atlàntic|Hora estàndard de l’Atlàntic|Hora estàndard de l’Atlàntic|Hora estàndard de l’Atlàntic|Hora estàndard central d’Amèrica del Nord|\
    Hora estàndard central d’Amèrica del Nord|Hora de l’Atlàntic|Hora del Pacífic d’Amèrica del Nord|Hora oriental d’Amèrica del Nord|Hora estàndard de l’Atlàntic|Hora del Pacífic d’Amèrica del Nord|Hora de Yukon|Hora central d’Amèrica del Nord|Hora d’Alaska|Hora estàndard d’Austràlia occidental|Hora de Davis|Hora de Dumont d’Urville|\
    Hora d’Austràlia oriental|Hora de Mawson|Hora de Nova Zelanda|Hora de: Palmer|Hora de Rothera|Hora de Syowa|Hora de: Troll|Hora de Vostok|Hora d’Europa central|Hora estàndard àrab|Hora de l’est del Kazakhstan|Hora de: Jordània|Hora estàndard de Petropavlovsk de Kamtxatka|Hora de l’oest del Kazakhstan|Hora de l’oest del Kazakhstan|\
    Hora estàndard del Turkmenistan|Hora de l’oest del Kazakhstan|Hora estàndard àrab|Hora estàndard àrab|Hora estàndard de l’Azerbaidjan|Hora de l’Indoxina|Hora estàndard de Krasnoiarsk|Hora d’Europa oriental|Hora del Kirguizstan|Hora de Brunei Darussalam|Hora de l’Índia|Hora estàndard de Iakutsk|Hora de l’Índia|Hora de: Síria|\
    Hora estàndard de Bangladesh|Hora de Timor Oriental|Hora estàndard del Golf|Hora del Tadjikistan|Hora d’Europa oriental|Hora d’Europa oriental|Hora d’Europa oriental|Hora estàndard de Hong Kong|Hora estàndard de Khovd|Hora estàndard d’Irkutsk|Hora de l’oest d’Indonèsia|Hora de l’est d’Indonèsia|Hora d’Israel|Hora de l’Afganistan|\
    Hora estàndard de Petropavlovsk de Kamtxatka|Hora estàndard del Pakistan|Hora del Nepal|Hora estàndard de Iakutsk|Hora estàndard de Krasnoiarsk|Hora de Malàisia|Hora de Malàisia|Hora estàndard àrab|Hora estàndard de la Xina|Hora estàndard de Magadan|Hora central d’Indonèsia|Hora estàndard de les Filipines|Hora estàndard del Golf|\
    Hora d’Europa oriental|Hora estàndard de Krasnoiarsk|Hora estàndard de Krasnoiarsk|Hora estàndard d’Omsk|Hora de l’oest del Kazakhstan|Hora de l’Indoxina|Hora de l’oest d’Indonèsia|Hora estàndard de Corea|Hora estàndard àrab|Hora de l’est del Kazakhstan|Hora de l’oest del Kazakhstan|Hora de Myanmar|Hora estàndard àrab|Hora de l’Indoxina|\
    Hora estàndard de Magadan|Hora estàndard de l’Uzbekistan|Hora estàndard de Corea|Hora estàndard de la Xina|Hora de Singapur|Hora estàndard de Magadan|Hora estàndard de Taipei|Hora estàndard de l’Uzbekistan|Hora estàndard de Geòrgia|Hora estàndard de l’Iran|Hora de Bhutan|Hora estàndard del Japó|Hora estàndard de Krasnoiarsk|\
    Hora estàndard d’Ulaanbaatar|Hora de: Ürümchi|Hora estàndard de Vladivostok|Hora de l’Indoxina|Hora estàndard de Vladivostok|Hora estàndard de Iakutsk|Hora estàndard de Iekaterinburg|Hora estàndard d’Armènia|Hora de les Açores|Hora de l’Atlàntic|Hora d’Europa occidental|Hora estàndard de Cap Verd|Hora d’Europa occidental|\
    Hora d’Europa occidental|Hora del meridià de Greenwich|Hora de Geòrgia del Sud|Hora del meridià de Greenwich|Hora estàndard de les illes Falkland|Hora d’Austràlia central|Hora estàndard d’Austràlia oriental|Hora d’Austràlia central|Hora estàndard d’Austràlia central|Hora estàndard d’Austràlia centre-occidental|Hora d’Austràlia oriental|\
    Hora estàndard d’Austràlia oriental|Hora de Lord Howe|Hora d’Austràlia oriental|Hora estàndard d’Austràlia occidental|Hora d’Austràlia oriental|Hora d’Europa central|Hora d’Europa central|Hora estàndard de Samara|Hora d’Europa oriental|Hora d’Europa central|Hora d’Europa central|Hora d’Europa central|Hora d’Europa central|\
    Hora d’Europa oriental|Hora d’Europa central|Hora d’Europa central|Hora d’Europa oriental|Hora d’Europa central|Hora de: Irlanda|Hora d’Europa central|Hora de: Guernsey|Hora d’Europa oriental|Hora de: Illa de Man|Hora estàndard de Turquia|Hora de: Jersey|Hora estàndard d’Europa oriental|Hora d’Europa oriental|Hora estàndard de Moscou|\
    Hora d’Europa occidental|Hora d’Europa central|Hora de: Regne Unit|Hora d’Europa central|Hora d’Europa central|Hora d’Europa central|Hora d’Europa oriental|Hora estàndard de Moscou|Hora d’Europa central|Hora estàndard de Moscou|Hora d’Europa central|Hora d’Europa central|Hora d’Europa central|Hora d’Europa central|Hora d’Europa oriental|\
    Hora d’Europa central|Hora estàndard de Samara|Hora d’Europa central|Hora d’Europa central|Hora estàndard de Samara|Hora estàndard de Moscou|Hora d’Europa central|Hora d’Europa oriental|Hora d’Europa central|Hora d’Europa oriental|Hora d’Europa central|Hora estàndard de Samara|Hora d’Europa central|Hora d’Europa central|\
    Hora d’Europa central|Hora d’Europa oriental|Hora estàndard de Moscou|Hora d’Europa central|Hora d’Europa central|Hora d’Europa central|Hora de l’Àfrica oriental|Hora de l’oceà Índic|Hora de Kiritimati|Hora de les illes Cocos|Hora de l’Àfrica oriental|Hora d’Antàrtida i de les Terres Australs Antàrtiques Franceses|Hora de les Seychelles|\
    Hora de les Maldives|Hora estàndard de Maurici|Hora de l’Àfrica oriental|Hora de Reunió|Hora estàndard d’Apia|Hora de Nova Zelanda|Hora de: Bougainville|Hora de Chatham|Hora de l’illa de Pasqua|Hora estàndard de Vanatu|Hora de les illes Phoenix|Hora de Tokelau|Hora estàndard de Fiji|Hora de Tuvalu|Hora de Galápagos|Hora de Gambier|\
    Hora de les illes Salomó|Hora estàndard de Chamorro|Hora estàndard de Hawaii-Aleutianes|Hora de les illes Line|Hora de Kosrae|Hora de les illes Marshall|Hora de les illes Marshall|Hora de les Marqueses|Hora estàndard de Samoa|Hora de Nauru|Hora de Niue|Hora de l’illa Norfolk|Hora estàndard de Nova Caledònia|Hora estàndard de Samoa|\
    Hora de Palau|Hora de Pitcairn|Hora de Ponape|Hora de Papua Nova Guinea|Hora estàndard de les illes Cook|Hora estàndard de Chamorro|Hora de Tahití|Hora de les illes Gilbert|Hora estàndard de Tonga|Hora de Chuuk|Hora de les illes Wake|Hora de Wallis i Futuna");

#[rustfmt::skip]
const CA_NAMES: NamesData = NamesData {
    regions: &CA_NAMES_REGIONS,
    languages: &CA_NAMES_LANGUAGES,
    currencies: &CA_NAMES_CURRENCIES,
    language_dialects: &CA_NAMES_LANGUAGE_DIALECTS,
    locale_pattern: "{0} ({1})",
    utc_name: "Temps universal coordinat",
    gmt_positive: "GMT+{hour}:{minute}",
    gmt_negative: "GMT-{hour}:{minute}",
    zones: &CA_NAMES_ZONES,
    gmt_zero: "GMT+00:00",
};

#[rustfmt::skip]
const CA_BASE: LocaleData = LocaleData { number: CA_NUMBER, date: CA_DATE, names: CA_NAMES };

#[rustfmt::skip]
pub(super) static CA: LocaleData = CA_BASE;
