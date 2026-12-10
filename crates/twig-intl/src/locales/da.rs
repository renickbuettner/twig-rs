// Generated from ICU 78.3 (CLDR 48.0); do not edit.

use super::{
    CurrencyNames, CurrencySymbols, DateData, LanguageNames, LocaleData, LocaleNames, MonthNames, Names,
    NamesData, NumberData, RegionNames, WeekdayNames, ZoneNames,
};

#[rustfmt::skip]
static DA_NUMBER_CURRENCY_SYMBOLS: CurrencySymbols = CurrencySymbols::new(&[
    (7u16, "AU$"), (19u16, "R$"), (25u16, "CA$"), (29u16, "CN¥"),
    (37u16, "kr."), (43u16, "€"), (46u16, "£"), (54u16, "HK$"),
    (60u16, "₪"), (61u16, "₹"), (67u16, "JP¥"), (73u16, "₩"),
    (94u16, "MX$"), (102u16, "NZ$"), (132u16, "฿"), (139u16, "NT$"),
    (143u16, "US$"), (147u16, "₫"), (150u16, "FCFA"), (151u16, "EC$"),
    (152u16, "Cg."), (154u16, "F CFA"), (155u16, "CFPF"),
]);

#[rustfmt::skip]
const DA_NUMBER: NumberData = NumberData {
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
    currency_symbols: &DA_NUMBER_CURRENCY_SYMBOLS,
};

#[rustfmt::skip]
const DA_DATE_MONTHS_FORMAT_WIDE: MonthNames = MonthNames::new([
    "januar", "februar", "marts", "april",
    "maj", "juni", "juli", "august",
    "september", "oktober", "november", "december",
]);

#[rustfmt::skip]
const DA_DATE_MONTHS_FORMAT_ABBREVIATED: MonthNames = MonthNames::new([
    "jan.", "feb.", "mar.", "apr.",
    "maj", "jun.", "jul.", "aug.",
    "sep.", "okt.", "nov.", "dec.",
]);

#[rustfmt::skip]
const DA_DATE_WEEKDAYS_WIDE: WeekdayNames = WeekdayNames::new([
    "søndag", "mandag", "tirsdag", "onsdag",
    "torsdag", "fredag", "lørdag",
]);

#[rustfmt::skip]
const DA_DATE_WEEKDAYS_ABBREVIATED: WeekdayNames = WeekdayNames::new([
    "søn.", "man.", "tirs.", "ons.",
    "tors.", "fre.", "lør.",
]);

#[rustfmt::skip]
const DA_DATE_DATE_PATTERNS: [&str; 4] = ["dd'.'MM'.'yyyy", "d'. 'MMM' 'yyyy", "d'. 'MMMM' 'yyyy", "EEEE' den 'd'. 'MMMM' 'yyyy"];

#[rustfmt::skip]
const DA_DATE_TIME_PATTERNS: [&str; 4] = ["HH'.'mm", "HH'.'mm'.'ss", "HH'.'mm'.'ss' 'z", "HH'.'mm'.'ss' 'zzzz"];

#[rustfmt::skip]
const DA_DATE_DATETIME_PATTERNS: [&str; 4] = ["{date}, {time}", "{date}, {time}", "{date} kl. {time}", "{date} kl. {time}"];

#[rustfmt::skip]
const DA_DATE: DateData = DateData {
    months_format_wide: DA_DATE_MONTHS_FORMAT_WIDE,
    months_format_abbreviated: DA_DATE_MONTHS_FORMAT_ABBREVIATED,
    months_standalone_wide: DA_DATE_MONTHS_FORMAT_WIDE,
    months_standalone_abbreviated: DA_DATE_MONTHS_FORMAT_ABBREVIATED,
    weekdays_wide: DA_DATE_WEEKDAYS_WIDE,
    weekdays_abbreviated: DA_DATE_WEEKDAYS_ABBREVIATED,
    first_weekday: 1u8,
    am: "AM",
    pm: "PM",
    date_patterns: DA_DATE_DATE_PATTERNS,
    flexible_am: "AM",
    flexible_pm: "PM",
    time_patterns: DA_DATE_TIME_PATTERNS,
    datetime_patterns: DA_DATE_DATETIME_PATTERNS,
};

