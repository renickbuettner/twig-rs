// Generated from ICU 78.3 (CLDR 48.0); do not edit.

use super::{
    CurrencyNames, CurrencySymbols, DateData, LanguageNames, LocaleData, LocaleNames, MonthNames, Names,
    NamesData, NumberData, RegionNames, WeekdayNames, ZoneNames,
};

#[rustfmt::skip]
static ES_NUMBER_CURRENCY_SYMBOLS: CurrencySymbols = CurrencySymbols::new(&[
    (43u16, "€"), (132u16, "฿"), (143u16, "US$"), (147u16, "₫"),
    (152u16, "Cg."), (155u16, "CFPF"),
]);

#[rustfmt::skip]
const ES_NUMBER: NumberData = NumberData {
    decimal: ',',
    grouping: '.',
    minus: "-",
    infinity: "∞",
    nan: "NaN",
    percent_sign: "%",
    min_grouping_digits: 2u8,
    currency_decimal: ',',
    currency_grouping: '.',
    percent_positive: "{number} {percent}",
    percent_negative: "{minus}{number} {percent}",
    currency_positive: "{number} {currency}",
    currency_negative: "{minus}{number} {currency}",
    currency_symbols: &ES_NUMBER_CURRENCY_SYMBOLS,
};

#[rustfmt::skip]
const ES_DATE_MONTHS_FORMAT_WIDE: MonthNames = MonthNames::new([
    "enero", "febrero", "marzo", "abril",
    "mayo", "junio", "julio", "agosto",
    "septiembre", "octubre", "noviembre", "diciembre",
]);

#[rustfmt::skip]
const ES_DATE_MONTHS_FORMAT_ABBREVIATED: MonthNames = MonthNames::new([
    "ene", "feb", "mar", "abr",
    "may", "jun", "jul", "ago",
    "sept", "oct", "nov", "dic",
]);

#[rustfmt::skip]
const ES_DATE_WEEKDAYS_WIDE: WeekdayNames = WeekdayNames::new([
    "domingo", "lunes", "martes", "miércoles",
    "jueves", "viernes", "sábado",
]);

#[rustfmt::skip]
const ES_DATE_WEEKDAYS_ABBREVIATED: WeekdayNames = WeekdayNames::new([
    "dom", "lun", "mar", "mié",
    "jue", "vie", "sáb",
]);

#[rustfmt::skip]
const ES_DATE_DATE_PATTERNS: [&str; 4] = ["d'/'M'/'yy", "d' 'MMM' 'yyyy", "d' de 'MMMM' de 'yyyy", "EEEE', 'd' de 'MMMM' de 'yyyy"];

#[rustfmt::skip]
const ES_DATE_TIME_PATTERNS: [&str; 4] = ["H':'mm", "H':'mm':'ss", "H':'mm':'ss' 'z", "H':'mm':'ss' ('zzzz')'"];

#[rustfmt::skip]
const ES_DATE_DATETIME_PATTERNS: [&str; 4] = ["{date}, {time}", "{date}, {time}", "{date} a las {time}", "{date}, {time}"];

#[rustfmt::skip]
const ES_DATE: DateData = DateData {
    months_format_wide: ES_DATE_MONTHS_FORMAT_WIDE,
    months_format_abbreviated: ES_DATE_MONTHS_FORMAT_ABBREVIATED,
    months_standalone_wide: ES_DATE_MONTHS_FORMAT_WIDE,
    months_standalone_abbreviated: ES_DATE_MONTHS_FORMAT_ABBREVIATED,
    weekdays_wide: ES_DATE_WEEKDAYS_WIDE,
    weekdays_abbreviated: ES_DATE_WEEKDAYS_ABBREVIATED,
    first_weekday: 1u8,
    am: "a. m.",
    pm: "p. m.",
    date_patterns: ES_DATE_DATE_PATTERNS,
    flexible_am: "a. m.",
    flexible_pm: "p. m.",
    time_patterns: ES_DATE_TIME_PATTERNS,
    datetime_patterns: ES_DATE_DATETIME_PATTERNS,
};

#[rustfmt::skip]
static ES_NAMES_REGIONS: RegionNames = Names::new("Andorra|Emiratos Árabes Unidos|Afganistán|Antigua y Barbuda|Anguila|Albania|Armenia|Angola|Antártida|Argentina|Samoa Americana|Austria|Australia|Aruba|Islas Aland|Azerbaiyán|Bosnia y Herzegovina|Barbados|Bangladés|Bélgica|Burkina Faso|Bulgaria|Baréin|Burundi|Benín|San Bartolomé|Bermudas|Brunéi|Bolivia|Caribe neerlandés|Brasil|Bahamas|\
    Bután|Isla Bouvet|Botsuana|Bielorrusia|Belice|Canadá|Islas Cocos|República Democrática del Congo|República Centroafricana|Congo|Suiza|Côte d’Ivoire|Islas Cook|Chile|Camerún|China|Colombia|Costa Rica|Cuba|Cabo Verde|Curazao|Isla de Navidad|Chipre|Chequia|Alemania|Yibuti|Dinamarca|Dominica|República Dominicana|Argelia|Ecuador|Estonia|\
    Egipto|Sáhara Occidental|Eritrea|España|Etiopía|Finlandia|Fiyi|Islas Malvinas|Micronesia|Islas Feroe|Francia|Gabón|Reino Unido|Granada|Georgia|Guayana Francesa|Guernesey|Ghana|Gibraltar|Groenlandia|Gambia|Guinea|Guadalupe|Guinea Ecuatorial|Grecia|Islas Georgia del Sur y Sandwich del Sur|Guatemala|Guam|Guinea-Bisáu|Guyana|\
    RAE de Hong Kong (China)|Islas Heard y McDonald|Honduras|Croacia|Haití|Hungría|Indonesia|Irlanda|Israel|Isla de Man|India|Territorio Británico del Océano Índico|Irak|Irán|Islandia|Italia|Jersey|Jamaica|Jordania|Japón|Kenia|Kirguistán|Camboya|Kiribati|Comoras|San Cristóbal y Nieves|Corea del Norte|Corea del Sur|Kuwait|Islas Caimán|\
    Kazajistán|Laos|Líbano|Santa Lucía|Liechtenstein|Sri Lanka|Liberia|Lesoto|Lituania|Luxemburgo|Letonia|Libia|Marruecos|Mónaco|Moldavia|Montenegro|San Martín|Madagascar|Islas Marshall|Macedonia del Norte|Mali|Myanmar (Birmania)|Mongolia|RAE de Macao (China)|Islas Marianas del Norte|Martinica|Mauritania|Montserrat|Malta|Mauricio|Maldivas|\
    Malaui|México|Malasia|Mozambique|Namibia|Nueva Caledonia|Níger|Isla Norfolk|Nigeria|Nicaragua|Países Bajos|Noruega|Nepal|Nauru|Niue|Nueva Zelanda|Omán|Panamá|Perú|Polinesia Francesa|Papúa Nueva Guinea|Filipinas|Pakistán|Polonia|San Pedro y Miquelón|Islas Pitcairn|Puerto Rico|Territorios Palestinos|Portugal|Palaos|Paraguay|Catar|Reunión|\
    Rumanía|Serbia|Rusia|Ruanda|Arabia Saudí|Islas Salomón|Seychelles|Sudán|Suecia|Singapur|Santa Elena|Eslovenia|Svalbard y Jan Mayen|Eslovaquia|Sierra Leona|San Marino|Senegal|Somalia|Surinam|Sudán del Sur|Santo Tomé y Príncipe|El Salvador|Sint Maarten|Siria|Esuatini|Islas Turcas y Caicos|Chad|Territorios Australes Franceses|Togo|Tailandia|\
    Tayikistán|Tokelau|Timor-Leste|Turkmenistán|Túnez|Tonga|Turquía|Trinidad y Tobago|Tuvalu|Taiwán|Tanzania|Ucrania|Uganda|Islas menores alejadas de EE. UU.|Estados Unidos|Uruguay|Uzbekistán|Ciudad del Vaticano|San Vicente y las Granadinas|Venezuela|Islas Vírgenes Británicas|Islas Vírgenes de EE. UU.|Vietnam|Vanuatu|Wallis y Futuna|Samoa|\
    Yemen|Mayotte|Sudáfrica|Zambia|Zimbabue");

