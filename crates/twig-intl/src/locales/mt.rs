// Generated from ICU 78.3 (CLDR 48.0); do not edit.

use super::{
    CurrencyNames, CurrencySymbols, DateData, LanguageNames, LocaleData, LocaleNames, MonthNames, Names,
    NamesData, NumberData, RegionNames, WeekdayNames, ZoneNames,
};

#[rustfmt::skip]
static MT_NUMBER_CURRENCY_SYMBOLS: CurrencySymbols = CurrencySymbols::new(&[
    (7u16, "A$"), (19u16, "R$"), (25u16, "CA$"), (29u16, "CN¥"),
    (43u16, "€"), (46u16, "£"), (54u16, "HK$"), (60u16, "₪"),
    (61u16, "₹"), (67u16, "JP¥"), (73u16, "₩"), (94u16, "MX$"),
    (102u16, "NZ$"), (139u16, "NT$"), (143u16, "US$"), (147u16, "₫"),
    (150u16, "FCFA"), (151u16, "EC$"), (152u16, "Cg."), (154u16, "F CFA"),
    (155u16, "CFPF"),
]);

#[rustfmt::skip]
const MT_NUMBER: NumberData = NumberData {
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
    currency_symbols: &MT_NUMBER_CURRENCY_SYMBOLS,
};

#[rustfmt::skip]
const MT_DATE_MONTHS_FORMAT_WIDE: MonthNames = MonthNames::new([
    "Jannar", "Frar", "Marzu", "April",
    "Mejju", "Ġunju", "Lulju", "Awwissu",
    "Settembru", "Ottubru", "Novembru", "Diċembru",
]);

#[rustfmt::skip]
const MT_DATE_MONTHS_FORMAT_ABBREVIATED: MonthNames = MonthNames::new([
    "Jan", "Fra", "Mar", "Apr",
    "Mej", "Ġun", "Lul", "Aww",
    "Set", "Ott", "Nov", "Diċ",
]);

#[rustfmt::skip]
const MT_DATE_WEEKDAYS_WIDE: WeekdayNames = WeekdayNames::new([
    "Il-Ħadd", "It-Tnejn", "It-Tlieta", "L-Erbgħa",
    "Il-Ħamis", "Il-Ġimgħa", "Is-Sibt",
]);

#[rustfmt::skip]
const MT_DATE_WEEKDAYS_ABBREVIATED: WeekdayNames = WeekdayNames::new([
    "Ħad", "Tne", "Tli", "Erb",
    "Ħam", "Ġim", "Sib",
]);

#[rustfmt::skip]
const MT_DATE_DATE_PATTERNS: [&str; 4] = ["dd'/'MM'/'yyyy", "dd' 'MMM' 'yyyy", "d' ta’ 'MMMM' 'yyyy", "EEEE', 'd' ta’ 'MMMM' 'yyyy"];

#[rustfmt::skip]
const MT_DATE_TIME_PATTERNS: [&str; 4] = ["HH':'mm", "HH':'mm':'ss", "HH':'mm':'ss' 'z", "HH':'mm':'ss' 'zzzz"];

#[rustfmt::skip]
const MT_DATE_DATETIME_PATTERNS: [&str; 4] = ["{date} {time}", "{date} {time}", "{date} {time}", "{date} {time}"];

#[rustfmt::skip]
const MT_DATE: DateData = DateData {
    months_format_wide: MT_DATE_MONTHS_FORMAT_WIDE,
    months_format_abbreviated: MT_DATE_MONTHS_FORMAT_ABBREVIATED,
    months_standalone_wide: MT_DATE_MONTHS_FORMAT_WIDE,
    months_standalone_abbreviated: MT_DATE_MONTHS_FORMAT_ABBREVIATED,
    weekdays_wide: MT_DATE_WEEKDAYS_WIDE,
    weekdays_abbreviated: MT_DATE_WEEKDAYS_ABBREVIATED,
    first_weekday: 0u8,
    am: "AM",
    pm: "PM",
    date_patterns: MT_DATE_DATE_PATTERNS,
    flexible_am: "AM",
    flexible_pm: "PM",
    time_patterns: MT_DATE_TIME_PATTERNS,
    datetime_patterns: MT_DATE_DATETIME_PATTERNS,
};

