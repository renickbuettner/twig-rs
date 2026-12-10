// Generated from ICU 78.3 (CLDR 48.0); do not edit.

use super::{
    CurrencyNames, CurrencySymbols, DateData, LanguageNames, LocaleData, LocaleNames, MonthNames, Names,
    NamesData, NumberData, RegionNames, WeekdayNames, ZoneNames,
};

#[rustfmt::skip]
static IT_NUMBER_CURRENCY_SYMBOLS: CurrencySymbols = CurrencySymbols::new(&[
    (7u16, "A$"), (25u16, "CA$"), (29u16, "CN¥"), (43u16, "€"),
    (46u16, "£"), (60u16, "₪"), (102u16, "NZ$"), (107u16, "₱"),
    (132u16, "฿"), (150u16, "FCFA"), (151u16, "EC$"), (152u16, "Cf"),
    (154u16, "F CFA"), (155u16, "CFPF"),
]);

#[rustfmt::skip]
const IT_NUMBER: NumberData = NumberData {
    decimal: ',',
    grouping: '.',
    minus: "-",
    infinity: "∞",
    nan: "NaN",
    percent_sign: "%",
    min_grouping_digits: 2u8,
    currency_decimal: ',',
    currency_grouping: '.',
    percent_positive: "{number}{percent}",
    percent_negative: "{minus}{number}{percent}",
    currency_positive: "{number} {currency}",
    currency_negative: "{minus}{number} {currency}",
    currency_symbols: &IT_NUMBER_CURRENCY_SYMBOLS,
};

#[rustfmt::skip]
const IT_DATE_MONTHS_FORMAT_WIDE: MonthNames = MonthNames::new([
    "gennaio", "febbraio", "marzo", "aprile",
    "maggio", "giugno", "luglio", "agosto",
    "settembre", "ottobre", "novembre", "dicembre",
]);

#[rustfmt::skip]
const IT_DATE_MONTHS_FORMAT_ABBREVIATED: MonthNames = MonthNames::new([
    "gen", "feb", "mar", "apr",
    "mag", "giu", "lug", "ago",
    "set", "ott", "nov", "dic",
]);

#[rustfmt::skip]
const IT_DATE_WEEKDAYS_WIDE: WeekdayNames = WeekdayNames::new([
    "domenica", "lunedì", "martedì", "mercoledì",
    "giovedì", "venerdì", "sabato",
]);

#[rustfmt::skip]
const IT_DATE_WEEKDAYS_ABBREVIATED: WeekdayNames = WeekdayNames::new([
    "dom", "lun", "mar", "mer",
    "gio", "ven", "sab",
]);

#[rustfmt::skip]
const IT_DATE_DATE_PATTERNS: [&str; 4] = ["dd'/'MM'/'yy", "d' 'MMM' 'yyyy", "d' 'MMMM' 'yyyy", "EEEE' 'd' 'MMMM' 'yyyy"];

#[rustfmt::skip]
const IT_DATE_TIME_PATTERNS: [&str; 4] = ["HH':'mm", "HH':'mm':'ss", "HH':'mm':'ss' 'z", "HH':'mm':'ss' 'zzzz"];

#[rustfmt::skip]
const IT_DATE_DATETIME_PATTERNS: [&str; 4] = ["{date}, {time}", "{date}, {time}", "{date} alle ore {time}", "{date} alle ore {time}"];

#[rustfmt::skip]
const IT_DATE: DateData = DateData {
    months_format_wide: IT_DATE_MONTHS_FORMAT_WIDE,
    months_format_abbreviated: IT_DATE_MONTHS_FORMAT_ABBREVIATED,
    months_standalone_wide: IT_DATE_MONTHS_FORMAT_WIDE,
    months_standalone_abbreviated: IT_DATE_MONTHS_FORMAT_ABBREVIATED,
    weekdays_wide: IT_DATE_WEEKDAYS_WIDE,
    weekdays_abbreviated: IT_DATE_WEEKDAYS_ABBREVIATED,
    first_weekday: 1u8,
    am: "AM",
    pm: "PM",
    date_patterns: IT_DATE_DATE_PATTERNS,
    flexible_am: "AM",
    flexible_pm: "PM",
    time_patterns: IT_DATE_TIME_PATTERNS,
    datetime_patterns: IT_DATE_DATETIME_PATTERNS,
};