#[rustfmt::skip]
static ES_NAMES_LANGUAGES: LanguageNames = Names::new("afar|abjasio|avéstico|afrikáans|akan|amárico|aragonés|árabe|asamés|avar|aimara|azerbaiyano|baskir|bielorruso|búlgaro|bhoyapurí|bislama|bambara|bengalí|tibetano|bretón|bosnio|catalán|checheno|chamorro|corso|cree|checo|eslavo eclesiástico|chuvasio|galés|danés|alemán|divehi|dzongkha|ewé|griego|inglés|esperanto|español|estonio|euskera|persa|\
    fula|finés|fiyiano|feroés|francés|frisón occidental|irlandés|gaélico escocés|gallego|guaraní|guyaratí|manés|hausa|hebreo|hindi|hiri motu|croata|criollo haitiano|húngaro|armenio|herero|interlingua|indonesio|interlingue|igbo|yi de Sichuán|inupiaq|indonesio|ido|islandés|italiano|inuktitut|hebreo|japonés|yidis|javanés|javanés|georgiano|kongo|\
    kikuyu|kuanyama|kazajo|groenlandés|jemer|canarés|coreano|kanuri|cachemir|kurdo|komi|córnico|kirguís|latín|luxemburgués|ganda|limburgués|lingala|lao|lituano|luba-katanga|letón|malgache|marshalés|maorí|macedonio|malayálam|mongol|rumano|maratí|malayo|maltés|birmano|nauruano|noruego bokmal|ndebele septentrional|nepalí|ndonga|neerlandés|\
    noruego nynorsk|noruego|ndebele meridional|navajo|nyanja|occitano|ojibwa|oromo|oriya|osético|punyabí|pali|polaco|pastún|portugués|quechua|romanche|kirundi|rumano|ruso|kinyarwanda|sánscrito|sardo|sindi|sami septentrional|sango|serbio (latino)|cingalés|eslovaco|esloveno|samoano|shona|somalí|albanés|serbio|suazi|sotho meridional|sundanés|\
    sueco|suajili|tamil|telugu|tayiko|tailandés|tigriña|turcomano|filipino|setsuana|tongano|turco|tsonga|tártaro|akan|tahitiano|uigur|ucraniano|urdu|uzbeko|venda|vietnamita|volapük|valón|wólof|xhosa|yidis|yoruba|zhuang|chino|zulú");

#[rustfmt::skip]
static ES_NAMES_CURRENCIES: CurrencyNames = Names::new("dírham de los Emiratos Árabes Unidos|afgani afgano|lek albanés|dram armenio|florín antillano|kuanza angoleño|peso argentino|dólar australiano|florín arubeño|manat azerbaiyano|marco convertible de Bosnia y Herzegovina|dólar barbadense|taka bangladesí|leva búlgara|dinar bareiní|franco burundés|dólar bermudeño|dólar bruneano|boliviano|\
    real brasileño|dólar bahameño|gultrum butanés|pula botsuano|rublo bielorruso|dólar beliceño|dólar canadiense|franco congoleño|franco suizo|peso chileno|yuan renminbi|peso colombiano|colón costarricense|peso cubano convertible|peso cubano|escudo de Cabo Verde|corona checa|franco yibutiano|corona danesa|peso dominicano|dinar argelino|\
    libra egipcia|nakfa eritreo|bir etíope|euro|dólar fiyiano|libra malvinense|libra esterlina|lari georgiano|cedi ghanés|libra gibraltareña|dalasi gambiano|franco guineano|quetzal guatemalteco|dólar guyanés|dólar hongkonés|lempira hondureño|kuna croata|gurde haitiano|forinto húngaro|rupia indonesia|nuevo séquel israelí|rupia india|\
    dinar iraquí|rial iraní|corona islandesa|dólar jamaicano|dinar jordano|yen japonés|chelín keniano|som kirguís|riel camboyano|franco comorense|won norcoreano|won surcoreano|dinar kuwaití|dólar de las Islas Caimán|tengue kazajo|kip laosiano|libra libanesa|rupia esrilanquesa|dólar liberiano|loti lesotense|dinar libio|dírham marroquí|\
    leu moldavo|ariari malgache|dinar macedonio|kiat de Myanmar|tugrik mongol|pataca macaense|uguiya mauritano|rupia mauriciana|rufiya maldiva|kuacha malauí|peso mexicano|ringit malasio|metical mozambiqueño|dólar namibio|naira nigeriano|córdoba oro|corona noruega|rupia nepalí|dólar neozelandés|rial omaní|balboa panameño|sol peruano|kina papú|\
    peso filipino|rupia pakistaní|esloti polaco|guaraní paraguayo|rial catarí|leu rumano|dinar serbio|rublo ruso|franco ruandés|rial saudí|dólar salomonense|rupia seychellense|libra sudanesa|corona sueca|dólar singapurense|libra de Santa Elena|leona sierraleonesa|leona sierraleonesa (1964–2022)|chelín somalí|dólar surinamés|libra sursudanesa|\
    dobra santotomense|colón salvadoreño|libra siria|lilangeni esuatiní|bat tailandés|somoni tayiko|manat turcomano|dinar tunecino|paanga tongano|lira turca|dólar de Trinidad y Tobago|nuevo dólar taiwanés|chelín tanzano|grivna ucraniana|chelín ugandés|dólar estadounidense|peso uruguayo|sum uzbeko|bolívar venezolano|dong vietnamita|\
    vatu vanuatense|tala samoano|franco CFA de África Central|dólar del Caribe Oriental|florín caribeño|derechos especiales de giro|franco CFA de África Occidental|franco CFP|XSU|rial yemení|rand sudafricano|kuacha zambiano|oro zimbabuense|dólar zimbabuense");

#[rustfmt::skip]
static ES_NAMES_LANGUAGE_DIALECTS: LocaleNames = Names::new("búlgaro (Bulgaria)|catalán (España)|checo (Chequia)|danés (Dinamarca)|alemán austríaco|alto alemán suizo|alemán (Alemania)|griego (Grecia)|inglés británico|inglés estadounidense|español de España|español de México|español (Estados Unidos)|estonio (Estonia)|finés (Finlandia)|francés (Bélgica)|francés canadiense|francés suizo|\
    francés (Francia)|irlandés (Irlanda)|croata (Croacia)|húngaro (Hungría)|islandés (Islandia)|italiano (Suiza)|italiano (Italia)|japonés (Japón)|lituano (Lituania)|letón (Letonia)|maltés (Malta)|noruego bokmal (Noruega)|flamenco|neerlandés (Países Bajos)|polaco (Polonia)|portugués de Brasil|portugués de Portugal|rumano (Rumanía)|\
    ruso (Rusia)|eslovaco (Eslovaquia)|esloveno (Eslovenia)|serbio (cirílico, Serbia)|serbio (latino)|sueco (Suecia)|turco (Turquía)|ucraniano (Ucrania)|chino (RAE de Hong Kong [China])|chino simplificado|chino (simplificado, China)|chino tradicional|chino (tradicional, RAE de Hong Kong [China])|chino (tradicional, RAE de Macao [China])|\
    chino (tradicional, Taiwán)|chino (RAE de Macao [China])|chino (Taiwán)");