#[rustfmt::skip]
static MT_NAMES_REGIONS: RegionNames = Names::new("Andorra|l-Emirati Għarab Magħquda|l-Afganistan|Antigua u Barbuda|Anguilla|l-Albanija|l-Armenja|l-Angola|l-Antartika|l-Arġentina|is-Samoa Amerikana|l-Awstrija|l-Awstralja|Aruba|il-Gżejjer Aland|l-Ażerbajġan|il-Bożnija-Ħerzegovina|Barbados|il-Bangladesh|il-Belġju|il-Burkina Faso|il-Bulgarija|il-Bahrain|il-Burundi|il-Benin|Saint Barthélemy|\
    Bermuda|il-Brunei|il-Bolivja|in-Netherlands tal-Karibew|Il-Brażil|il-Bahamas|il-Bhutan|Gżira Bouvet|il-Botswana|il-Belarussja|il-Belize|il-Kanada|Gżejjer Cocos (Keeling)|ir-Repubblika Demokratika tal-Kongo|ir-Repubblika Ċentru-Afrikana|il-Kongo - Brazzaville|l-Iżvizzera|il-Kosta tal-Avorju|Gżejjer Cook|iċ-Ċili|il-Kamerun|iċ-Ċina|\
    il-Kolombja|il-Costa Rica|Kuba|Cape Verde|Curaçao|il-Gżira Christmas|Ċipru|ir-Repubblika Ċeka|il-Ġermanja|il-Djibouti|id-Danimarka|Dominica|ir-Repubblika Dominicana|l-Alġerija|l-Ekwador|l-Estonja|l-Eġittu|is-Saħara tal-Punent|l-Eritrea|Spanja|l-Etjopja|il-Finlandja|Fiġi|il-Gżejjer Falkland|il-Mikroneżja|il-Gżejjer Faeroe|Franza|il-Gabon|\
    ir-Renju Unit|Grenada|il-Georgia|il-Guyana Franċiża|Guernsey|il-Ghana|Ġibiltà|Greenland|il-Gambja|il-Guinea|Guadeloupe|il-Guinea Ekwatorjali|il-Greċja|il-Georgia tan-Nofsinhar u l-Gżejjer Sandwich tan-Nofsinhar|il-Gwatemala|Guam|il-Guinea-Bissau|il-Guyana|ir-Reġjun Amministrattiv Speċjali ta’ Hong Kong tar-Repubblika tal-Poplu taċ-Ċina|\
    il-Gżejjer Heard u l-Gżejjer McDonald|il-Honduras|il-Kroazja|il-Haiti|l-Ungerija|l-Indoneżja|l-Irlanda|Iżrael|Isle of Man|l-Indja|IO|l-Iraq|l-Iran|l-Iżlanda|l-Italja|Jersey|il-Ġamajka|il-Ġordan|il-Ġappun|il-Kenja|il-Kirgiżistan|il-Kambodja|Kiribati|Comoros|Saint Kitts u Nevis|il-Korea ta’ Fuq|il-Korea t’Isfel|il-Kuwajt|il-Gżejjer Cayman|\
    il-Każakistan|il-Laos|il-Libanu|Saint Lucia|il-Liechtenstein|is-Sri Lanka|il-Liberja|il-Lesoto|il-Litwanja|il-Lussemburgu|il-Latvja|il-Libja|il-Marokk|Monaco|il-Moldova|il-Montenegro|Saint Martin|Madagascar|Gżejjer Marshall|il-Maċedonja ta’ Fuq|il-Mali|il-Myanmar/Burma|il-Mongolja|\
    ir-Reġjun Amministrattiv Speċjali tal-Macao tar-Repubblika tal-Poplu taċ-Ċina|Ġżejjer Mariana tat-Tramuntana|Martinique|il-Mauritania|Montserrat|Malta|Mauritius|il-Maldivi|il-Malawi|il-Messiku|il-Malasja|il-Mozambique|in-Namibja|New Caledonia|in-Niġer|Gżira Norfolk|in-Niġerja|in-Nikaragwa|in-Netherlands|in-Norveġja|in-Nepal|Nauru|Niue|\
    New Zealand|l-Oman|il-Panama|il-Perù|Polineżja Franċiża|Papua New Guinea|il-Filippini|il-Pakistan|il-Polonja|Saint Pierre u Miquelon|Gżejjer Pitcairn|Puerto Rico|it-Territorji Palestinjani|il-Portugall|Palau|il-Paragwaj|il-Qatar|Réunion|ir-Rumanija|is-Serbja|ir-Russja|ir-Rwanda|l-Arabja Sawdija|il-Gżejjer Solomon|is-Seychelles|is-Sudan|\
    l-Iżvezja|Singapore|Saint Helena|is-Slovenja|Svalbard u Jan Mayen|is-Slovakkja|Sierra Leone|San Marino|is-Senegal|is-Somalja|is-Suriname|is-Sudan t’Isfel|São Tomé u Príncipe|El Salvador|Sint Maarten|is-Sirja|l-Eswatini|il-Gżejjer Turks u Caicos|iċ-Chad|It-Territorji Franċiżi tan-Nofsinhar|it-Togo|it-Tajlandja|it-Taġikistan|it-Tokelau|\
    Timor Leste|it-Turkmenistan|it-Tuneżija|Tonga|it-Turkija|Trinidad u Tobago|Tuvalu|it-Tajwan|it-Tanzanija|l-Ukrajna|l-Uganda|Il-Gżejjer Minuri Mbiegħda tal-Istati Uniti|l-Istati Uniti|l-Urugwaj|l-Użbekistan|l-Istat tal-Belt tal-Vatikan|Saint Vincent u l-Grenadini|il-Venezwela|il-Gżejjer Verġni Brittaniċi|il-Gżejjer Verġni tal-Istati Uniti|\
    il-Vjetnam|Vanuatu|Wallis u Futuna|Samoa|il-Jemen|Mayotte|l-Afrika t’Isfel|iż-Żambja|iż-Żimbabwe");