#[rustfmt::skip]
static IT_NAMES_REGIONS: RegionNames = Names::new("Andorra|Emirati Arabi Uniti|Afghanistan|Antigua e Barbuda|Anguilla|Albania|Armenia|Angola|Antartide|Argentina|Samoa Americane|Austria|Australia|Aruba|Isole Åland|Azerbaigian|Bosnia ed Erzegovina|Barbados|Bangladesh|Belgio|Burkina Faso|Bulgaria|Bahrein|Burundi|Benin|Saint-Barthélemy|Bermuda|Brunei|Bolivia|Caraibi Olandesi|Brasile|Bahamas|\
    Bhutan|Isola Bouvet|Botswana|Bielorussia|Belize|Canada|Isole Cocos (Keeling)|Congo - Kinshasa|Repubblica Centrafricana|Congo-Brazzaville|Svizzera|Costa d’Avorio|Isole Cook|Cile|Camerun|Cina|Colombia|Costa Rica|Cuba|Capo Verde|Curaçao|Isola Christmas|Cipro|Cechia|Germania|Gibuti|Danimarca|Dominica|Repubblica Dominicana|Algeria|Ecuador|\
    Estonia|Egitto|Sahara Occidentale|Eritrea|Spagna|Etiopia|Finlandia|Figi|Isole Falkland|Micronesia|Isole Fær Øer|Francia|Gabon|Regno Unito|Grenada|Georgia|Guyana Francese|Guernsey|Ghana|Gibilterra|Groenlandia|Gambia|Guinea|Guadalupa|Guinea Equatoriale|Grecia|Georgia del Sud e Sandwich Australi|Guatemala|Guam|Guinea-Bissau|Guyana|\
    RAS di Hong Kong|Isole Heard e McDonald|Honduras|Croazia|Haiti|Ungheria|Indonesia|Irlanda|Israele|Isola di Man|India|Territorio Britannico dell’Oceano Indiano|Iraq|Iran|Islanda|Italia|Jersey|Giamaica|Giordania|Giappone|Kenya|Kirghizistan|Cambogia|Kiribati|Comore|Saint Kitts e Nevis|Corea del Nord|Corea del Sud|Kuwait|Isole Cayman|\
    Kazakistan|Laos|Libano|Saint Lucia|Liechtenstein|Sri Lanka|Liberia|Lesotho|Lituania|Lussemburgo|Lettonia|Libia|Marocco|Monaco|Moldavia|Montenegro|Saint Martin|Madagascar|Isole Marshall|Macedonia del Nord|Mali|Myanmar (Birmania)|Mongolia|RAS di Macao|Isole Marianne Settentrionali|Martinica|Mauritania|Montserrat|Malta|Mauritius|Maldive|\
    Malawi|Messico|Malaysia|Mozambico|Namibia|Nuova Caledonia|Niger|Isola Norfolk|Nigeria|Nicaragua|Paesi Bassi|Norvegia|Nepal|Nauru|Niue|Nuova Zelanda|Oman|Panama|Perù|Polinesia Francese|Papua Nuova Guinea|Filippine|Pakistan|Polonia|Saint-Pierre e Miquelon|Isole Pitcairn|Portorico|Territori Palestinesi|Portogallo|Palau|Paraguay|Qatar|\
    Riunione|Romania|Serbia|Russia|Ruanda|Arabia Saudita|Isole Salomone|Seychelles|Sudan|Svezia|Singapore|Sant’Elena|Slovenia|Svalbard e Jan Mayen|Slovacchia|Sierra Leone|San Marino|Senegal|Somalia|Suriname|Sud Sudan|São Tomé e Príncipe|El Salvador|Sint Maarten|Siria|Eswatini|Isole Turks e Caicos|Ciad|Terre Australi Francesi|Togo|Thailandia|\
    Tagikistan|Tokelau|Timor Est|Turkmenistan|Tunisia|Tonga|Turchia|Trinidad e Tobago|Tuvalu|Taiwan|Tanzania|Ucraina|Uganda|Isole Minori Esterne degli Stati Uniti|Stati Uniti|Uruguay|Uzbekistan|Città del Vaticano|Saint Vincent e Grenadine|Venezuela|Isole Vergini Britanniche|Isole Vergini Americane|Vietnam|Vanuatu|Wallis e Futuna|Samoa|Yemen|\
    Mayotte|Sudafrica|Zambia|Zimbabwe");