#[rustfmt::skip]
static ES_NAMES_ZONES: ZoneNames = Names::new("hora del meridiano de Greenwich|hora del meridiano de Greenwich|hora de África oriental|hora estándar de Europa central|hora de África oriental|hora del meridiano de Greenwich|hora de África occidental|hora del meridiano de Greenwich|hora del meridiano de Greenwich|hora de África central|hora de África occidental|hora de África central|\
    hora de Europa oriental|hora de Marruecos|hora de Europa central|hora del meridiano de Greenwich|hora del meridiano de Greenwich|hora de África oriental|hora de África oriental|hora de África occidental|hora de Sáhara Occidental|hora del meridiano de Greenwich|hora de África central|hora de África central|hora de Sudáfrica|\
    hora de África central|hora de África oriental|hora de África central|hora de África central|hora de África occidental|hora de África occidental|hora de África occidental|hora del meridiano de Greenwich|hora de África occidental|hora de África central|hora de África central|hora de África occidental|hora de África central|\
    hora de Sudáfrica|hora de Sudáfrica|hora de África oriental|hora del meridiano de Greenwich|hora de África oriental|hora de África occidental|hora de África occidental|hora del meridiano de Greenwich|hora del meridiano de Greenwich|hora de África occidental|hora del meridiano de Greenwich|hora estándar de Europa oriental|\
    hora estándar de Europa central|hora de África central|hora de Hawái-Aleutianas|hora de Alaska|hora estándar del Atlántico|hora estándar del Atlántico|hora estándar de Brasilia|hora estándar de Argentina|hora estándar de Argentina|hora estándar de Argentina|hora estándar de Argentina|hora estándar de Argentina|hora estándar de Argentina|\
    hora estándar de Argentina|hora estándar del Atlántico|hora de Paraguay|hora estándar de Brasilia|hora estándar central|hora estándar del Atlántico|hora estándar de Brasilia|hora estándar central|hora estándar del Atlántico|hora estándar del Amazonas|hora estándar de Colombia|hora de las Montañas Rocosas|hora estándar de Argentina|\
    hora de las Montañas Rocosas|hora estándar del Amazonas|hora estándar oriental|hora de Venezuela|hora estándar de Argentina|hora de la Guayana Francesa|hora estándar oriental|hora central|hora estándar central|hora de las Montañas Rocosas|hora estándar oriental|hora estándar de Argentina|hora estándar central|hora de Chile|\
    hora estándar de las Montañas Rocosas|hora estándar del Amazonas|hora estándar del Atlántico|hora del meridiano de Greenwich|hora de Yukón|hora estándar de las Montañas Rocosas|hora de las Montañas Rocosas|hora oriental|hora estándar del Atlántico|hora de las Montañas Rocosas|Hora estándar de Acre|hora estándar central|\
    hora estándar de las Montañas Rocosas|hora estándar de Brasilia|hora del Atlántico|hora de Groenlandia occidental|hora del Atlántico|hora oriental|hora estándar del Atlántico|hora estándar del Atlántico|hora estándar central|hora de Ecuador|hora de Guyana|hora del Atlántico|hora de Cuba|hora estándar del Pacífico de México|hora central|\
    hora oriental|hora oriental|hora central|hora oriental|hora oriental|hora oriental|hora oriental|hora de las Montañas Rocosas|hora oriental|hora estándar oriental|hora estándar de Argentina|hora de Alaska|hora oriental|hora estándar del Atlántico|hora de Bolivia|hora estándar de Perú|hora del Pacífico|hora oriental|\
    hora estándar del Atlántico|hora estándar de Brasilia|hora estándar central|hora estándar del Amazonas|hora estándar del Atlántico|hora estándar del Atlántico|hora central|hora estándar del Pacífico de México|hora estándar de Argentina|hora central|hora estándar central|hora de Alaska|hora estándar central|hora de San Pedro y Miquelón|\
    hora del Atlántico|hora estándar central|hora estándar de Uruguay|hora estándar del Atlántico|hora oriental|hora oriental|hora de Alaska|hora estándar de Fernando de Noronha|hora central|hora central|hora central|hora central|hora estándar oriental|hora de Surinam|hora estándar de las Montañas Rocosas|hora oriental|\
    hora estándar del Atlántico|hora estándar del Amazonas|hora estándar del Atlántico|hora de Punta Arenas|hora central|hora estándar de Brasilia|hora estándar central|hora central|Hora estándar de Acre|hora estándar de Brasilia|hora de Chile|hora estándar del Atlántico|hora estándar de Brasilia|hora de Groenlandia oriental|hora de Alaska|\
    hora estándar del Atlántico|hora de Terranova|hora estándar del Atlántico|hora estándar del Atlántico|hora estándar del Atlántico|hora estándar del Atlántico|hora estándar central|hora estándar central|hora del Atlántico|hora del Pacífico|hora oriental|hora estándar del Atlántico|hora del Pacífico|hora de Yukón|hora central|\
    hora de Alaska|hora estándar de Australia occidental|hora de Davis|hora de Dumont-d’Urville|hora de Australia oriental|hora de Mawson|hora de Nueva Zelanda|hora de Palmer|hora de Rothera|hora de Syowa|hora de Troll|hora de Vostok|hora de Europa central|hora estándar de Arabia|hora de Kazajistán oriental|hora de Jordania|\
    hora estándar de Kamchatka|hora de Kazajistán occidental|hora de Kazajistán occidental|hora estándar de Turkmenistán|hora de Kazajistán occidental|hora estándar de Arabia|hora estándar de Arabia|hora estándar de Azerbaiyán|hora de Indochina|hora estándar de Krasnoyarsk|hora de Europa oriental|hora de Kirguistán|hora de Brunéi|\
    hora estándar de la India|hora estándar de Yakutsk|hora estándar de la India|hora de Siria|hora estándar de Bangladés|hora de Timor Oriental|hora estándar del Golfo|hora de Tayikistán|hora de Europa oriental|hora de Europa oriental|hora de Europa oriental|hora estándar de Hong Kong|hora estándar de Hovd|hora estándar de Irkutsk|\
    hora de Indonesia occidental|hora de Indonesia oriental|hora de Israel|hora de Afganistán|hora estándar de Kamchatka|hora estándar de Pakistán|hora de Nepal|hora estándar de Yakutsk|hora estándar de Krasnoyarsk|hora de Malasia|hora de Malasia|hora estándar de Arabia|hora estándar de China|hora estándar de Magadán|\
    hora de Indonesia central|hora estándar de Filipinas|hora estándar del Golfo|hora de Europa oriental|hora estándar de Krasnoyarsk|hora estándar de Krasnoyarsk|hora estándar de Omsk|hora de Kazajistán occidental|hora de Indochina|hora de Indonesia occidental|hora estándar de Corea|hora estándar de Arabia|hora de Kazajistán oriental|\
    hora de Kazajistán occidental|hora de Myanmar|hora estándar de Arabia|hora de Indochina|hora estándar de Magadán|hora estándar de Uzbekistán|hora estándar de Corea|hora estándar de China|hora de Singapur|hora estándar de Magadán|hora estándar de Taipéi|hora estándar de Uzbekistán|hora estándar de Georgia|hora estándar de Irán|\
    hora de Bután|hora estándar de Japón|hora estándar de Krasnoyarsk|hora estándar de Ulán Bator|hora de Ürümqi|hora estándar de Vladivostok|hora de Indochina|hora estándar de Vladivostok|hora estándar de Yakutsk|hora estándar de Ekaterimburgo|hora estándar de Armenia|hora de las Azores|hora del Atlántico|hora de Europa occidental|\
    hora estándar de Cabo Verde|hora de Europa occidental|hora de Europa occidental|hora del meridiano de Greenwich|hora de Georgia del Sur|hora del meridiano de Greenwich|hora estándar de las islas Malvinas|hora de Australia central|hora estándar de Australia oriental|hora de Australia central|hora estándar de Australia central|\
    hora estándar de Australia centroccidental|hora de Australia oriental|hora estándar de Australia oriental|hora de Lord Howe|hora de Australia oriental|hora estándar de Australia occidental|hora de Australia oriental|hora de Europa central|hora de Europa central|hora estándar de Samara|hora de Europa oriental|hora de Europa central|\
    hora de Europa central|hora de Europa central|hora de Europa central|hora de Europa oriental|hora de Europa central|hora de Europa central|hora de Europa oriental|hora de Europa central|hora de Irlanda|hora de Europa central|hora de Guernesey|hora de Europa oriental|hora de Isla de Man|Hora estándar de Turquía|hora de Jersey|\
    hora estándar de Europa oriental|hora de Europa oriental|hora estándar de Moscú|hora de Europa occidental|hora de Europa central|hora de Reino Unido|hora de Europa central|hora de Europa central|hora de Europa central|hora de Europa oriental|hora estándar de Moscú|hora de Europa central|hora estándar de Moscú|hora de Europa central|\
    hora de Europa central|hora de Europa central|hora de Europa central|hora de Europa oriental|hora de Europa central|hora estándar de Samara|hora de Europa central|hora de Europa central|hora estándar de Samara|hora estándar de Moscú|hora de Europa central|hora de Europa oriental|hora de Europa central|hora de Europa oriental|\
    hora de Europa central|hora estándar de Samara|hora de Europa central|hora de Europa central|hora de Europa central|hora de Europa oriental|hora estándar de Moscú|hora de Europa central|hora de Europa central|hora de Europa central|hora de África oriental|hora del océano Índico|hora de la Isla de Navidad|hora de las Islas Cocos|\
    hora de África oriental|hora de Antártida y Territorios Australes Franceses|hora de Seychelles|hora de Maldivas|hora estándar de Mauricio|hora de África oriental|hora de Reunión|hora estándar de Apia|hora de Nueva Zelanda|hora de Bougainville|hora de Chatham|hora de la isla de Pascua|hora estándar de Vanuatu|hora de las Islas Fénix|\
    hora de Tokelau|hora estándar de Fiyi|hora de Tuvalu|hora de Galápagos|hora de Gambier|hora de las Islas Salomón|hora estándar de Chamorro|hora estándar de Hawái-Aleutianas|hora de las Espóradas Ecuatoriales|hora de Kosrae|hora de las Islas Marshall|hora de las Islas Marshall|hora de Marquesas|hora estándar de Samoa|hora de Nauru|\
    hora de Niue|hora de la isla Norfolk|hora estándar de Nueva Caledonia|hora estándar de Samoa|hora de Palaos|hora de Pitcairn|hora de Pohnpei|hora de Papúa Nueva Guinea|hora estándar de las Islas Cook|hora estándar de Chamorro|hora de Tahití|hora de las islas Gilbert|hora estándar de Tonga|hora de Chuuk|hora de la isla Wake|\
    hora de Wallis y Futuna");

#[rustfmt::skip]
const ES_NAMES: NamesData = NamesData {
    regions: &ES_NAMES_REGIONS,
    languages: &ES_NAMES_LANGUAGES,
    currencies: &ES_NAMES_CURRENCIES,
    language_dialects: &ES_NAMES_LANGUAGE_DIALECTS,
    locale_pattern: "{0} ({1})",
    utc_name: "tiempo universal coordinado",
    gmt_positive: "GMT+{hour}:{minute}",
    gmt_negative: "GMT-{hour}:{minute}",
    zones: &ES_NAMES_ZONES,
    gmt_zero: "GMT+00:00",
};

#[rustfmt::skip]
const ES_BASE: LocaleData = LocaleData { number: ES_NUMBER, date: ES_DATE, names: ES_NAMES };

#[rustfmt::skip]
pub(super) static ES: LocaleData = ES_BASE;

#[rustfmt::skip]
static ES_NUMBER_CURRENCY_SYMBOLS_1: CurrencySymbols = CurrencySymbols::new(&[
    (90u16, "UM"), (94u16, "$"), (152u16, "Cg."), (155u16, "CFPF"),
]);

#[rustfmt::skip]
const ES_ES_MX_NUMBER: NumberData = NumberData {
    decimal: '.',
    grouping: ',',
    min_grouping_digits: 1u8,
    currency_decimal: '.',
    currency_grouping: ',',
    percent_positive: "{number}{percent}",
    percent_negative: "{minus}{number}{percent}",
    currency_positive: "{currency} {number}",
    currency_negative: "{minus}{currency} {number}",
    currency_symbols: &ES_NUMBER_CURRENCY_SYMBOLS_1,
    ..ES_NUMBER
};

#[rustfmt::skip]
const ES_DATE_MONTHS_FORMAT_ABBREVIATED_1: MonthNames = MonthNames::new([
    "ene", "feb", "mar", "abr",
    "may", "jun", "jul", "ago",
    "sep", "oct", "nov", "dic",
]);