#[rustfmt::skip]
static MT_NAMES_LANGUAGES: LanguageNames = Names::new("Afar|Abkażjan|Avestan|Afrikans|Akan|Amhariku|Aragoniż|Għarbi|Assamiż|Avarik|Aymara|Ażerbajġani|Bashkir|Belarussu|Bulgaru|Bhojpuri|Bislama|Bambara|Bengali|Tibetjan|Breton|Bożnijaku|Katalan|Chechen|Chamorro|Korsiku|Cree|Ċek|Slaviku tal-Knisja|Chuvash|Welsh|Daniż|Ġermaniż|Divehi|Dzongkha|Ewe|Grieg|Ingliż|Esperanto|Spanjol|Estonjan|Bask|\
    Persjan|Fulah|Finlandiż|Fiġjan|Faroese|Franċiż|Frisian tal-Punent|Irlandiż|Galliku Skoċċiż|Galiċjan|Guarani|Gujarati|Manx|Hausa|Ebrajk|Hindi|Hiri Motu|Kroat|Creole ta’ Haiti|Ungeriż|Armen|Herero|Interlingua|Indoneżjan|Interlingue|Igbo|Sichuan Yi|Inupjak|Indoneżjan|Ido|Iżlandiż|Taljan|Inuktitut|Ebrajk|Ġappuniż|Yiddish|Ġavaniż|Ġavaniż|\
    Ġorġjan|Kongo|Kikuju|Kuanyama|Każak|Kalallisut|Khmer|Kannada|Korean|Kanuri|Kashmiri|Kurd|Komi|Korniku|Kirgiż|Latin|Lussemburgiż|Ganda|Limburgish|Lingaljan|Laosjan|Litwan|Luba-Katanga|Latvjan|Malagasy|Marshalljaniż|Maori|Maċedonjan|Malayalam|Mongoljan|Rumen|Marathi|Malay|Malti|Burmiż|Naurujan|Bokmal Norveġiż|Ndebeli tat-Tramuntana|Nepaliż|\
    Ndonga|Olandiż|Ninorsk Norveġiż|Norveġiż|Ndebele tan-Nofsinhar|Navajo|Nyanja|Oċċitan|Oġibwa|Oromo|Odia|Ossettiku|Punjabi|Pali|Pollakk|Pashto|Portugiż|Quechua|Romanz|Rundi|Rumen|Russu|Kinjarwanda|Sanskrit|Sardinjan|Sindhi|Sami tat-Tramuntana|Sango|Serb (Latin)|Sinhala|Slovakk|Sloven|Samoan|Shona|Somali|Albaniż|Serb|Swati|\
    Soto tan-Nofsinhar|Sundaniż|Żvediż|Swahili|Tamil|Telugu|Taġik|Tajlandiż|Tigrinya|Turkmeni|Filippin|Tswana|Tongan|Tork|Tsonga|Tatar|Akan|Taħitjan|Uyghur|Ukren|Urdu|Uzbek|Venda|Vjetnamiż|Volapuk|Walloon|Wolof|Xhosa|Yiddish|Yoruba|Zhuang|Ċiniż|Zulu");