#[rustfmt::skip]
static IT_NAMES_LANGUAGES: LanguageNames = Names::new("afar|abcaso|avestan|afrikaans|akan|amarico|aragonese|arabo|assamese|avaro|aymara|azerbaigiano|baschiro|bielorusso|bulgaro|bhojpuri|bislama|bambara|bengalese|tibetano|bretone|bosniaco|catalano|ceceno|chamorro|corso|cree|ceco|slavo ecclesiastico|ciuvascio|gallese|danese|tedesco|divehi|dzongkha|ewe|greco|inglese|esperanto|spagnolo|estone|\
    basco|persiano|fulah|finlandese|figiano|faroese|francese|frisone occidentale|irlandese|gaelico scozzese|galiziano|guaraní|gujarati|mannese|hausa|ebraico|hindi|hiri motu|croato|creolo haitiano|ungherese|armeno|herero|interlingua|indonesiano|interlingue|igbo|sichuan yi|inupiak|indonesiano|ido|islandese|italiano|inuktitut|ebraico|giapponese|\
    yiddish|giavanese|giavanese|georgiano|kongo|kikuyu|kuanyama|kazako|groenlandese|khmer|kannada|coreano|kanuri|kashmiri|curdo|komi|cornico|kirghiso|latino|lussemburghese|ganda|limburghese|lingala|lao|lituano|luba-katanga|lettone|malgascio|marshallese|maori|macedone|malayalam|mongolo|rumeno|marathi|malese|maltese|birmano|nauru|\
    norvegese bokmål|ndebele del nord|nepalese|ndonga|olandese|norvegese nynorsk|norvegese|ndebele del sud|navajo|nyanja|occitano|ojibwa|oromo|odia|ossetico|punjabi|pali|polacco|pashto|portoghese|quechua|romancio|rundi|rumeno|russo|kinyarwanda|sanscrito|sardo|sindhi|sami del nord|sango|serbo (latino)|singalese|slovacco|sloveno|samoano|shona|\
    somalo|albanese|serbo|swati|sotho del sud|sundanese|svedese|swahili|tamil|telugu|tagico|thailandese|tigrino|turcomanno|filippino|tswana|tongano|turco|tsonga|tataro|akan|taitiano|uiguro|ucraino|urdu|uzbeco|venda|vietnamita|volapük|vallone|wolof|xhosa|yiddish|yoruba|zhuang|cinese|zulu");