#[rustfmt::skip]
const ES_DATE_DATE_PATTERNS_1: [&str; 4] = ["dd'/'MM'/'yy", "d' 'MMM' 'yyyy", "d' de 'MMMM' de 'yyyy", "EEEE', 'd' de 'MMMM' de 'yyyy"];

#[rustfmt::skip]
const ES_DATE_TIME_PATTERNS_1: [&str; 4] = ["h':'mm' 'a", "h':'mm':'ss' 'a", "h':'mm':'ss' 'a' 'z", "h':'mm':'ss' 'a' 'zzzz"];

#[rustfmt::skip]
const ES_ES_MX_DATE: DateData = DateData {
    months_format_abbreviated: ES_DATE_MONTHS_FORMAT_ABBREVIATED_1,
    months_standalone_abbreviated: ES_DATE_MONTHS_FORMAT_ABBREVIATED_1,
    first_weekday: 0u8,
    am: "a.m.",
    pm: "p.m.",
    date_patterns: ES_DATE_DATE_PATTERNS_1,
    flexible_am: "a.m.",
    flexible_pm: "p.m.",
    time_patterns: ES_DATE_TIME_PATTERNS_1,
    ..ES_DATE
};

#[rustfmt::skip]
static ES_NAMES_REGIONS_1: RegionNames = Names::new("Andorra|Emiratos Árabes Unidos|Afganistán|Antigua y Barbuda|Anguila|Albania|Armenia|Angola|Antártida|Argentina|Samoa Americana|Austria|Australia|Aruba|Islas Åland|Azerbaiyán|Bosnia y Herzegovina|Barbados|Bangladés|Bélgica|Burkina Faso|Bulgaria|Baréin|Burundi|Benín|San Bartolomé|Bermudas|Brunéi|Bolivia|Caribe neerlandés|Brasil|Bahamas|\
    Bután|Isla Bouvet|Botsuana|Bielorrusia|Belice|Canadá|Islas Cocos|República Democrática del Congo|República Centroafricana|República del Congo|Suiza|Côte d’Ivoire|Islas Cook|Chile|Camerún|China|Colombia|Costa Rica|Cuba|Cabo Verde|Curazao|Isla de Navidad|Chipre|Chequia|Alemania|Yibuti|Dinamarca|Dominica|República Dominicana|Argelia|Ecuador|\
    Estonia|Egipto|Sáhara Occidental|Eritrea|España|Etiopía|Finlandia|Fiyi|Islas Malvinas|Micronesia|Islas Feroe|Francia|Gabón|Reino Unido|Granada|Georgia|Guayana Francesa|Guernsey|Ghana|Gibraltar|Groenlandia|Gambia|Guinea|Guadalupe|Guinea Ecuatorial|Grecia|Islas Georgia del Sur y Sándwich del Sur|Guatemala|Guam|Guinea-Bisáu|Guyana|\
    RAE de Hong Kong (China)|Islas Heard y McDonald|Honduras|Croacia|Haití|Hungría|Indonesia|Irlanda|Israel|Isla de Man|India|Territorio Británico del Océano Índico|Irak|Irán|Islandia|Italia|Jersey|Jamaica|Jordania|Japón|Kenia|Kirguistán|Camboya|Kiribati|Comoras|San Cristóbal y Nieves|Corea del Norte|Corea del Sur|Kuwait|Islas Caimán|\
    Kazajistán|Laos|Líbano|Santa Lucía|Liechtenstein|Sri Lanka|Liberia|Lesoto|Lituania|Luxemburgo|Letonia|Libia|Marruecos|Mónaco|Moldavia|Montenegro|San Martín|Madagascar|Islas Marshall|Macedonia del Norte|Mali|Myanmar (Birmania)|Mongolia|RAE de Macao (China)|Islas Marianas del Norte|Martinica|Mauritania|Montserrat|Malta|Mauricio|Maldivas|\
    Malaui|México|Malasia|Mozambique|Namibia|Nueva Caledonia|Níger|Isla Norfolk|Nigeria|Nicaragua|Países Bajos|Noruega|Nepal|Nauru|Niue|Nueva Zelanda|Omán|Panamá|Perú|Polinesia Francesa|Papúa Nueva Guinea|Filipinas|Pakistán|Polonia|San Pedro y Miquelón|Islas Pitcairn|Puerto Rico|Territorios Palestinos|Portugal|Palaos|Paraguay|Catar|Reunión|\
    Rumania|Serbia|Rusia|Ruanda|Arabia Saudita|Islas Salomón|Seychelles|Sudán|Suecia|Singapur|Santa Elena|Eslovenia|Svalbard y Jan Mayen|Eslovaquia|Sierra Leona|San Marino|Senegal|Somalia|Surinam|Sudán del Sur|Santo Tomé y Príncipe|El Salvador|Sint Maarten|Siria|Eswatini|Islas Turcas y Caicos|Chad|Territorios Australes Franceses|Togo|\
    Tailandia|Tayikistán|Tokelau|Timor Oriental|Turkmenistán|Túnez|Tonga|Turquía|Trinidad y Tobago|Tuvalu|Taiwán|Tanzania|Ucrania|Uganda|Islas menores alejadas de EE. UU.|Estados Unidos|Uruguay|Uzbekistán|Ciudad del Vaticano|San Vicente y las Granadinas|Venezuela|Islas Vírgenes Británicas|Islas Vírgenes de EE. UU.|Vietnam|Vanuatu|\
    Wallis y Futuna|Samoa|Yemen|Mayotte|Sudáfrica|Zambia|Zimbabue");

#[rustfmt::skip]
static ES_NAMES_LANGUAGES_1: LanguageNames = Names::new("afar|abjasio|avéstico|afrikáans|akan|amárico|aragonés|árabe|asamés|avar|aimara|azerbaiyano|baskir|bielorruso|búlgaro|bhoshpuri|bislama|bambara|bengalí|tibetano|bretón|bosnio|catalán|checheno|chamorro|corso|cree|checo|eslavo eclesiástico|chuvasio|galés|danés|alemán|divehi|dzongkha|ewé|griego|inglés|esperanto|español|estonio|euskera|persa|\
    fula|finés|fiyiano|feroés|francés|frisón occidental|irlandés|gaélico escocés|gallego|guaraní|guyaratí|manés|hausa|hebreo|hindi|hiri motu|croata|haitiano|húngaro|armenio|herero|interlingua|indonesio|interlingue|igbo|yi de Sichuán|inupiaq|indonesio|ido|islandés|italiano|inuktitut|hebreo|japonés|yidis|javanés|javanés|georgiano|kongo|kikuyu|\
    kuanyama|kazajo|groenlandés|jemer|canarés|coreano|kanuri|cachemir|kurdo|komi|córnico|kirguís|latín|luxemburgués|ganda|limburgués|lingala|lao|lituano|luba-katanga|letón|malgache|marshalés|maorí|macedonio|malabar|mongol|rumano|maratí|malayo|maltés|birmano|nauruano|noruego bokmal|ndebele septentrional|nepalí|ndonga|neerlandés|\
    noruego nynorsk|noruego|ndebele meridional|navajo|nyanja|occitano|ojibwa|oromo|oriya|osético|punyabí|pali|polaco|pastún|portugués|quechua|retorrománico|kirundi|rumano|ruso|kinyarwanda|sánscrito|sardo|sindhi|sami septentrional|sango|serbio (latín)|cingalés|eslovaco|esloveno|samoano|shona|somalí|albanés|serbio|siswati|sesotho del sur|\
    sundanés|sueco|suajili|tamil|telugu|tayiko|tailandés|tigriña|turcomano|filipino|setsuana|tongano|turco|tsonga|tártaro|akan|tahitiano|uigur|ucraniano|urdu|uzbeko|venda|vietnamita|volapük|valón|wólof|xhosa|yidis|yoruba|zhuang|chino|zulú");