#[rustfmt::skip]
static DA_NAMES_REGIONS: RegionNames = Names::new("Andorra|De Forenede Arabiske Emirater|Afghanistan|Antigua og Barbuda|Anguilla|Albanien|Armenien|Angola|Antarktis|Argentina|Amerikansk Samoa|Østrig|Australien|Aruba|Åland|Aserbajdsjan|Bosnien-Hercegovina|Barbados|Bangladesh|Belgien|Burkina Faso|Bulgarien|Bahrain|Burundi|Benin|Saint Barthélemy|Bermuda|Brunei|Bolivia|\
    De tidligere Nederlandske Antiller|Brasilien|Bahamas|Bhutan|Bouvetøen|Botswana|Belarus|Belize|Canada|Cocosøerne|Congo-Kinshasa|Den Centralafrikanske Republik|Congo-Brazzaville|Schweiz|Elfenbenskysten|Cookøerne|Chile|Cameroun|Kina|Colombia|Costa Rica|Cuba|Kap Verde|Curaçao|Juleøen|Cypern|Tjekkiet|Tyskland|Djibouti|Danmark|Dominica|\
    Den Dominikanske Republik|Algeriet|Ecuador|Estland|Egypten|Vestsahara|Eritrea|Spanien|Etiopien|Finland|Fiji|Falklandsøerne|Mikronesien|Færøerne|Frankrig|Gabon|Storbritannien|Grenada|Georgien|Fransk Guyana|Guernsey|Ghana|Gibraltar|Grønland|Gambia|Guinea|Guadeloupe|Ækvatorialguinea|Grækenland|South Georgia og De Sydlige Sandwichøer|\
    Guatemala|Guam|Guinea-Bissau|Guyana|SAR Hongkong|Heard Island og McDonald Islands|Honduras|Kroatien|Haiti|Ungarn|Indonesien|Irland|Israel|Isle of Man|Indien|Det Britiske Territorium i Det Indiske Ocean|Irak|Iran|Island|Italien|Jersey|Jamaica|Jordan|Japan|Kenya|Kirgisistan|Cambodja|Kiribati|Comorerne|Saint Kitts og Nevis|Nordkorea|\
    Sydkorea|Kuwait|Caymanøerne|Kasakhstan|Laos|Libanon|Saint Lucia|Liechtenstein|Sri Lanka|Liberia|Lesotho|Litauen|Luxembourg|Letland|Libyen|Marokko|Monaco|Moldova|Montenegro|Saint Martin|Madagaskar|Marshalløerne|Nordmakedonien|Mali|Myanmar (Burma)|Mongoliet|SAR Macao|Nordmarianerne|Martinique|Mauretanien|Montserrat|Malta|Mauritius|\
    Maldiverne|Malawi|Mexico|Malaysia|Mozambique|Namibia|Ny Kaledonien|Niger|Norfolk Island|Nigeria|Nicaragua|Nederlandene|Norge|Nepal|Nauru|Niue|New Zealand|Oman|Panama|Peru|Fransk Polynesien|Papua Ny Guinea|Filippinerne|Pakistan|Polen|Saint Pierre og Miquelon|Pitcairn|Puerto Rico|De palæstinensiske områder|Portugal|Palau|Paraguay|Qatar|\
    Réunion|Rumænien|Serbien|Rusland|Rwanda|Saudi-Arabien|Salomonøerne|Seychellerne|Sudan|Sverige|Singapore|St. Helena|Slovenien|Svalbard og Jan Mayen|Slovakiet|Sierra Leone|San Marino|Senegal|Somalia|Surinam|Sydsudan|São Tomé og Príncipe|El Salvador|Sint Maarten|Syrien|Eswatini|Turks- og Caicosøerne|Tchad|\
    De Franske Besiddelser i Det Sydlige Indiske Ocean og Antarktis|Togo|Thailand|Tadsjikistan|Tokelau|Timor-Leste|Turkmenistan|Tunesien|Tonga|Tyrkiet|Trinidad og Tobago|Tuvalu|Taiwan|Tanzania|Ukraine|Uganda|Amerikanske oversøiske øer|USA|Uruguay|Usbekistan|Vatikanstaten|Saint Vincent og Grenadinerne|Venezuela|De Britiske Jomfruøer|\
    De Amerikanske Jomfruøer|Vietnam|Vanuatu|Wallis og Futuna|Samoa|Yemen|Mayotte|Sydafrika|Zambia|Zimbabwe");