#[rustfmt::skip]
static IT_NAMES_CURRENCIES: CurrencyNames = Names::new("dirham degli Emirati Arabi Uniti|afghani|lek albanese|dram armeno|fiorino delle Antille olandesi|kwanza angolano|peso argentino|dollaro australiano|fiorino di Aruba|manat azero|marco convertibile della Bosnia-Herzegovina|dollaro di Barbados|taka bangladese|lev bulgaro|dinaro del Bahrein|franco del Burundi|dollaro delle Bermuda|\
    dollaro del Brunei|boliviano|real brasiliano|dollaro delle Bahamas|ngultrum bhutanese|pula del Botswana|rublo bielorusso|dollaro del Belize|dollaro canadese|franco congolese|franco svizzero|peso cileno|yuan cinese|peso colombiano|colón costaricano|peso cubano convertibile|peso cubano|escudo capoverdiano|corona ceca|franco di Gibuti|\
    corona danese|peso dominicano|dinaro algerino|sterlina egiziana|nakfa eritreo|birr etiope|euro|dollaro delle Figi|sterlina delle Falkland|sterlina britannica|lari georgiano|cedi ghanese|sterlina di Gibilterra|dalasi gambiano|franco della Guinea|quetzal guatemalteco|dollaro della Guyana|dollaro di Hong Kong|lempira honduregna|kuna croata|\
    gourde haitiano|fiorino ungherese|rupia indonesiana|nuovo siclo israeliano|rupia indiana|dinaro iracheno|rial iraniano|corona islandese|dollaro giamaicano|dinaro giordano|yen giapponese|scellino keniota|som kirghiso|riel cambogiano|franco comoriano|won nordcoreano|won sudcoreano|dinaro kuwaitiano|dollaro delle Isole Cayman|tenge kazako|\
    kip laotiano|lira libanese|rupia di Sri Lanka|dollaro liberiano|loti del Lesotho|dinaro libico|dirham marocchino|leu moldavo|ariary malgascio|dinaro macedone|kyat di Myanmar|tugrik mongolo|pataca di Macao|ouguiya della Mauritania|rupia mauriziana|rufiyaa delle Maldive|kwacha malawiano|peso messicano|ringgit malese|metical mozambicano|\
    dollaro namibiano|naira nigeriana|córdoba nicaraguense|corona norvegese|rupia nepalese|dollaro neozelandese|rial omanita|balboa panamense|sol peruviano|kina papuana|peso filippino|rupia pakistana|zloty polacco|guaraní paraguayano|rial qatariano|leu rumeno|dinaro serbo|rublo russo|franco ruandese|riyal saudita|dollaro delle Isole Salomone|\
    rupia delle Seychelles|sterlina sudanese|corona svedese|dollaro di Singapore|sterlina di Sant’Elena|leone della Sierra Leone|leone della Sierra Leone (1964–2022)|scellino somalo|dollaro del Suriname|sterlina sud-sudanese|dobra di Sao Tomé e Príncipe|colón salvadoregno|lira siriana|lilangeni|baht thailandese|somoni tagiko|manat turkmeno|\
    dinaro tunisino|paʻanga tongano|lira turca|dollaro di Trinidad e Tobago|nuovo dollaro taiwanese|scellino della Tanzania|grivnia ucraina|scellino ugandese|dollaro statunitense|peso uruguayano|sum uzbeco|bolívar venezuelano|dong vietnamita|vatu di Vanuatu|tala samoano|franco CFA BEAC|dollaro dei Caraibi orientali|fiorino caraibico|\
    diritti speciali di incasso|franco CFA BCEAO|franco CFP|XSU|riyal yemenita|rand sudafricano|kwacha zambiano|Zimbabwe Gold|dollaro zimbabwiano (2009)");

#[rustfmt::skip]
static IT_NAMES_LANGUAGE_DIALECTS: LocaleNames = Names::new("bulgaro (Bulgaria)|catalano (Spagna)|ceco (Cechia)|danese (Danimarca)|tedesco austriaco|alto tedesco svizzero|tedesco (Germania)|greco (Grecia)|inglese britannico|inglese americano|spagnolo europeo|spagnolo messicano|spagnolo (Stati Uniti)|estone (Estonia)|finlandese (Finlandia)|francese (Belgio)|francese canadese|francese svizzero|\
    francese (Francia)|irlandese (Irlanda)|croato (Croazia)|ungherese (Ungheria)|islandese (Islanda)|italiano (Svizzera)|italiano (Italia)|giapponese (Giappone)|lituano (Lituania)|lettone (Lettonia)|maltese (Malta)|norvegese bokmål (Norvegia)|fiammingo|olandese (Paesi Bassi)|polacco (Polonia)|portoghese brasiliano|portoghese europeo|\
    rumeno (Romania)|russo (Russia)|slovacco (Slovacchia)|sloveno (Slovenia)|serbo (cirillico, Serbia)|serbo (latino)|svedese (Svezia)|turco (Turchia)|ucraino (Ucraina)|cinese (RAS di Hong Kong)|cinese semplificato|cinese (semplificato, Cina)|cinese tradizionale|cinese (tradizionale, RAS di Hong Kong)|cinese (tradizionale, RAS di Macao)|\
    cinese (tradizionale, Taiwan)|cinese (RAS di Macao)|cinese (Taiwan)");