#[rustfmt::skip]
static ES_NAMES_CURRENCIES_1: CurrencyNames = Names::new("dírham de los Emiratos Árabes Unidos|afgani afgano|lek albanés|dram armenio|florín de las Antillas Neerlandesas|kuanza angoleño|peso argentino|dólar australiano|florín arubeño|manat azerbaiyano|marco convertible de Bosnia y Herzegovina|dólar barbadense|taka bangladesí|leva búlgara|dinar bareiní|franco burundés|dólar de Bermudas|\
    dólar bruneano|boliviano|real brasileño|dólar bahameño|ngultrum butanés|pula botsuano|rublo bielorruso|dólar beliceño|dólar canadiense|franco congoleño|franco suizo|peso chileno|yuan renminbi|peso colombiano|colón costarricense|peso cubano convertible|peso cubano|escudo de Cabo Verde|corona checa|franco yibutiano|corona danesa|\
    peso dominicano|dinar argelino|libra egipcia|nakfa eritreo|bir etíope|euro|dólar fiyiano|libra malvinense|libra esterlina|lari georgiano|cedi ghanés|libra gibraltareña|dalasi gambiano|franco guineano|quetzal guatemalteco|dólar guyanés|dólar hongkonés|lempira hondureño|kuna croata|gourde haitiano|forinto húngaro|rupia indonesia|\
    nuevo séquel israelí|rupia india|dinar iraquí|rial iraní|corona islandesa|dólar jamaicano|dinar jordano|yen japonés|chelín keniano|som kirguís|riel camboyano|franco comorense|won norcoreano|won surcoreano|dinar kuwaití|dólar de las Islas Caimán|tenge kazajo|kip laosiano|libra libanesa|rupia esrilanquesa|dólar liberiano|loti lesotense|\
    dinar libio|dírham marroquí|leu moldavo|ariari malgache|dinar macedonio|kiat de Myanmar|tugrik mongol|pataca macaense|uguiya mauritano|rupia mauriciana|rupia de Maldivas|kwacha malauí|peso mexicano|ringit malasio|metical mozambiqueño|dólar namibio|naira nigeriano|córdoba nicaragüense|corona noruega|rupia nepalí|dólar neozelandés|\
    rial omaní|balboa panameño|sol peruano|kina papú|peso filipino|rupia pakistaní|esloti polaco|guaraní paraguayo|rial catarí|leu rumano|dinar serbio|rublo ruso|franco ruandés|rial saudí|dólar salomonense|rupia seychellense|libra sudanesa|corona sueca|dólar singapurense|libra de Santa Elena|leone|leones (1964—2022)|chelín somalí|\
    dólar surinamés|libra sursudanesa|dobra santotomense|colón salvadoreño|libra siria|lilangeni esuatiní|baht tailandés|somoni tayiko|manat turcomano|dinar tunecino|paanga tongano|lira turca|dólar de Trinidad y Tobago|nuevo dólar taiwanés|chelín tanzano|grivna ucraniana|chelín ugandés|dólar estadounidense|peso uruguayo|som uzbeko|\
    bolívar venezolano|dong vietnamita|vatu vanuatense|tala samoano|franco CFA de África Central|dólar del Caribe Oriental|florín caribeño|derechos especiales de giro|franco CFA de África Occidental|franco CFP|XSU|rial yemení|rand sudafricano|kwacha zambiano|oro zimbabuense|dólar zimbabuense");

#[rustfmt::skip]
static ES_NAMES_LANGUAGE_DIALECTS_1: LocaleNames = Names::new("búlgaro (Bulgaria)|catalán (España)|checo (Chequia)|danés (Dinamarca)|alemán austríaco|alto alemán suizo|alemán (Alemania)|griego (Grecia)|inglés británico|inglés estadounidense|español de España|español de México|español (Estados Unidos)|estonio (Estonia)|finés (Finlandia)|francés (Bélgica)|francés canadiense|francés suizo|\
    francés (Francia)|irlandés (Irlanda)|croata (Croacia)|húngaro (Hungría)|islandés (Islandia)|italiano (Suiza)|italiano (Italia)|japonés (Japón)|lituano (Lituania)|letón (Letonia)|maltés (Malta)|noruego bokmal (Noruega)|flamenco|neerlandés (Países Bajos)|polaco (Polonia)|portugués de Brasil|portugués de Portugal|rumano (Rumania)|\
    ruso (Rusia)|eslovaco (Eslovaquia)|esloveno (Eslovenia)|serbio (cirílico, Serbia)|serbio (latín)|sueco (Suecia)|turco (Turquía)|ucraniano (Ucrania)|chino (RAE de Hong Kong [China])|chino simplificado|chino (simplificado, China)|chino tradicional|chino (tradicional, RAE de Hong Kong [China])|chino (tradicional, RAE de Macao [China])|\
    chino (tradicional, Taiwán)|chino (RAE de Macao [China])|chino (Taiwán)");

#[rustfmt::skip]
static ES_NAMES_ZONES_1: ZoneNames = Names::new("hora del meridiano de Greenwich|hora del meridiano de Greenwich|hora de África oriental|hora estándar de Europa central|hora de África oriental|hora del meridiano de Greenwich|hora de África occidental|hora del meridiano de Greenwich|hora del meridiano de Greenwich|hora de África central|hora de África occidental|hora de África central|\
    hora de Europa oriental|hora de Marruecos|hora de Europa central|hora del meridiano de Greenwich|hora del meridiano de Greenwich|hora de África oriental|hora de África oriental|hora de África occidental|hora de Sáhara Occidental|hora del meridiano de Greenwich|hora de África central|hora de África central|hora de Sudáfrica|\
    hora de África central|hora de África oriental|hora de África central|hora de África central|hora de África occidental|hora de África occidental|hora de África occidental|hora del meridiano de Greenwich|hora de África occidental|hora de África central|hora de África central|hora de África occidental|hora de África central|\
    hora de Sudáfrica|hora de Sudáfrica|hora de África oriental|hora del meridiano de Greenwich|hora de África oriental|hora de África occidental|hora de África occidental|hora del meridiano de Greenwich|hora del meridiano de Greenwich|hora de África occidental|hora del meridiano de Greenwich|hora estándar de Europa oriental|\
    hora estándar de Europa central|hora de África central|hora de Hawái-Aleutianas|hora de Alaska|hora estándar del Atlántico|hora estándar del Atlántico|hora estándar de Brasilia|hora estándar de Argentina|hora estándar de Argentina|hora estándar de Argentina|hora estándar de Argentina|hora estándar de Argentina|hora estándar de Argentina|\
    hora estándar de Argentina|hora estándar del Atlántico|hora de Paraguay|hora estándar de Brasilia|hora estándar central|hora estándar del Atlántico|hora estándar de Brasilia|hora estándar central|hora estándar del Atlántico|hora estándar del Amazonas|hora estándar de Colombia|hora de la montaña|hora estándar de Argentina|\
    hora de la montaña|hora estándar del Amazonas|hora estándar oriental|hora de Venezuela|hora estándar de Argentina|hora de la Guayana Francesa|hora estándar oriental|hora central|hora estándar central|hora de la montaña|hora estándar oriental|hora estándar de Argentina|hora estándar central|hora de Chile|hora estándar de la montaña|\
    hora estándar del Amazonas|hora estándar del Atlántico|hora del meridiano de Greenwich|hora de Yukón|hora estándar de la montaña|hora de la montaña|hora oriental|hora estándar del Atlántico|hora de la montaña|Hora estándar de Acre|hora estándar central|hora estándar de la montaña|hora estándar de Brasilia|hora del Atlántico|\
    hora de Groenlandia occidental|hora del Atlántico|hora oriental|hora estándar del Atlántico|hora estándar del Atlántico|hora estándar central|hora de Ecuador|hora de Guyana|hora del Atlántico|hora de Cuba|hora estándar del Pacífico de México|hora central|hora oriental|hora oriental|hora central|hora oriental|hora oriental|hora oriental|\
    hora oriental|hora de la montaña|hora oriental|hora estándar oriental|hora estándar de Argentina|hora de Alaska|hora oriental|hora estándar del Atlántico|hora de Bolivia|hora estándar de Perú|hora del Pacífico|hora oriental|hora estándar del Atlántico|hora estándar de Brasilia|hora estándar central|hora estándar del Amazonas|\
    hora estándar del Atlántico|hora estándar del Atlántico|hora central|hora estándar del Pacífico de México|hora estándar de Argentina|hora central|hora estándar central|hora de Alaska|hora estándar central|hora de San Pedro y Miquelón|hora del Atlántico|hora estándar central|hora estándar de Uruguay|hora estándar del Atlántico|\
    hora oriental|hora oriental|hora de Alaska|hora estándar de Fernando de Noronha|hora central|hora central|hora central|hora central|hora estándar oriental|hora de Surinam|hora estándar de la montaña|hora oriental|hora estándar del Atlántico|hora estándar del Amazonas|hora estándar del Atlántico|hora de Punta Arenas|hora central|\
    hora estándar de Brasilia|hora estándar central|hora central|Hora estándar de Acre|hora estándar de Brasilia|hora de Chile|hora estándar del Atlántico|hora estándar de Brasilia|hora de Groenlandia oriental|hora de Alaska|hora estándar del Atlántico|hora de Terranova|hora estándar del Atlántico|hora estándar del Atlántico|\
    hora estándar del Atlántico|hora estándar del Atlántico|hora estándar central|hora estándar central|hora del Atlántico|hora del Pacífico|hora oriental|hora estándar del Atlántico|hora del Pacífico|hora de Yukón|hora central|hora de Alaska|hora estándar de Australia occidental|hora de Davis|hora de Dumont-d’Urville|\
    hora de Australia oriental|hora de Mawson|hora de Nueva Zelanda|hora de Palmer|hora de Rothera|hora de Syowa|hora de Troll|hora de Vostok|hora de Europa central|hora estándar de Arabia|hora de Kazajistán oriental|hora de Jordania|hora estándar de Kamchatka|hora de Kazajistán occidental|hora de Kazajistán occidental|\
    hora estándar de Turkmenistán|hora de Kazajistán occidental|hora estándar de Arabia|hora estándar de Arabia|hora estándar de Azerbaiyán|hora de Indochina|hora estándar de Krasnoyarsk|hora de Europa oriental|hora de Kirguistán|hora de Brunéi|hora de India|hora estándar de Yakutsk|hora de India|hora de Siria|hora estándar de Bangladés|\
    hora de Timor Oriental|hora estándar del Golfo|hora de Tayikistán|hora de Europa oriental|hora de Europa oriental|hora de Europa oriental|hora estándar de Hong Kong|hora estándar de Hovd|hora estándar de Irkutsk|hora de Indonesia occidental|hora de Indonesia oriental|hora de Israel|hora de Afganistán|hora estándar de Kamchatka|\
    hora estándar de Pakistán|hora de Nepal|hora estándar de Yakutsk|hora estándar de Krasnoyarsk|hora de Malasia|hora de Malasia|hora estándar de Arabia|hora estándar de China|hora estándar de Magadán|hora de Indonesia central|hora estándar de Filipinas|hora estándar del Golfo|hora de Europa oriental|hora estándar de Krasnoyarsk|\
    hora estándar de Krasnoyarsk|hora estándar de Omsk|hora de Kazajistán occidental|hora de Indochina|hora de Indonesia occidental|hora estándar de Corea|hora estándar de Arabia|hora de Kazajistán oriental|hora de Kazajistán occidental|hora de Myanmar (Birmania)|hora estándar de Arabia|hora de Indochina|hora estándar de Magadán|\
    hora estándar de Uzbekistán|hora estándar de Corea|hora estándar de China|hora de Singapur|hora estándar de Magadán|hora estándar de Taipéi|hora estándar de Uzbekistán|hora estándar de Georgia|hora estándar de Irán|hora de Bután|hora estándar de Japón|hora estándar de Krasnoyarsk|hora estándar de Ulán Bator|hora de Ürümqi|\
    hora estándar de Vladivostok|hora de Indochina|hora estándar de Vladivostok|hora estándar de Yakutsk|hora estándar de Ekaterimburgo|hora estándar de Armenia|hora de las Azores|hora del Atlántico|hora de Europa occidental|hora estándar de Cabo Verde|hora de Europa occidental|hora de Europa occidental|hora del meridiano de Greenwich|\
    hora de Georgia del Sur|hora del meridiano de Greenwich|hora estándar de Islas Malvinas|hora de Australia central|hora estándar de Australia oriental|hora de Australia central|hora estándar de Australia central|hora estándar de Australia centroccidental|hora de Australia oriental|hora estándar de Australia oriental|hora de Lord Howe|\
    hora de Australia oriental|hora estándar de Australia occidental|hora de Australia oriental|hora de Europa central|hora de Europa central|hora estándar de Samara|hora de Europa oriental|hora de Europa central|hora de Europa central|hora de Europa central|hora de Europa central|hora de Europa oriental|hora de Europa central|\
    hora de Europa central|hora de Europa oriental|hora de Europa central|hora de Irlanda|hora de Europa central|hora de Guernsey|hora de Europa oriental|hora de Isla de Man|Hora estándar de Turquía|hora de Jersey|hora estándar de Europa oriental|hora de Europa oriental|hora estándar de Moscú|hora de Europa occidental|hora de Europa central|\
    hora de Reino Unido|hora de Europa central|hora de Europa central|hora de Europa central|hora de Europa oriental|hora estándar de Moscú|hora de Europa central|hora estándar de Moscú|hora de Europa central|hora de Europa central|hora de Europa central|hora de Europa central|hora de Europa oriental|hora de Europa central|\
    hora estándar de Samara|hora de Europa central|hora de Europa central|hora estándar de Samara|hora estándar de Moscú|hora de Europa central|hora de Europa oriental|hora de Europa central|hora de Europa oriental|hora de Europa central|hora estándar de Samara|hora de Europa central|hora de Europa central|hora de Europa central|\
    hora de Europa oriental|hora estándar de Moscú|hora de Europa central|hora de Europa central|hora de Europa central|hora de África oriental|hora del océano Índico|hora de la isla de Navidad|hora de las Islas Cocos|hora de África oriental|hora de las Tierras Australes y Antárticas Francesas|hora de Seychelles|hora de Maldivas|\
    hora estándar de Mauricio|hora de África oriental|hora de Reunión|hora estándar de Apia|hora de Nueva Zelanda|hora de Bougainville|hora de Chatham|hora de Isla de Pascua|hora estándar de Vanuatu|hora de las Islas Fénix|hora de Tokelau|hora estándar de Fiyi|hora de Tuvalu|hora de Galápagos|hora de Gambier|hora de las Islas Salomón|\
    hora estándar de Chamorro|hora estándar de Hawái-Aleutianas|hora de las Espóradas Ecuatoriales|hora de Kosrae|hora de las Islas Marshall|hora de las Islas Marshall|hora de Marquesas|hora estándar de Samoa|hora de Nauru|hora de Niue|hora de la Isla Norfolk|hora estándar de Nueva Caledonia|hora estándar de Samoa|hora de Palaos|\
    hora de Pitcairn|hora de Pohnpei|hora de Papúa Nueva Guinea|hora estándar de las Islas Cook|hora estándar de Chamorro|hora de Tahití|hora de las Islas Gilbert|hora estándar de Tonga|hora de Chuuk|hora de la Isla Wake|hora de Wallis y Futuna");