#[rustfmt::skip]
static MT_NAMES_CURRENCIES: CurrencyNames = Names::new("AED|AFN|ALL|AMD|ANG|AOA|ARS|AUD|AWG|AZN|BAM|BBD|BDT|BGN|BHD|BIF|BMD|BND|BOB|BRL|BSD|BTN|BWP|BYN|BZD|CAD|CDF|CHF|CLP|CNY|COP|CRC|CUC|CUP|CVE|CZK|DJF|DKK|DOP|DZD|EGP|ERN|ETB|ewro|FJD|FKP|GBP|GEL|GHS|GIP|GMD|GNF|GTQ|GYD|HKD|HNL|HRK|HTG|HUF|IDR|ILS|INR|IQD|IRR|ISK|JMD|JOD|JPY|KES|KGS|KHR|KMF|KPW|KRW|KWD|KYD|KZT|LAK|LBP|LKR|LRD|LSL|LYD|MAD|\
    MDL|MGA|MKD|MMK|MNT|MOP|MRU|MUR|MVR|MWK|MXN|MYR|MZN|NAD|NGN|NIO|NOK|NPR|NZD|OMR|PAB|PEN|PGK|PHP|PKR|PLN|PYG|QAR|RON|RSD|RUB|RWF|SAR|SBD|SCR|SDG|SEK|SGD|SHP|SLE|SLL|SOS|SRD|SSP|STN|SVC|SYP|SZL|THB|TJS|TMT|TND|TOP|TRY|TTD|TWD|TZS|UAH|UGX|USD|UYU|UZS|VES|VND|VUV|WST|XAF|XCD|XCG|XDR|XOF|XPF|XSU|YER|ZAR|ZMW|ZWG|ZWL");

#[rustfmt::skip]
static MT_NAMES_LANGUAGE_DIALECTS: LocaleNames = Names::new("Bulgaru (il-Bulgarija)|Katalan (Spanja)|Ċek (ir-Repubblika Ċeka)|Daniż (id-Danimarka)|Ġermaniż Awstrijak|Ġermaniż Żvizzeru|Ġermaniż (il-Ġermanja)|Grieg (il-Greċja)|Ingliż Brittaniku|Ingliż Amerikan|Spanjol Ewropew|Spanjol tal-Messiku|Spanjol (l-Istati Uniti)|Estonjan (l-Estonja)|Finlandiż (il-Finlandja)|Franċiż (il-Belġju)|\
    Franċiż Kanadiż|Franċiż Żvizzeru|Franċiż (Franza)|Irlandiż (l-Irlanda)|Kroat (il-Kroazja)|Ungeriż (l-Ungerija)|Iżlandiż (l-Iżlanda)|Taljan (l-Iżvizzera)|Taljan (l-Italja)|Ġappuniż (il-Ġappun)|Litwan (il-Litwanja)|Latvjan (il-Latvja)|Malti (Malta)|Bokmal Norveġiż (in-Norveġja)|Fjamming|Olandiż (in-Netherlands)|Pollakk (il-Polonja)|\
    Portugiż tal-Brażil|Portugiż Ewropew|Rumen (ir-Rumanija)|Russu (ir-Russja)|Slovakk (is-Slovakkja)|Sloven (is-Slovenja)|Serb (Ċirilliku, is-Serbja)|Serb (Latin)|Żvediż (l-Iżvezja)|Tork (it-Turkija)|Ukren (l-Ukrajna)|Ċiniż (ir-Reġjun Amministrattiv Speċjali ta’ Hong Kong tar-Repubblika tal-Poplu taċ-Ċina)|Ċiniż Simplifikat|\
    Ċiniż (Simplifikat, iċ-Ċina)|Ċiniż Tradizzjonali|Ċiniż (Tradizzjonali, ir-Reġjun Amministrattiv Speċjali ta’ Hong Kong tar-Repubblika tal-Poplu taċ-Ċina)|Ċiniż (Tradizzjonali, ir-Reġjun Amministrattiv Speċjali tal-Macao tar-Repubblika tal-Poplu taċ-Ċina)|Ċiniż (Tradizzjonali, it-Tajwan)|\
    Ċiniż (ir-Reġjun Amministrattiv Speċjali tal-Macao tar-Repubblika tal-Poplu taċ-Ċina)|Ċiniż (it-Tajwan)");