#[rustfmt::skip]
static IT_NAMES_ZONES: ZoneNames = Names::new("Ora del meridiano di Greenwich|Ora del meridiano di Greenwich|Ora dell’Africa orientale|Ora standard dell’Europa centrale|Ora dell’Africa orientale|Ora del meridiano di Greenwich|Ora dell’Africa occidentale|Ora del meridiano di Greenwich|Ora del meridiano di Greenwich|Ora dell’Africa centrale|Ora dell’Africa occidentale|\
    Ora dell’Africa centrale|Ora dell’Europa orientale|Ora Marocco|Ora dell’Europa centrale|Ora del meridiano di Greenwich|Ora del meridiano di Greenwich|Ora dell’Africa orientale|Ora dell’Africa orientale|Ora dell’Africa occidentale|Ora Sahara Occidentale|Ora del meridiano di Greenwich|Ora dell’Africa centrale|Ora dell’Africa centrale|\
    Ora dell’Africa meridionale|Ora dell’Africa centrale|Ora dell’Africa orientale|Ora dell’Africa centrale|Ora dell’Africa centrale|Ora dell’Africa occidentale|Ora dell’Africa occidentale|Ora dell’Africa occidentale|Ora del meridiano di Greenwich|Ora dell’Africa occidentale|Ora dell’Africa centrale|Ora dell’Africa centrale|\
    Ora dell’Africa occidentale|Ora dell’Africa centrale|Ora dell’Africa meridionale|Ora dell’Africa meridionale|Ora dell’Africa orientale|Ora del meridiano di Greenwich|Ora dell’Africa orientale|Ora dell’Africa occidentale|Ora dell’Africa occidentale|Ora del meridiano di Greenwich|Ora del meridiano di Greenwich|Ora dell’Africa occidentale|\
    Ora del meridiano di Greenwich|Ora standard dell’Europa orientale|Ora standard dell’Europa centrale|Ora dell’Africa centrale|Ora delle isole Hawaii-Aleutine|Ora dell’Alaska|Ora standard dell’Atlantico|Ora standard dell’Atlantico|Ora standard di Brasilia|Ora standard dell’Argentina|Ora standard dell’Argentina|Ora standard dell’Argentina|\
    Ora standard dell’Argentina|Ora standard dell’Argentina|Ora standard dell’Argentina|Ora standard dell’Argentina|Ora standard dell’Atlantico|Ora del Paraguay|Ora standard di Brasilia|Ora standard centrale USA|Ora standard dell’Atlantico|Ora standard di Brasilia|Ora standard centrale USA|Ora standard dell’Atlantico|\
    Ora standard dell’Amazzonia|Ora standard della Colombia|Ora Montagne Rocciose USA|Ora standard dell’Argentina|Ora Montagne Rocciose USA|Ora standard dell’Amazzonia|Ora standard orientale USA|Ora del Venezuela|Ora standard dell’Argentina|Ora della Guiana francese|Ora standard orientale USA|Ora centrale USA|Ora standard centrale USA|\
    Ora Montagne Rocciose USA|Ora standard orientale USA|Ora standard dell’Argentina|Ora standard centrale USA|Ora del Cile|Ora standard Montagne Rocciose USA|Ora standard dell’Amazzonia|Ora standard dell’Atlantico|Ora del meridiano di Greenwich|Ora dello Yukon|Ora standard Montagne Rocciose USA|Ora Montagne Rocciose USA|Ora orientale USA|\
    Ora standard dell’Atlantico|Ora Montagne Rocciose USA|Ora Eirunepé|Ora standard centrale USA|Ora standard Montagne Rocciose USA|Ora standard di Brasilia|Ora dell’Atlantico|Ora della Groenlandia occidentale|Ora dell’Atlantico|Ora orientale USA|Ora standard dell’Atlantico|Ora standard dell’Atlantico|Ora standard centrale USA|\
    Ora dell’Ecuador|Ora della Guyana|Ora dell’Atlantico|Ora di Cuba|Ora standard del Pacifico (Messico)|Ora centrale USA|Ora orientale USA|Ora orientale USA|Ora centrale USA|Ora orientale USA|Ora orientale USA|Ora orientale USA|Ora orientale USA|Ora Montagne Rocciose USA|Ora orientale USA|Ora standard orientale USA|\
    Ora standard dell’Argentina|Ora dell’Alaska|Ora orientale USA|Ora standard dell’Atlantico|Ora della Bolivia|Ora standard del Perù|Ora del Pacifico USA|Ora orientale USA|Ora standard dell’Atlantico|Ora standard di Brasilia|Ora standard centrale USA|Ora standard dell’Amazzonia|Ora standard dell’Atlantico|Ora standard dell’Atlantico|\
    Ora centrale USA|Ora standard del Pacifico (Messico)|Ora standard dell’Argentina|Ora centrale USA|Ora standard centrale USA|Ora dell’Alaska|Ora standard centrale USA|Ora di Saint-Pierre e Miquelon|Ora dell’Atlantico|Ora standard centrale USA|Ora standard dell’Uruguay|Ora standard dell’Atlantico|Ora orientale USA|Ora orientale USA|\
    Ora dell’Alaska|Ora standard di Fernando de Noronha|Ora centrale USA|Ora centrale USA|Ora centrale USA|Ora centrale USA|Ora standard orientale USA|Ora del Suriname|Ora standard Montagne Rocciose USA|Ora orientale USA|Ora standard dell’Atlantico|Ora standard dell’Amazzonia|Ora standard dell’Atlantico|Ora Punta Arenas|Ora centrale USA|\
    Ora standard di Brasilia|Ora standard centrale USA|Ora centrale USA|Ora Rio Branco|Ora standard di Brasilia|Ora del Cile|Ora standard dell’Atlantico|Ora standard di Brasilia|Ora della Groenlandia orientale|Ora dell’Alaska|Ora standard dell’Atlantico|Ora di Terranova|Ora standard dell’Atlantico|Ora standard dell’Atlantico|\
    Ora standard dell’Atlantico|Ora standard dell’Atlantico|Ora standard centrale USA|Ora standard centrale USA|Ora dell’Atlantico|Ora del Pacifico USA|Ora orientale USA|Ora standard dell’Atlantico|Ora del Pacifico USA|Ora dello Yukon|Ora centrale USA|Ora dell’Alaska|Ora standard dell’Australia occidentale|Ora di Davis|\
    Ora di Dumont-d’Urville|Ora dell’Australia orientale|Ora di Mawson|Ora della Nuova Zelanda|Ora Palmer|Ora di Rothera|Ora di Syowa|Ora Troll|Ora di Vostok|Ora dell’Europa centrale|Ora standard araba|Ora del Kazakistan orientale|Ora Giordania|Ora standard di Petropavlovsk-Kamchatski|Ora del Kazakistan occidentale|\
    Ora del Kazakistan occidentale|Ora standard del Turkmenistan|Ora del Kazakistan occidentale|Ora standard araba|Ora standard araba|Ora standard dell’Azerbaigian|Ora dell’Indocina|Ora standard di Krasnoyarsk|Ora dell’Europa orientale|Ora del Kirghizistan|Ora del Brunei Darussalam|Ora standard dell’India|Ora standard di Yakutsk|\
    Ora standard dell’India|Ora Siria|Ora standard del Bangladesh|Ora di Timor Est|Ora del Golfo|Ora del Tagikistan|Ora dell’Europa orientale|Ora dell’Europa orientale|Ora dell’Europa orientale|Ora standard di Hong Kong|Ora standard di Hovd|Ora standard di Irkutsk|Ora dell’Indonesia occidentale|Ora dell’Indonesia orientale|Ora di Israele|\
    Ora dell’Afghanistan|Ora standard di Petropavlovsk-Kamchatski|Ora standard del Pakistan|Ora del Nepal|Ora standard di Yakutsk|Ora standard di Krasnoyarsk|Ora della Malesia|Ora della Malesia|Ora standard araba|Ora standard della Cina|Ora standard di Magadan|Ora dell’Indonesia centrale|Ora standard delle Filippine|Ora del Golfo|\
    Ora dell’Europa orientale|Ora standard di Krasnoyarsk|Ora standard di Krasnoyarsk|Ora standard di Omsk|Ora del Kazakistan occidentale|Ora dell’Indocina|Ora dell’Indonesia occidentale|Ora standard coreana|Ora standard araba|Ora del Kazakistan orientale|Ora del Kazakistan occidentale|Ora della Birmania|Ora standard araba|Ora dell’Indocina|\
    Ora standard di Magadan|Ora standard dell’Uzbekistan|Ora standard coreana|Ora standard della Cina|Ora di Singapore|Ora standard di Magadan|Ora standard di Taipei|Ora standard dell’Uzbekistan|Ora standard della Georgia|Ora standard dell’Iran|Ora del Bhutan|Ora standard del Giappone|Ora standard di Krasnoyarsk|Ora standard di Ulan Bator|\
    Ora Ürümqi|Ora standard di Vladivostok|Ora dell’Indocina|Ora standard di Vladivostok|Ora standard di Yakutsk|Ora standard di Ekaterinburg|Ora standard dell’Armenia|Ora delle Azzorre|Ora dell’Atlantico|Ora dell’Europa occidentale|Ora standard di Capo Verde|Ora dell’Europa occidentale|Ora dell’Europa occidentale|\
    Ora del meridiano di Greenwich|Ora della Georgia del Sud|Ora del meridiano di Greenwich|Ora standard delle Isole Falkland|Ora dell’Australia centrale|Ora standard dell’Australia orientale|Ora dell’Australia centrale|Ora standard dell’Australia centrale|Ora standard dell’Australia centroccidentale|Ora dell’Australia orientale|\
    Ora standard dell’Australia orientale|Ora di Lord Howe|Ora dell’Australia orientale|Ora standard dell’Australia occidentale|Ora dell’Australia orientale|Ora dell’Europa centrale|Ora dell’Europa centrale|Ora standard di Samara|Ora dell’Europa orientale|Ora dell’Europa centrale|Ora dell’Europa centrale|Ora dell’Europa centrale|\
    Ora dell’Europa centrale|Ora dell’Europa orientale|Ora dell’Europa centrale|Ora dell’Europa centrale|Ora dell’Europa orientale|Ora dell’Europa centrale|Ora Irlanda|Ora dell’Europa centrale|Ora Guernsey|Ora dell’Europa orientale|Ora Isola di Man|Ora Turchia|Ora Jersey|Ora standard dell’Europa orientale|Ora dell’Europa orientale|\
    Ora standard di Mosca|Ora dell’Europa occidentale|Ora dell’Europa centrale|Ora Regno Unito|Ora dell’Europa centrale|Ora dell’Europa centrale|Ora dell’Europa centrale|Ora dell’Europa orientale|Ora standard di Mosca|Ora dell’Europa centrale|Ora standard di Mosca|Ora dell’Europa centrale|Ora dell’Europa centrale|Ora dell’Europa centrale|\
    Ora dell’Europa centrale|Ora dell’Europa orientale|Ora dell’Europa centrale|Ora standard di Samara|Ora dell’Europa centrale|Ora dell’Europa centrale|Ora standard di Samara|Ora standard di Mosca|Ora dell’Europa centrale|Ora dell’Europa orientale|Ora dell’Europa centrale|Ora dell’Europa orientale|Ora dell’Europa centrale|\
    Ora standard di Samara|Ora dell’Europa centrale|Ora dell’Europa centrale|Ora dell’Europa centrale|Ora dell’Europa orientale|Ora standard di Mosca|Ora dell’Europa centrale|Ora dell’Europa centrale|Ora dell’Europa centrale|Ora dell’Africa orientale|Ora dell’Oceano Indiano|Ora dell’Isola Christmas|Ora delle Isole Cocos|\
    Ora dell’Africa orientale|Ora delle Terre australi e antartiche francesi|Ora delle Seychelles|Ora delle Maldive|Ora standard delle Mauritius|Ora dell’Africa orientale|Ora di Riunione|Ora standard di Apia|Ora della Nuova Zelanda|Ora Bougainville|Ora delle Chatham|Ora dell’Isola di Pasqua|Ora standard del Vanuatu|\
    Ora delle Isole della Fenice|Ora di Tokelau|Ora standard delle Figi|Ora di Tuvalu|Ora delle Galapagos|Ora di Gambier|Ora delle Isole Salomone|Ora di Chamorro|Ora standard delle Isole Hawaii-Aleutine|Ora delle Sporadi equatoriali|Ora del Kosrae|Ora delle Isole Marshall|Ora delle Isole Marshall|Ora delle Marchesi|Ora standard di Samoa|\
    Ora di Nauru|Ora di Niue|Ora delle Isole Norfolk|Ora standard della Nuova Caledonia|Ora standard di Samoa|Ora di Palau|Ora delle Pitcairn|Ora di Pohnpei|Ora della Papua Nuova Guinea|Ora standard delle isole Cook|Ora di Chamorro|Ora di Tahiti|Ora delle isole Gilbert|Ora standard di Tonga|Ora del Chuuk|Ora dell’Isola di Wake|\
    Ora di Wallis e Futuna");