#[rustfmt::skip]
const ES_ES_MX_NAMES: NamesData = NamesData {
    regions: &ES_NAMES_REGIONS_1,
    languages: &ES_NAMES_LANGUAGES_1,
    currencies: &ES_NAMES_CURRENCIES_1,
    language_dialects: &ES_NAMES_LANGUAGE_DIALECTS_1,
    utc_name: "hora universal coordinada",
    zones: &ES_NAMES_ZONES_1,
    ..ES_NAMES
};

#[rustfmt::skip]
pub(super) static ES_MX: LocaleData = LocaleData { number: ES_ES_MX_NUMBER, date: ES_ES_MX_DATE, names: ES_ES_MX_NAMES };

#[rustfmt::skip]
static ES_NUMBER_CURRENCY_SYMBOLS_2: CurrencySymbols = CurrencySymbols::new(&[
    (67u16, "¥"), (143u16, "$"), (152u16, "Cg."), (155u16, "CFPF"),
]);

#[rustfmt::skip]
const ES_ES_US_NUMBER: NumberData = NumberData {
    decimal: '.',
    grouping: ',',
    min_grouping_digits: 1u8,
    currency_decimal: '.',
    currency_grouping: ',',
    percent_positive: "{number}{percent}",
    percent_negative: "{minus}{number}{percent}",
    currency_positive: "{currency}{number}",
    currency_negative: "{minus}{currency}{number}",
    currency_symbols: &ES_NUMBER_CURRENCY_SYMBOLS_2,
    ..ES_NUMBER
};

#[rustfmt::skip]
const ES_DATE_DATE_PATTERNS_2: [&str; 4] = ["d'/'M'/'yyyy", "d' 'MMM' 'yyyy", "d' de 'MMMM' de 'yyyy", "EEEE', 'd' de 'MMMM' de 'yyyy"];

#[rustfmt::skip]
const ES_ES_US_DATE: DateData = DateData {
    first_weekday: 0u8,
    am: "a.m.",
    pm: "p.m.",
    date_patterns: ES_DATE_DATE_PATTERNS_2,
    flexible_am: "a.m.",
    flexible_pm: "p.m.",
    time_patterns: ES_DATE_TIME_PATTERNS_1,
    ..ES_DATE
};

#[rustfmt::skip]
static ES_NAMES_REGIONS_2: RegionNames = Names::new("Andorra|Emiratos Árabes Unidos|Afganistán|Antigua y Barbuda|Anguila|Albania|Armenia|Angola|Antártida|Argentina|Samoa Americana|Austria|Australia|Aruba|Islas Åland|Azerbaiyán|Bosnia y Herzegovina|Barbados|Bangladés|Bélgica|Burkina Faso|Bulgaria|Baréin|Burundi|Benín|San Bartolomé|Bermudas|Brunéi|Bolivia|Caribe neerlandés|Brasil|Bahamas|\
    Bután|Isla Bouvet|Botsuana|Bielorrusia|Belice|Canadá|Islas Cocos|República Democrática del Congo|República Centroafricana|República del Congo|Suiza|Costa de Marfil|Islas Cook|Chile|Camerún|China|Colombia|Costa Rica|Cuba|Cabo Verde|Curazao|Isla de Navidad|Chipre|Chequia|Alemania|Yibuti|Dinamarca|Dominica|República Dominicana|Argelia|\
    Ecuador|Estonia|Egipto|Sahara Occidental|Eritrea|España|Etiopía|Finlandia|Fiyi|Islas Malvinas|Micronesia|Islas Feroe|Francia|Gabón|Reino Unido|Granada|Georgia|Guayana Francesa|Guernsey|Ghana|Gibraltar|Groenlandia|Gambia|Guinea|Guadalupe|Guinea Ecuatorial|Grecia|Islas Georgia del Sur y Sándwich del Sur|Guatemala|Guam|Guinea-Bisáu|Guyana|\
    RAE de Hong Kong (China)|Islas Heard y McDonald|Honduras|Croacia|Haití|Hungría|Indonesia|Irlanda|Israel|Isla de Man|India|Territorio Británico del Océano Índico|Irak|Irán|Islandia|Italia|Jersey|Jamaica|Jordania|Japón|Kenia|Kirguistán|Camboya|Kiribati|Comoras|San Cristóbal y Nieves|Corea del Norte|Corea del Sur|Kuwait|Islas Caimán|\
    Kazajistán|Laos|Líbano|Santa Lucía|Liechtenstein|Sri Lanka|Liberia|Lesoto|Lituania|Luxemburgo|Letonia|Libia|Marruecos|Mónaco|Moldavia|Montenegro|San Martín|Madagascar|Islas Marshall|Macedonia del Norte|Mali|Myanmar (Birmania)|Mongolia|RAE de Macao (China)|Islas Marianas del Norte|Martinica|Mauritania|Montserrat|Malta|Mauricio|Maldivas|\
    Malaui|México|Malasia|Mozambique|Namibia|Nueva Caledonia|Níger|Isla Norfolk|Nigeria|Nicaragua|Países Bajos|Noruega|Nepal|Nauru|Niue|Nueva Zelanda|Omán|Panamá|Perú|Polinesia Francesa|Papúa Nueva Guinea|Filipinas|Pakistán|Polonia|San Pedro y Miquelón|Islas Pitcairn|Puerto Rico|Territorios Palestinos|Portugal|Palaos|Paraguay|Catar|Reunión|\
    Rumania|Serbia|Rusia|Ruanda|Arabia Saudita|Islas Salomón|Seychelles|Sudán|Suecia|Singapur|Santa Elena|Eslovenia|Svalbard y Jan Mayen|Eslovaquia|Sierra Leona|San Marino|Senegal|Somalia|Surinam|Sudán del Sur|Santo Tomé y Príncipe|El Salvador|Sint Maarten|Siria|Esuatini|Islas Turcas y Caicos|Chad|Territorios Australes Franceses|Togo|\
    Tailandia|Tayikistán|Tokelau|Timor Oriental|Turkmenistán|Túnez|Tonga|Turquía|Trinidad y Tobago|Tuvalu|Taiwán|Tanzania|Ucrania|Uganda|Islas menores alejadas de EE. UU.|Estados Unidos|Uruguay|Uzbekistán|Ciudad del Vaticano|San Vicente y las Granadinas|Venezuela|Islas Vírgenes Británicas|Islas Vírgenes de EE. UU.|Vietnam|Vanuatu|\
    Wallis y Futuna|Samoa|Yemen|Mayotte|Sudáfrica|Zambia|Zimbabue");