#[rustfmt::skip]
static MT_NAMES_ZONES: ZoneNames = Names::new("Greenwich Mean Time|Greenwich Mean Time|Ħin ta’ l-Etjopja|Ħin Ċentrali Ewropew Standard|Ħin ta’ l-Eritrea|Greenwich Mean Time|Ħin ta’ ir-Repubblika Ċentru-Afrikana|Greenwich Mean Time|Greenwich Mean Time|Ħin ta’ il-Malawi|Ħin ta’ il-Kongo - Brazzaville|Ħin ta’ il-Burundi|Ħin ta’ l-Eġittu|Ħin ta’ il-Marokk|Ħin Ċentrali Ewropew|\
    Greenwich Mean Time|Greenwich Mean Time|Ħin ta’ it-Tanzanija|Ħin ta’ il-Djibouti|Ħin ta’ il-Kamerun|Ħin ta’ is-Saħara tal-Punent|Greenwich Mean Time|Ħin ta’ il-Botswana|Ħin ta’ iż-Żimbabwe|Ħin ta’ l-Afrika t’Isfel|Ħin ta’ is-Sudan t’Isfel|Ħin ta’ l-Uganda|Ħin ta’ is-Sudan|Ħin ta’ ir-Rwanda|Ħin ta’ Kinshasa|Ħin ta’ in-Niġerja|\
    Ħin ta’ il-Gabon|Greenwich Mean Time|Ħin ta’ l-Angola|Ħin ta’ Lubumbashi|Ħin ta’ iż-Żambja|Ħin ta’ il-Guinea Ekwatorjali|Ħin ta’ il-Mozambique|Ħin ta’ il-Lesoto|Ħin ta’ l-Eswatini|Ħin ta’ is-Somalja|Greenwich Mean Time|Ħin ta’ il-Kenja|Ħin ta’ iċ-Chad|Ħin ta’ in-Niġer|Greenwich Mean Time|Greenwich Mean Time|Ħin ta’ il-Benin|\
    Greenwich Mean Time|Ħin ta’ il-Libja|Ħin Ċentrali Ewropew Standard|Ħin ta’ in-Namibja|Ħin ta’ Adak|Ħin ta’ Anchorage|Ħin ta’ Anguilla|Ħin ta’ Antigua u Barbuda|Ħin ta’ Araguaína|Ħin ta’ La Rioja|Ħin ta’ Río Gallegos|Ħin ta’ Salta|Ħin ta’ San Juan|Ħin ta’ San Luis|Ħin ta’ Tucumán|Ħin ta’ Ushuaia|Ħin ta’ Aruba|Ħin ta’ il-Paragwaj|\
    Ħin ta’ Bahia|Ħin ta’ Bahía de Banderas|Ħin ta’ Barbados|Ħin ta’ Belém|Ħin ta’ il-Belize|Ħin ta’ Blanc-Sablon|Ħin ta’ Boa Vista|Ħin ta’ il-Kolombja|Ħin ta’ Boise|Ħin ta’ Buenos Aires|Ħin ta’ Cambridge Bay|Ħin ta’ Campo Grande|Ħin ta’ Cancún|Ħin ta’ il-Venezwela|Ħin ta’ Catamarca|Ħin ta’ il-Guyana Franċiża|Ħin ta’ il-Gżejjer Cayman|\
    Ħin ta’ Chicago|Ħin ta’ Chihuahua|Ħin ta’ Ciudad Juárez|Ħin ta’ Atikokan|Ħin ta’ Córdoba|Ħin ta’ il-Costa Rica|Ħin ta’ Coyhaique|Ħin ta’ Creston|Ħin ta’ Cuiabá|Ħin ta’ Curaçao|Greenwich Mean Time|Ħin ta’ Dawson|Ħin ta’ Dawson Creek|Ħin ta’ Denver|Ħin ta’ Detroit|Ħin ta’ Dominica|Ħin ta’ Edmonton|Ħin ta’ Eirunepé|Ħin ta’ El Salvador|\
    Ħin ta’ Fort Nelson|Ħin ta’ Fortaleza|Ħin ta’ Glace Bay|Ħin ta’ Nuuk|Ħin ta’ Goose Bay|Ħin ta’ il-Gżejjer Turks u Caicos|Ħin ta’ Grenada|Ħin ta’ Guadeloupe|Ħin ta’ il-Gwatemala|Ħin ta’ l-Ekwador|Ħin ta’ il-Guyana|Ħin ta’ Halifax|Ħin ta’ Kuba|Ħin ta’ Hermosillo|Ħin ta’ Knox, Indiana|Ħin ta’ Marengo, Indiana|Ħin ta’ Petersburg, Indiana|\
    Ħin ta’ Tell City, Indiana|Ħin ta’ Vevay, Indiana|Ħin ta’ Vincennes, Indiana|Ħin ta’ Winamac, Indiana|Ħin ta’ Indianapolis|Ħin ta’ Inuvik|Ħin ta’ Iqaluit|Ħin ta’ il-Ġamajka|Ħin ta’ Jujuy|Ħin ta’ Juneau|Ħin ta’ Monticello, Kentucky|Ħin ta’ in-Netherlands tal-Karibew|Ħin ta’ il-Bolivja|Ħin ta’ il-Perù|Ħin ta’ Los Angeles|Ħin ta’ Louisville|\
    Ħin ta’ Sint Maarten|Ħin ta’ Maceió|Ħin ta’ in-Nikaragwa|Ħin ta’ Manaus|Ħin ta’ Saint Martin|Ħin ta’ Martinique|Ħin ta’ Matamoros|Ħin ta’ Mazatlán|Ħin ta’ Mendoza|Ħin ta’ Menominee|Ħin ta’ Mérida|Ħin ta’ Metlakatla|Ħin ta’ Ciudad de México|Ħin ta’ Saint Pierre u Miquelon|Ħin ta’ Moncton|Ħin ta’ Monterrey|Ħin ta’ l-Urugwaj|\
    Ħin ta’ Montserrat|Ħin ta’ il-Bahamas|Ħin ta’ New York|Ħin ta’ Nome|Ħin ta’ Fernando de Noronha|Ħin ta’ Beulah, North Dakota|Ħin ta’ Center, North Dakota|Ħin ta’ New Salem, North Dakota|Ħin ta’ Ojinaga|Ħin ta’ il-Panama|Ħin ta’ is-Suriname|Ħin ta’ Phoenix|Ħin ta’ il-Haiti|Ħin ta’ Trinidad u Tobago|Ħin ta’ Porto Velho|Ħin ta’ Puerto Rico|\
    Ħin ta’ Punta Arenas|Ħin ta’ Rankin Inlet|Ħin ta’ Recife|Ħin ta’ Regina|Ħin ta’ Resolute|Ħin ta’ Rio Branco|Ħin ta’ Santarém|Ħin ta’ iċ-Ċili|Ħin ta’ ir-Repubblika Dominicana|Ħin ta’ São Paulo|Ħin ta’ Ittoqqortoormiit|Ħin ta’ Sitka|Ħin ta’ Saint Barthélemy|Ħin ta’ St. John’s|Ħin ta’ Saint Kitts u Nevis|Ħin ta’ Saint Lucia|\
    Ħin ta’ il-Gżejjer Verġni tal-Istati Uniti|Ħin ta’ Saint Vincent u l-Grenadini|Ħin ta’ Swift Current|Ħin ta’ il-Honduras|Ħin ta’ Thule|Ħin ta’ Tijuana|Ħin ta’ Toronto|Ħin ta’ il-Gżejjer Verġni Brittaniċi|Ħin ta’ Vancouver|Ħin ta’ Whitehorse|Ħin ta’ Winnipeg|Ħin ta’ Yakutat|Ħin ta’ Casey|Ħin ta’ Davis|Ħin ta’ Dumont-d’Urville|\
    Ħin ta’ Macquarie|Ħin ta’ Mawson|Ħin ta’ McMurdo|Ħin ta’ Palmer|Ħin ta’ Rothera|Ħin ta’ Showa|Ħin ta’ Troll|Ħin ta’ Vostok|Ħin Ċentrali Ewropew|Ħin ta’ il-Jemen|Ħin ta’ Almaty|Ħin ta’ il-Ġordan|Ħin ta’ Anadyr|Ħin ta’ Aqtau|Ħin ta’ Aqtobe|Ħin ta’ it-Turkmenistan|Ħin ta’ Atyrau|Ħin ta’ l-Iraq|Ħin ta’ il-Bahrain|Ħin ta’ l-Ażerbajġan|\
    Ħin ta’ it-Tajlandja|Ħin ta’ Barnaul|Ħin ta’ il-Libanu|Ħin ta’ il-Kirgiżistan|Ħin ta’ il-Brunei|Ħin ta’ l-Indja|Ħin ta’ Chita|Ħin ta’ is-Sri Lanka|Ħin ta’ is-Sirja|Ħin ta’ il-Bangladesh|Ħin ta’ Timor Leste|Ħin ta’ l-Emirati Għarab Magħquda|Ħin ta’ it-Taġikistan|Ħin ta’ Famagusta|Ħin ta’ Gaza|Ħin ta’ Hebron|\
    Ħin ta’ ir-Reġjun Amministrattiv Speċjali ta’ Hong Kong tar-Repubblika tal-Poplu taċ-Ċina|Ħin ta’ Khovd|Ħin ta’ Irkutsk|Ħin ta’ Jakarta|Ħin ta’ Jayapura|Ħin ta’ Iżrael|Ħin ta’ l-Afganistan|Ħin ta’ Kamchatka|Ħin ta’ il-Pakistan|Ħin ta’ in-Nepal|Ħin ta’ Khandyga|Ħin ta’ Krasnoyarsk|Ħin ta’ il-Malasja|Ħin ta’ Kuching|Ħin ta’ il-Kuwajt|\
    Ħin ta’ ir-Reġjun Amministrattiv Speċjali tal-Macao tar-Repubblika tal-Poplu taċ-Ċina|Ħin ta’ Magadan|Ħin ta’ Makassar|Ħin ta’ il-Filippini|Ħin ta’ l-Oman|Ħin ta’ Nikosija|Ħin ta’ Novokuznetsk|Ħin ta’ Novosibirsk|Ħin ta’ Omsk|Ħin ta’ Oral|Ħin ta’ il-Kambodja|Ħin ta’ Pontianak|Ħin ta’ il-Korea ta’ Fuq|Ħin ta’ il-Qatar|Ħin ta’ Qostanay|\
    Ħin ta’ Qyzylorda|Ħin ta’ il-Myanmar/Burma|Ħin ta’ l-Arabja Sawdija|Ħin ta’ il-Vjetnam|Ħin ta’ Sakhalin|Ħin ta’ Samarkand|Ħin ta’ il-Korea t’Isfel|Ħin ta’ iċ-Ċina|Ħin ta’ Singapore|Ħin ta’ Srednekolymsk|Ħin ta’ it-Tajwan|Ħin ta’ l-Użbekistan|Ħin ta’ il-Georgia|Ħin ta’ l-Iran|Ħin ta’ il-Bhutan|Ħin ta’ il-Ġappun|Ħin ta’ Tomsk|\
    Ħin ta’ Ulaanbaatar|Ħin ta’ Ürümqi|Ħin ta’ Ust-Nera|Ħin ta’ il-Laos|Ħin ta’ Vladivostok|Ħin ta’ Yakutsk|Ħin ta’ Yekaterinburg|Ħin ta’ l-Armenja|Ħin ta’ Azores|Ħin ta’ Bermuda|Ħin ta’ Canarias|Ħin ta’ Cape Verde|Ħin ta’ il-Gżejjer Faeroe|Ħin ta’ Madeira|Greenwich Mean Time|\
    Ħin ta’ il-Georgia tan-Nofsinhar u l-Gżejjer Sandwich tan-Nofsinhar|Greenwich Mean Time|Ħin ta’ il-Gżejjer Falkland|Ħin ta’ Adelaide|Ħin ta’ Brisbane|Ħin ta’ Broken Hill|Ħin ta’ Darwin|Ħin ta’ Eucla|Ħin ta’ Hobart|Ħin ta’ Lindeman|Ħin ta’ Lord Howe|Ħin ta’ Melbourne|Ħin ta’ Perth|Ħin ta’ Sydney|Ħin Ċentrali Ewropew|Ħin Ċentrali Ewropew|\
    Ħin ta’ Astrakhan|Ħin ta’ il-Greċja|Ħin Ċentrali Ewropew|Ħin Ċentrali Ewropew|Ħin Ċentrali Ewropew|Ħin Ċentrali Ewropew|Ħin ta’ ir-Rumanija|Ħin Ċentrali Ewropew|Ħin Ċentrali Ewropew|Ħin ta’ il-Moldova|Ħin Ċentrali Ewropew|Ħin ta’ l-Irlanda|Ħin Ċentrali Ewropew|Ħin ta’ Guernsey|Ħin ta’ il-Finlandja|Ħin ta’ Isle of Man|Ħin ta’ it-Turkija|\
    Ħin ta’ Jersey|Ħin ta’ Kaliningrad|Ħin ta’ l-Ukrajna|Ħin ta’ Kirov|Ħin ta’ il-Portugall|Ħin Ċentrali Ewropew|Ħin ta’ ir-Renju Unit|Ħin Ċentrali Ewropew|Ħin Ċentrali Ewropew|Ħin Ċentrali Ewropew|Ħin ta’ il-Gżejjer Aland|Ħin ta’ il-Belarussja|Ħin Ċentrali Ewropew|Ħin ta’ Moska|Ħin Ċentrali Ewropew|Ħin Ċentrali Ewropew|Ħin Ċentrali Ewropew|\
    Ħin Ċentrali Ewropew|Ħin ta’ il-Latvja|Ħin Ċentrali Ewropew|Ħin ta’ Samara|Ħin Ċentrali Ewropew|Ħin Ċentrali Ewropew|Ħin ta’ Saratov|Ħin ta’ Simferopol|Ħin Ċentrali Ewropew|Ħin ta’ il-Bulgarija|Ħin Ċentrali Ewropew|Ħin ta’ l-Estonja|Ħin Ċentrali Ewropew|Ħin ta’ Ulyanovsk|Ħin Ċentrali Ewropew|Ħin Ċentrali Ewropew|Ħin Ċentrali Ewropew|\
    Ħin ta’ il-Litwanja|Ħin ta’ Volgograd|Ħin Ċentrali Ewropew|Ħin Ċentrali Ewropew|Ħin Ċentrali Ewropew|Ħin ta’ Madagascar|Ħin ta’ IO|Ħin ta’ il-Gżira Christmas|Ħin ta’ Gżejjer Cocos (Keeling)|Ħin ta’ Comoros|Ħin ta’ It-Territorji Franċiżi tan-Nofsinhar|Ħin ta’ is-Seychelles|Ħin ta’ il-Maldivi|Ħin ta’ Mauritius|Ħin ta’ Mayotte|\
    Ħin ta’ Réunion|Ħin ta’ Samoa|Ħin ta’ New Zealand|Ħin ta’ Bougainville|Ħin ta’ Chatham|Ħin ta’ Easter|Ħin ta’ Vanuatu|Ħin ta’ Canton|Ħin ta’ it-Tokelau|Ħin ta’ Fiġi|Ħin ta’ Tuvalu|Ħin ta’ Galápagos|Ħin ta’ Gambier|Ħin ta’ il-Gżejjer Solomon|Ħin ta’ Guam|Ħin ta’ Honolulu|Ħin ta’ Kiritimati|Ħin ta’ Kosrae|Ħin ta’ Kwajalein|\
    Ħin ta’ Gżejjer Marshall|Ħin ta’ Marquesas|Ħin ta’ Midway|Ħin ta’ Nauru|Ħin ta’ Niue|Ħin ta’ Gżira Norfolk|Ħin ta’ New Caledonia|Ħin ta’ is-Samoa Amerikana|Ħin ta’ Palau|Ħin ta’ Gżejjer Pitcairn|Ħin ta’ Pohnpei|Ħin ta’ Port Moresby|Ħin ta’ Gżejjer Cook|Ħin ta’ Ġżejjer Mariana tat-Tramuntana|Ħin ta’ Tahiti|Ħin ta’ Tarawa|Ħin ta’ Tonga|\
    Ħin ta’ Chuuk|Ħin ta’ Wake|Ħin ta’ Wallis u Futuna");

#[rustfmt::skip]
const MT_NAMES: NamesData = NamesData {
    regions: &MT_NAMES_REGIONS,
    languages: &MT_NAMES_LANGUAGES,
    currencies: &MT_NAMES_CURRENCIES,
    language_dialects: &MT_NAMES_LANGUAGE_DIALECTS,
    locale_pattern: "{0} ({1})",
    utc_name: "GMT+00:00",
    gmt_positive: "GMT+{hour}:{minute}",
    gmt_negative: "GMT-{hour}:{minute}",
    zones: &MT_NAMES_ZONES,
    gmt_zero: "GMT+00:00",
};

#[rustfmt::skip]
const MT_BASE: LocaleData = LocaleData { number: MT_NUMBER, date: MT_DATE, names: MT_NAMES };

#[rustfmt::skip]
pub(super) static MT: LocaleData = MT_BASE;