#[rustfmt::skip]
static DA_NAMES_LANGUAGES: LanguageNames = Names::new("afar|abkhasisk|avestan|afrikaans|akan|amharisk|aragonsk|arabisk|assamesisk|avarisk|aymara|aserbajdsjansk|bashkir|belarusisk|bulgarsk|bhojpuri|bislama|bambara|bengali|tibetansk|bretonsk|bosnisk|catalansk|tjetjensk|chamorro|korsikansk|cree|tjekkisk|kirkeslavisk|tjuvasjisk|walisisk|dansk|tysk|divehi|dzongkha|ewe|græsk|engelsk|esperanto|\
    spansk|estisk|baskisk|persisk|fulah|finsk|fijiansk|færøsk|fransk|vestfrisisk|irsk|skotsk gælisk|galicisk|guarani|gujarati|manx|hausa|hebraisk|hindi|hirimotu|kroatisk|haitisk|ungarsk|armensk|herero|interlingua|indonesisk|interlingue|igbo|sichuan yi|inupiaq|indonesisk|ido|islandsk|italiensk|inuktitut|hebraisk|japansk|jiddisch|javanesisk|\
    javanesisk|georgisk|kongo|kikuyu|kuanyama|kasakhisk|grønlandsk|khmer|kannada|koreansk|kanuri|kashmiri|kurdisk|komi|cornisk|kirgisisk|latin|luxembourgsk|ganda|limburgsk|lingala|lao|litauisk|luba-Katanga|lettisk|malagassisk|marshallese|maori|makedonsk|malayalam|mongolsk|rumænsk|marathi|malajisk|maltesisk|burmesisk|nauru|bokmål|nordndebele|\
    nepalesisk|ndonga|nederlandsk|nynorsk|norsk|sydndebele|navajo|nyanja|occitansk|ojibwa|oromo|oriya|ossetisk|punjabi|pali|polsk|pashto|portugisisk|quechua|rætoromansk|rundi|rumænsk|russisk|kinyarwanda|sanskrit|sardinsk|sindhi|nordsamisk|sango|serbisk (latinsk)|singalesisk|slovakisk|slovensk|samoansk|shona|somali|albansk|serbisk|swati|\
    sydsotho|sundanesisk|svensk|swahili|tamil|telugu|tadsjikisk|thai|tigrinya|turkmensk|filippinsk|tswana|tongansk|tyrkisk|tsonga|tatarisk|akan|tahitiansk|uygurisk|ukrainsk|urdu|usbekisk|venda|vietnamesisk|volapyk|vallonsk|wolof|xhosa|jiddisch|yoruba|zhuang|kinesisk|zulu");