#[rustfmt::skip]
const IT_NAMES: NamesData = NamesData {
    regions: &IT_NAMES_REGIONS,
    languages: &IT_NAMES_LANGUAGES,
    currencies: &IT_NAMES_CURRENCIES,
    language_dialects: &IT_NAMES_LANGUAGE_DIALECTS,
    locale_pattern: "{0} ({1})",
    utc_name: "Tempo coordinato universale",
    gmt_positive: "GMT+{hour}:{minute}",
    gmt_negative: "GMT-{hour}:{minute}",
    zones: &IT_NAMES_ZONES,
    gmt_zero: "GMT+00:00",
};

#[rustfmt::skip]
const IT_BASE: LocaleData = LocaleData { number: IT_NUMBER, date: IT_DATE, names: IT_NAMES };

#[rustfmt::skip]
pub(super) static IT: LocaleData = IT_BASE;

#[rustfmt::skip]
const IT_IT_CH_NUMBER: NumberData = NumberData {
    decimal: '.',
    grouping: '\'',
    currency_decimal: '.',
    currency_grouping: '\'',
    currency_positive: "{currency} {number}",
    currency_negative: "{currency}{minus}{number}",
    ..IT_NUMBER
};

#[rustfmt::skip]
const IT_DATE_DATE_PATTERNS_1: [&str; 4] = ["dd'.'MM'.'yy", "d' 'MMM' 'yyyy", "d' 'MMMM' 'yyyy", "EEEE', 'd' 'MMMM' 'yyyy"];

#[rustfmt::skip]
const IT_IT_CH_DATE: DateData = DateData {
    date_patterns: IT_DATE_DATE_PATTERNS_1,
    ..IT_DATE
};

#[rustfmt::skip]
pub(super) static IT_CH: LocaleData = LocaleData { number: IT_IT_CH_NUMBER, date: IT_IT_CH_DATE, ..IT_BASE };