#[rustfmt::skip]
static ES_NAMES_LANGUAGES_2: LanguageNames = Names::new("afar|abjasio|avéstico|afrikáans|akan|amárico|aragonés|árabe|asamés|avar|aimara|azerbaiyano|baskir|bielorruso|búlgaro|bhojpuri|bislama|bambara|bengalí|tibetano|bretón|bosnio|catalán|checheno|chamorro|corso|cree|checo|eslavo eclesiástico|chuvasio|galés|danés|alemán|divehi|dzongkha|ewé|griego|inglés|esperanto|español|estonio|euskera|persa|\
    fula|finés|fiyiano|feroés|francés|frisón occidental|irlandés|gaélico escocés|gallego|guaraní|gurayatí|manés|hausa|hebreo|hindi|hiri motu|croata|criollo haitiano|húngaro|armenio|herero|interlingua|indonesio|interlingue|igbo|yi de Sichuán|inupiaq|indonesio|ido|islandés|italiano|inuktitut|hebreo|japonés|yidis|javanés|javanés|georgiano|kongo|\
    kikuyu|kuanyama|kazajo|groenlandés|jemer|canarés|coreano|kanuri|cachemir|kurdo|komi|córnico|kirguís|latín|luxemburgués|ganda|limburgués|lingala|lao|lituano|luba-katanga|letón|malgache|marshalés|maorí|macedonio|malabar|mongol|rumano|maratí|malayo|maltés|birmano|nauruano|noruego bokmal|ndebele del norte|nepalí|ndonga|neerlandés|\
    noruego nynorsk|noruego|ndebele meridional|navajo|nyanja|occitano|ojibwa|oromo|oriya|osético|punyabí|pali|polaco|pastún|portugués|quechua|romanche|kirundi|rumano|ruso|kinyarwanda|sánscrito|sardo|sindhi|sami del norte|sango|serbio (latín)|cingalés|eslovaco|esloveno|samoano|shona|somalí|albanés|serbio|siswati|sesotho del sur|sundanés|sueco|\
    suajili|tamil|telugu|tayiko|tailandés|tigriña|turcomano|filipino|setsuana|tongano|turco|tsonga|tártaro|akan|tahitiano|uigur|ucraniano|urdu|uzbeko|venda|vietnamita|volapük|valón|wólof|xhosa|yidis|yoruba|zhuang|chino|zulú");

#[rustfmt::skip]
static ES_NAMES_CURRENCIES_2: CurrencyNames = Names::new("dírham de los Emiratos Árabes Unidos|afgani afgano|lek albanés|dram armenio|florín de las Antillas Neerlandesas|kuanza angoleño|peso argentino|dólar australiano|florín arubeño|manat azerbaiyano|marco convertible de Bosnia y Herzegovina|dólar barbadense|taka bangladesí|leva búlgara|dinar bareiní|franco burundés|dólar de Bermudas|\
    dólar bruneano|boliviano|real brasileño|dólar bahameño|ngultrum butanés|pula botsuano|rublo bielorruso|dólar beliceño|dólar canadiense|franco congoleño|franco suizo|peso chileno|yuan renminbi|peso colombiano|colón costarricense|peso cubano convertible|peso cubano|escudo de Cabo Verde|corona checa|franco yibutiano|corona danesa|\
    peso dominicano|dinar argelino|libra egipcia|nakfa eritreo|birr|euro|dólar fiyiano|libra malvinense|libra esterlina|lari georgiano|cedi ghanés|libra gibraltareña|dalasi gambiano|franco guineano|quetzal guatemalteco|dólar guyanés|dólar hongkonés|lempira hondureño|kuna croata|gourde haitiano|forinto húngaro|rupia indonesia|\
    nuevo séquel israelí|rupia india|dinar iraquí|rial iraní|corona islandesa|dólar jamaicano|dinar jordano|yen japonés|chelín keniano|som kirguís|riel camboyano|franco comorense|won norcoreano|won surcoreano|dinar kuwaití|dólar de las Islas Caimán|tenge kazajo|kip laosiano|libra libanesa|rupia esrilanquesa|dólar liberiano|loti lesotense|\
    dinar libio|dírham marroquí|leu moldavo|ariari malgache|dinar macedonio|kiat de Myanmar|tugrik mongol|pataca macaense|uguiya mauritano|rupia mauriciana|rufiya maldiva|kwacha malauí|peso mexicano|ringit malasio|metical mozambiqueño|dólar namibio|naira nigeriano|córdoba nicaragüense|corona noruega|rupia nepalí|dólar neozelandés|rial omaní|\
    balboa panameño|sol peruano|kina papú|peso filipino|rupia pakistaní|esloti polaco|guaraní paraguayo|rial catarí|leu rumano|dinar serbio|rublo ruso|franco ruandés|rial saudí|dólar salomonense|rupia seychellense|libra sudanesa|corona sueca|dólar singapurense|libra de Santa Elena|leone|leones (1964—2022)|chelín somalí|dólar surinamés|\
    libra sursudanesa|dobra santotomense|colón salvadoreño|libra siria|lilangeni esuatiní|bat|somoni tayiko|manat turcomano|dinar tunecino|paanga tongano|lira turca|dólar de Trinidad y Tobago|nuevo dólar taiwanés|chelín tanzano|grivna ucraniana|chelín ugandés|dólar estadounidense|peso uruguayo|sum|bolívar venezolano|dong vietnamita|\
    vatu vanuatense|tala samoano|franco CFA de África central|dólar del Caribe Oriental|florín caribeño|derechos especiales de giro|franco CFA de África Occidental|franco CFP|XSU|rial yemení|rand sudafricano|kwacha zambiano|oro de Zimbabue|dólar zimbabuense");