#[rustfmt::skip]
static DA_NAMES_CURRENCIES: CurrencyNames = Names::new("dirham fra de Forenede Arabiske Emirater|afghansk afghani|albansk lek|armensk dram|Nederlandske Antiller-gylden|angolansk kwanza|argentinsk peso|australsk dollar|arubansk florin|aserbajdsjansk manat|bosnien-hercegovinsk konvertibel mark|barbadisk dollar|bangladeshisk taka|bulgarsk lev|bahrainsk dinar|burundisk franc|bermudansk dollar|\
    bruneisk dollar|boliviansk boliviano|brasiliansk real|bahamansk dollar|bhutansk ngultrum|botswansk pula|hviderussisk rubel|belizisk dollar|canadisk dollar|congolesisk franc|schweizerfranc|chilensk peso|kinesisk yuan|colombiansk peso|costaricansk colón|cubansk konvertibel peso|cubansk peso|kapverdisk escudo|tjekkisk koruna|\
    djiboutisk franc|dansk krone|dominikansk peso|algerisk dinar|egyptisk pund|eritreisk nakfa|etiopisk birr|euro|fijiansk dollar|pund fra Falklandsøerne|britisk pund|georgisk lari|ghanesisk cedi|gibraltarisk pund|gambisk dalasi|guineansk franc|guatemalansk quetzal|guyansk dollar|hongkongsk dollar|honduransk lempira|kroatisk kuna|\
    haitisk gourde|ungarsk forint|indonesisk rupiah|ny israelsk shekel|indisk rupee|irakisk dinar|iransk rial|islandsk krone|jamaicansk dollar|jordansk dinar|japansk yen|kenyansk shilling|kirgisisk som|cambodjansk riel|comorisk franc|nordkoreansk won|sydkoreansk won|kuwaitisk dinar|caymansk dollar|kasakhisk tenge|laotisk kip|libanesisk pund|\
    srilankansk rupee|liberisk dollar|lesothisk loti|libysk dinar|marokkansk dirham|moldovisk leu|madagaskisk ariary|makedonsk denar|myanmarsk kyat|mongolsk tugrik|macaosk pataca|mauritansk ouguiya|mauritisk rupee|maldivisk rufiyaa|malawisk kwacha|mexicansk peso|malaysisk ringgit|mozambiquisk metical|namibisk dollar|nigeriansk naira|\
    nicaraguansk cordoba|norsk krone|nepalesisk rupee|newzealandsk dollar|omansk rial|panamansk balboa|peruansk sol|papuansk kina|filippinsk peso|pakistansk rupee|polsk zloty|paraguaysk guarani|qatarsk rial|rumænsk leu|serbisk dinar|russisk rubel|rwandisk franc|saudiarabisk riyal|salomonsk dollar|seychellisk rupee|sudansk pund|svensk krone|\
    singaporeansk dollar|pund fra Saint Helena|sierraleonsk leone|sierraleonsk leone (1964—2022)|somalisk shilling|surinamsk dollar|sydsudansk pund|dobra fra Sao Tome og Principe|Salvadoransk colon|syrisk pund|swazilandsk lilangeni|thailandsk baht|tadsjikisk somoni|turkmensk manat|tunesisk dinar|tongansk paʻanga|tyrkisk lira|\
    trinidadisk dollar|ny taiwansk dollar|tanzanisk shilling|ukrainsk grynia|ugandisk shilling|amerikansk dollar|uruguayansk peso|usbekisk sum|venezuelansk bolivar|vietnamesisk dong|vanuaisk vatu|samoansk tala|CFA-franc (BEAC)|østkaribisk dollar|caribiske gylden|SDR|CFA-franc BCEAO|CFP-franc|XSU|yemenitisk rial|sydafrikansk rand|\
    zambisk kwacha|Zimbabwe Gold|Zimbabwisk dollar (2009)");

#[rustfmt::skip]
static DA_NAMES_LANGUAGE_DIALECTS: LocaleNames = Names::new("bulgarsk (Bulgarien)|catalansk (Spanien)|tjekkisk (Tjekkiet)|dansk (Danmark)|østrigsk tysk|schweizerhøjtysk|tysk (Tyskland)|græsk (Grækenland)|britisk engelsk|amerikansk engelsk|europæisk spansk|mexicansk spansk|spansk (USA)|estisk (Estland)|finsk (Finland)|fransk (Belgien)|canadisk fransk|schweizisk fransk|fransk (Frankrig)|\
    irsk (Irland)|kroatisk (Kroatien)|ungarsk (Ungarn)|islandsk (Island)|italiensk (Schweiz)|italiensk (Italien)|japansk (Japan)|litauisk (Litauen)|lettisk (Letland)|maltesisk (Malta)|bokmål (Norge)|flamsk|nederlandsk (Nederlandene)|polsk (Polen)|brasiliansk portugisisk|europæisk portugisisk|rumænsk (Rumænien)|russisk (Rusland)|\
    slovakisk (Slovakiet)|slovensk (Slovenien)|serbisk (kyrillisk, Serbien)|serbisk (latinsk)|svensk (Sverige)|tyrkisk (Tyrkiet)|ukrainsk (Ukraine)|kinesisk (SAR Hongkong)|forenklet kinesisk|kinesisk (forenklet, Kina)|traditionelt kinesisk|kinesisk (traditionelt, SAR Hongkong)|kinesisk (traditionelt, SAR Macao)|\
    kinesisk (traditionelt, Taiwan)|kinesisk (SAR Macao)|kinesisk (Taiwan)");

#[rustfmt::skip]
static DA_NAMES_ZONES: ZoneNames = Names::new("GMT|GMT|Østafrikansk tid|Centraleuropæisk normaltid|Østafrikansk tid|GMT|Vestafrikansk tid|GMT|GMT|Centralafrikansk tid|Vestafrikansk tid|Centralafrikansk tid|Østeuropæisk tid|Marokko-tid|Centraleuropæisk tid|GMT|GMT|Østafrikansk tid|Østafrikansk tid|Vestafrikansk tid|Vestsahara-tid|GMT|Centralafrikansk tid|Centralafrikansk tid|\
    Sydafrikansk tid|Centralafrikansk tid|Østafrikansk tid|Centralafrikansk tid|Centralafrikansk tid|Vestafrikansk tid|Vestafrikansk tid|Vestafrikansk tid|GMT|Vestafrikansk tid|Centralafrikansk tid|Centralafrikansk tid|Vestafrikansk tid|Centralafrikansk tid|Sydafrikansk tid|Sydafrikansk tid|Østafrikansk tid|GMT|Østafrikansk tid|\
    Vestafrikansk tid|Vestafrikansk tid|GMT|GMT|Vestafrikansk tid|GMT|Østeuropæisk normaltid|Centraleuropæisk normaltid|Centralafrikansk tid|Hawaii-Aleutian-tid|Alaska-tid|Atlantic-normaltid|Atlantic-normaltid|Brasiliansk normaltid|Argentinsk normaltid|Argentinsk normaltid|Argentinsk normaltid|Argentinsk normaltid|Argentinsk normaltid|\
    Argentinsk normaltid|Argentinsk normaltid|Atlantic-normaltid|Paraguayansk tid|Brasiliansk normaltid|Central-normaltid|Atlantic-normaltid|Brasiliansk normaltid|Central-normaltid|Atlantic-normaltid|Amazonas-normaltid|Colombiansk normaltid|Mountain-tid|Argentinsk normaltid|Mountain-tid|Amazonas-normaltid|Eastern-normaltid|Venezuelansk tid|\
    Argentinsk normaltid|Fransk Guyana-tid|Eastern-normaltid|Central-tid|Central-normaltid|Mountain-tid|Eastern-normaltid|Argentinsk normaltid|Central-normaltid|Chilensk tid|Mountain-normaltid|Amazonas-normaltid|Atlantic-normaltid|GMT|Yukon-tid|Mountain-normaltid|Mountain-tid|Eastern-tid|Atlantic-normaltid|Mountain-tid|Acre-normaltid|\
    Central-normaltid|Mountain-normaltid|Brasiliansk normaltid|Atlantic-tid|Vestgrønlandsk tid|Atlantic-tid|Eastern-tid|Atlantic-normaltid|Atlantic-normaltid|Central-normaltid|Ecuadoriansk tid|Guyana-tid|Atlantic-tid|Cubansk tid|Mexicansk Pacific-normaltid|Central-tid|Eastern-tid|Eastern-tid|Central-tid|Eastern-tid|Eastern-tid|Eastern-tid|\
    Eastern-tid|Mountain-tid|Eastern-tid|Eastern-normaltid|Argentinsk normaltid|Alaska-tid|Eastern-tid|Atlantic-normaltid|Boliviansk tid|Peruviansk normaltid|Pacific-tid|Eastern-tid|Atlantic-normaltid|Brasiliansk normaltid|Central-normaltid|Amazonas-normaltid|Atlantic-normaltid|Atlantic-normaltid|Central-tid|Mexicansk Pacific-normaltid|\
    Argentinsk normaltid|Central-tid|Central-normaltid|Alaska-tid|Central-normaltid|Saint Pierre- og Miquelon-tid|Atlantic-tid|Central-normaltid|Uruguayansk normaltid|Atlantic-normaltid|Eastern-tid|Eastern-tid|Alaska-tid|Fernando de Noronha-normaltid|Central-tid|Central-tid|Central-tid|Central-tid|Eastern-normaltid|Surinam-tid|\
    Mountain-normaltid|Eastern-tid|Atlantic-normaltid|Amazonas-normaltid|Atlantic-normaltid|Punta Arenas-tid|Central-tid|Brasiliansk normaltid|Central-normaltid|Central-tid|Acre-normaltid|Brasiliansk normaltid|Chilensk tid|Atlantic-normaltid|Brasiliansk normaltid|Østgrønlandsk tid|Alaska-tid|Atlantic-normaltid|Newfoundlandsk tid|\
    Atlantic-normaltid|Atlantic-normaltid|Atlantic-normaltid|Atlantic-normaltid|Central-normaltid|Central-normaltid|Atlantic-tid|Pacific-tid|Eastern-tid|Atlantic-normaltid|Pacific-tid|Yukon-tid|Central-tid|Alaska-tid|Vestaustralsk normaltid|Davis-tid|Dumont-d’Urville-tid|Østaustralsk tid|Mawson-tid|Newzealandsk tid|Palmer-tid|Rothera-tid|\
    Syowa-tid|Troll-tid|Vostok-tid|Centraleuropæisk tid|Arabisk normaltid|Østkasakhstansk tid|Jordan-tid|Petropavlovsk-Kamchatski normaltid|Vestkasakhstansk tid|Vestkasakhstansk tid|Turkmensk normaltid|Vestkasakhstansk tid|Arabisk normaltid|Arabisk normaltid|Aserbajdsjansk normaltid|Indokina-tid|Krasnojarsk-normaltid|Østeuropæisk tid|\
    Kirgisisk tid|Brunei Darussalam-tid|Indisk normaltid|Jakutsk-normaltid|Indisk normaltid|Syrien-tid|Bangladesh-normaltid|Østtimor-tid|Golflandene-normaltid|Tadsjikisk tid|Østeuropæisk tid|Østeuropæisk tid|Østeuropæisk tid|Hongkong-normaltid|Hovd-normaltid|Irkutsk-normaltid|Vestindonesisk tid|Østindonesisk tid|Israelsk tid|Afghansk tid|\
    Petropavlovsk-Kamchatski normaltid|Pakistansk normaltid|Nepalesisk tid|Jakutsk-normaltid|Krasnojarsk-normaltid|Malaysia-tid|Malaysia-tid|Arabisk normaltid|Kinesisk normaltid|Magadan-normaltid|Centralindonesisk tid|Filippinsk normaltid|Golflandene-normaltid|Østeuropæisk tid|Krasnojarsk-normaltid|Krasnojarsk-normaltid|Omsk-normaltid|\
    Vestkasakhstansk tid|Indokina-tid|Vestindonesisk tid|Koreansk normaltid|Arabisk normaltid|Østkasakhstansk tid|Vestkasakhstansk tid|Myanmar-tid|Arabisk normaltid|Indokina-tid|Magadan-normaltid|Usbekisk normaltid|Koreansk normaltid|Kinesisk normaltid|Singapore-tid|Magadan-normaltid|Taipei-normaltid|Usbekisk normaltid|Georgisk normaltid|\
    Iransk normaltid|Bhutan-tid|Japansk normaltid|Krasnojarsk-normaltid|Ulan Bator-normaltid|Ürümqi-tid|Vladivostok-normaltid|Indokina-tid|Vladivostok-normaltid|Jakutsk-normaltid|Jekaterinburg-normaltid|Armensk normaltid|Azorerne-tid|Atlantic-tid|Vesteuropæisk tid|Kap Verde-normaltid|Vesteuropæisk tid|Vesteuropæisk tid|GMT|South Georgia-tid|\
    GMT|Falklandsøerne-normaltid|Centralaustralsk tid|Østaustralsk normaltid|Centralaustralsk tid|Centralaustralsk normaltid|Vestlig centralaustralsk normaltid|Østaustralsk tid|Østaustralsk normaltid|Lord Howe-tid|Østaustralsk tid|Vestaustralsk normaltid|Østaustralsk tid|Centraleuropæisk tid|Centraleuropæisk tid|Samara-normaltid|\
    Østeuropæisk tid|Centraleuropæisk tid|Centraleuropæisk tid|Centraleuropæisk tid|Centraleuropæisk tid|Østeuropæisk tid|Centraleuropæisk tid|Centraleuropæisk tid|Østeuropæisk tid|Centraleuropæisk tid|Irland-tid|Centraleuropæisk tid|Guernsey-tid|Østeuropæisk tid|Isle of Man-tid|Tyrkisk normaltid|Jersey-tid|Østeuropæisk normaltid|\
    Østeuropæisk tid|Moskva-normaltid|Vesteuropæisk tid|Centraleuropæisk tid|Storbritannien-tid|Centraleuropæisk tid|Centraleuropæisk tid|Centraleuropæisk tid|Østeuropæisk tid|Moskva-normaltid|Centraleuropæisk tid|Moskva-normaltid|Centraleuropæisk tid|Centraleuropæisk tid|Centraleuropæisk tid|Centraleuropæisk tid|Østeuropæisk tid|\
    Centraleuropæisk tid|Samara-normaltid|Centraleuropæisk tid|Centraleuropæisk tid|Samara-normaltid|Moskva-normaltid|Centraleuropæisk tid|Østeuropæisk tid|Centraleuropæisk tid|Østeuropæisk tid|Centraleuropæisk tid|Samara-normaltid|Centraleuropæisk tid|Centraleuropæisk tid|Centraleuropæisk tid|Østeuropæisk tid|Moskva-normaltid|\
    Centraleuropæisk tid|Centraleuropæisk tid|Centraleuropæisk tid|Østafrikansk tid|Indiske Ocean-normaltid|Juleøen-normaltid|Cocosøerne-normaltid|Østafrikansk tid|Franske Sydlige og Antarktiske Territorier-tid|Seychellisk tid|Maldiverne-tid|Mauritius-normaltid|Østafrikansk tid|Reunion-tid|Apia-normaltid|Newzealandsk tid|Bougainville-tid|\
    Chatham-tid|Påskeøen-tid|Vanuatu-normaltid|Phoenixøen-tid|Tokelau-tid|Fijiansk normaltid|Tuvalu-tid|Galapagos-tid|Gambier-tid|Salomonøerne-tid|Chamorro-tid|Hawaii-Aleutian-normaltid|Linjeøerne-tid|Kosrae-tid|Marshalløerne-tid|Marshalløerne-tid|Marquesas-tid|Samoansk normaltid|Nauru-tid|Niue-tid|Norfolk Island-tid|Ny Kaledonien-normaltid|\
    Samoansk normaltid|Palau-tid|Pitcairn-tid|Ponape-tid|Papua Ny Guinea-tid|Cookøerne-normaltid|Chamorro-tid|Tahiti-tid|Gilbertøerne-tid|Tongansk normaltid|Chuuk-tid|Wake Island-tid|Wallis og Futuna-tid");

#[rustfmt::skip]
const DA_NAMES: NamesData = NamesData {
    regions: &DA_NAMES_REGIONS,
    languages: &DA_NAMES_LANGUAGES,
    currencies: &DA_NAMES_CURRENCIES,
    language_dialects: &DA_NAMES_LANGUAGE_DIALECTS,
    locale_pattern: "{0} ({1})",
    utc_name: "Koordineret universaltid",
    gmt_positive: "GMT+05.00",
    gmt_negative: "GMT-05.00",
    zones: &DA_NAMES_ZONES,
    gmt_zero: "GMT+00.00",
};

#[rustfmt::skip]
const DA_BASE: LocaleData = LocaleData { number: DA_NUMBER, date: DA_DATE, names: DA_NAMES };

#[rustfmt::skip]
pub(super) static DA: LocaleData = DA_BASE;