#[rustfmt::skip]
static ES_NAMES_ZONES_2: ZoneNames = Names::new("hora del meridiano de Greenwich|hora del meridiano de Greenwich|hora de África oriental|hora estándar de Europa central|hora de África oriental|hora del meridiano de Greenwich|hora de África occidental|hora del meridiano de Greenwich|hora del meridiano de Greenwich|hora de África central|hora de África occidental|hora de África central|\
    hora de Europa oriental|hora de Marruecos|hora de Europa central|hora del meridiano de Greenwich|hora del meridiano de Greenwich|hora de África oriental|hora de África oriental|hora de África occidental|hora de Sahara Occidental|hora del meridiano de Greenwich|hora de África central|hora de África central|hora de Sudáfrica|\
    hora de África central|hora de África oriental|hora de África central|hora de África central|hora de África occidental|hora de África occidental|hora de África occidental|hora del meridiano de Greenwich|hora de África occidental|hora de África central|hora de África central|hora de África occidental|hora de África central|\
    hora de Sudáfrica|hora de Sudáfrica|hora de África oriental|hora del meridiano de Greenwich|hora de África oriental|hora de África occidental|hora de África occidental|hora del meridiano de Greenwich|hora del meridiano de Greenwich|hora de África occidental|hora del meridiano de Greenwich|hora estándar de Europa oriental|\
    hora estándar de Europa central|hora de África central|hora de Hawái-Aleutianas|hora de Alaska|hora estándar del Atlántico|hora estándar del Atlántico|hora estándar de Brasilia|hora estándar de Argentina|hora estándar de Argentina|hora estándar de Argentina|hora estándar de Argentina|hora estándar de Argentina|hora estándar de Argentina|\
    hora estándar de Argentina|hora estándar del Atlántico|hora de Paraguay|hora estándar de Brasilia|hora estándar central|hora estándar del Atlántico|hora estándar de Brasilia|hora estándar central|hora estándar del Atlántico|hora estándar del Amazonas|hora estándar de Colombia|hora de las Montañas Rocosas|hora estándar de Argentina|\
    hora de las Montañas Rocosas|hora estándar del Amazonas|hora estándar oriental|hora de Venezuela|hora estándar de Argentina|hora de la Guayana Francesa|hora estándar oriental|hora central|hora estándar central|hora de las Montañas Rocosas|hora estándar oriental|hora estándar de Argentina|hora estándar central|hora de Chile|\
    hora estándar de las Montañas Rocosas|hora estándar del Amazonas|hora estándar del Atlántico|hora del meridiano de Greenwich|hora de Yukón|hora estándar de las Montañas Rocosas|hora de las Montañas Rocosas|hora oriental|hora estándar del Atlántico|hora de las Montañas Rocosas|Hora estándar de Acre|hora estándar central|\
    hora estándar de las Montañas Rocosas|hora estándar de Brasilia|hora del Atlántico|hora de Groenlandia occidental|hora del Atlántico|hora oriental|hora estándar del Atlántico|hora estándar del Atlántico|hora estándar central|hora de Ecuador|hora de Guyana|hora del Atlántico|hora de Cuba|hora estándar del Pacífico de México|hora central|\
    hora oriental|hora oriental|hora central|hora oriental|hora oriental|hora oriental|hora oriental|hora de las Montañas Rocosas|hora oriental|hora estándar oriental|hora estándar de Argentina|hora de Alaska|hora oriental|hora estándar del Atlántico|hora de Bolivia|hora estándar de Perú|hora del Pacífico|hora oriental|\
    hora estándar del Atlántico|hora estándar de Brasilia|hora estándar central|hora estándar del Amazonas|hora estándar del Atlántico|hora estándar del Atlántico|hora central|hora estándar del Pacífico de México|hora estándar de Argentina|hora central|hora estándar central|hora de Alaska|hora estándar central|hora de San Pedro y Miquelón|\
    hora del Atlántico|hora estándar central|hora estándar de Uruguay|hora estándar del Atlántico|hora oriental|hora oriental|hora de Alaska|hora estándar de Fernando de Noronha|hora central|hora central|hora central|hora central|hora estándar oriental|hora de Surinam|hora estándar de las Montañas Rocosas|hora oriental|\
    hora estándar del Atlántico|hora estándar del Amazonas|hora estándar del Atlántico|hora de Punta Arenas|hora central|hora estándar de Brasilia|hora estándar central|hora central|Hora estándar de Acre|hora estándar de Brasilia|hora de Chile|hora estándar del Atlántico|hora estándar de Brasilia|hora de Groenlandia oriental|hora de Alaska|\
    hora estándar del Atlántico|hora de Terranova|hora estándar del Atlántico|hora estándar del Atlántico|hora estándar del Atlántico|hora estándar del Atlántico|hora estándar central|hora estándar central|hora del Atlántico|hora del Pacífico|hora oriental|hora estándar del Atlántico|hora del Pacífico|hora de Yukón|hora central|\
    hora de Alaska|hora estándar de Australia occidental|hora de Davis|hora de Dumont-d’Urville|hora de Australia oriental|hora de Mawson|hora de Nueva Zelanda|hora de Palmer|hora de Rothera|hora de Syowa|hora de Troll|hora de Vostok|hora de Europa central|hora estándar de Arabia|hora de Kazajistán oriental|hora de Jordania|\
    hora estándar de Kamchatka|hora de Kazajistán occidental|hora de Kazajistán occidental|hora estándar de Turkmenistán|hora de Kazajistán occidental|hora estándar de Arabia|hora estándar de Arabia|hora estándar de Azerbaiyán|hora de Indochina|hora estándar de Krasnoyarsk|hora de Europa oriental|hora de Kirguistán|hora de Brunéi|\
    hora de India|hora estándar de Yakutsk|hora de India|hora de Siria|hora estándar de Bangladés|hora de Timor Oriental|hora estándar del Golfo|hora de Tayikistán|hora de Europa oriental|hora de Europa oriental|hora de Europa oriental|hora estándar de Hong Kong|hora estándar de Hovd|hora estándar de Irkutsk|hora de Indonesia occidental|\
    hora de Indonesia oriental|hora de Israel|hora de Afganistán|hora estándar de Kamchatka|hora estándar de Pakistán|hora de Nepal|hora estándar de Yakutsk|hora estándar de Krasnoyarsk|hora de Malasia|hora de Malasia|hora estándar de Arabia|hora estándar de China|hora estándar de Magadán|hora de Indonesia central|hora estándar de Filipinas|\
    hora estándar del Golfo|hora de Europa oriental|hora estándar de Krasnoyarsk|hora estándar de Krasnoyarsk|hora estándar de Omsk|hora de Kazajistán occidental|hora de Indochina|hora de Indonesia occidental|hora estándar de Corea|hora estándar de Arabia|hora de Kazajistán oriental|hora de Kazajistán occidental|hora de Myanmar (Birmania)|\
    hora estándar de Arabia|hora de Indochina|hora estándar de Magadán|hora estándar de Uzbekistán|hora estándar de Corea|hora estándar de China|hora de Singapur|hora estándar de Magadán|hora estándar de Taipéi|hora estándar de Uzbekistán|hora estándar de Georgia|hora estándar de Irán|hora de Bután|hora estándar de Japón|\
    hora estándar de Krasnoyarsk|hora estándar de Ulán Bator|hora de Ürümqi|hora estándar de Vladivostok|hora de Indochina|hora estándar de Vladivostok|hora estándar de Yakutsk|hora estándar de Ekaterimburgo|hora estándar de Armenia|hora de las Azores|hora del Atlántico|hora de Europa occidental|hora estándar de Cabo Verde|\
    hora de Europa occidental|hora de Europa occidental|hora del meridiano de Greenwich|hora de Georgia del Sur|hora del meridiano de Greenwich|hora estándar de las islas Malvinas|hora de Australia central|hora estándar de Australia oriental|hora de Australia central|hora estándar de Australia central|\
    hora estándar de Australia centroccidental|hora de Australia oriental|hora estándar de Australia oriental|hora de Lord Howe|hora de Australia oriental|hora estándar de Australia occidental|hora de Australia oriental|hora de Europa central|hora de Europa central|hora estándar de Samara|hora de Europa oriental|hora de Europa central|\
    hora de Europa central|hora de Europa central|hora de Europa central|hora de Europa oriental|hora de Europa central|hora de Europa central|hora de Europa oriental|hora de Europa central|hora de Irlanda|hora de Europa central|hora de Guernsey|hora de Europa oriental|hora de Isla de Man|Hora estándar de Turquía|hora de Jersey|\
    hora estándar de Europa oriental|hora de Europa oriental|hora estándar de Moscú|hora de Europa occidental|hora de Europa central|hora de Reino Unido|hora de Europa central|hora de Europa central|hora de Europa central|hora de Europa oriental|hora estándar de Moscú|hora de Europa central|hora estándar de Moscú|hora de Europa central|\
    hora de Europa central|hora de Europa central|hora de Europa central|hora de Europa oriental|hora de Europa central|hora estándar de Samara|hora de Europa central|hora de Europa central|hora estándar de Samara|hora estándar de Moscú|hora de Europa central|hora de Europa oriental|hora de Europa central|hora de Europa oriental|\
    hora de Europa central|hora estándar de Samara|hora de Europa central|hora de Europa central|hora de Europa central|hora de Europa oriental|hora estándar de Moscú|hora de Europa central|hora de Europa central|hora de Europa central|hora de África oriental|hora del Océano Índico|hora de la Isla de Navidad|hora de las Islas Cocos|\
    hora de África oriental|hora de las Tierras Australes y Antárticas Francesas|hora de Seychelles|hora de Maldivas|hora estándar de Mauricio|hora de África oriental|hora de Reunión|hora estándar de Apia|hora de Nueva Zelanda|hora de Bougainville|hora de Chatham|hora de la isla de Pascua|hora estándar de Vanuatu|hora de las islas Fénix|\
    hora de Tokelau|hora estándar de Fiyi|hora de Tuvalu|hora de Galápagos|hora de Gambier|hora de las Islas Salomón|hora de Chamorro|hora estándar de Hawái-Aleutianas|hora de las Espóradas Ecuatoriales|hora de Kosrae|hora de las Islas Marshall|hora de las Islas Marshall|hora de las islas Marquesas|hora estándar de Samoa|hora de Nauru|\
    hora de Niue|hora de la isla Norfolk|hora estándar de Nueva Caledonia|hora estándar de Samoa|hora de Palaos|hora de Pitcairn|hora de Pohnpei|hora de Papúa Nueva Guinea|hora estándar de las Islas Cook|hora de Chamorro|hora de Tahití|hora de las islas Gilbert|hora estándar de Tonga|hora de Chuuk|hora de la isla Wake|hora de Wallis y Futuna");

#[rustfmt::skip]
const ES_ES_US_NAMES: NamesData = NamesData {
    regions: &ES_NAMES_REGIONS_2,
    languages: &ES_NAMES_LANGUAGES_2,
    currencies: &ES_NAMES_CURRENCIES_2,
    language_dialects: &ES_NAMES_LANGUAGE_DIALECTS_1,
    utc_name: "hora universal coordinada",
    zones: &ES_NAMES_ZONES_2,
    ..ES_NAMES
};

#[rustfmt::skip]
pub(super) static ES_US: LocaleData = LocaleData { number: ES_ES_US_NUMBER, date: ES_ES_US_DATE, names: ES_ES_US_NAMES };
