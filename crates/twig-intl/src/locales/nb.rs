// Generated from ICU 78.3 (CLDR 48.0); do not edit.

use super::{
    CurrencyNames, CurrencySymbols, DateData, LanguageNames, LocaleData, LocaleNames, MonthNames, Names,
    NamesData, NumberData, RegionNames, WeekdayNames, ZoneNames,
};

#[rustfmt::skip]
static NB_NUMBER_CURRENCY_SYMBOLS: CurrencySymbols = CurrencySymbols::new(&[
    (43u16, "€"), (46u16, "£"), (100u16, "kr"), (152u16, "Cg."),
    (154u16, "F CFA"),
]);

#[rustfmt::skip]
const NB_NUMBER: NumberData = NumberData {
    decimal: ',',
    grouping: ' ',
    minus: "−",
    infinity: "∞",
    nan: "NaN",
    percent_sign: "%",
    min_grouping_digits: 1u8,
    currency_decimal: ',',
    currency_grouping: ' ',
    percent_positive: "{number} {percent}",
    percent_negative: "{minus}{number} {percent}",
    currency_positive: "{number} {currency}",
    currency_negative: "{minus}{number} {currency}",
    currency_symbols: &NB_NUMBER_CURRENCY_SYMBOLS,
};

#[rustfmt::skip]
const NB_DATE_MONTHS_FORMAT_WIDE: MonthNames = MonthNames::new([
    "januar", "februar", "mars", "april",
    "mai", "juni", "juli", "august",
    "september", "oktober", "november", "desember",
]);

#[rustfmt::skip]
const NB_DATE_MONTHS_FORMAT_ABBREVIATED: MonthNames = MonthNames::new([
    "jan.", "feb.", "mars", "apr.",
    "mai", "juni", "juli", "aug.",
    "sep.", "okt.", "nov.", "des.",
]);

#[rustfmt::skip]
const NB_DATE_MONTHS_STANDALONE_ABBREVIATED: MonthNames = MonthNames::new([
    "jan", "feb", "mar", "apr",
    "mai", "jun", "jul", "aug",
    "sep", "okt", "nov", "des",
]);

#[rustfmt::skip]
const NB_DATE_WEEKDAYS_WIDE: WeekdayNames = WeekdayNames::new([
    "søndag", "mandag", "tirsdag", "onsdag",
    "torsdag", "fredag", "lørdag",
]);

#[rustfmt::skip]
const NB_DATE_WEEKDAYS_ABBREVIATED: WeekdayNames = WeekdayNames::new([
    "søn.", "man.", "tir.", "ons.",
    "tor.", "fre.", "lør.",
]);

#[rustfmt::skip]
const NB_DATE_DATE_PATTERNS: [&str; 4] = ["dd'.'MM'.'yyyy", "d'. 'MMM' 'yyyy", "d'. 'MMMM' 'yyyy", "EEEE' 'd'. 'MMMM' 'yyyy"];

#[rustfmt::skip]
const NB_DATE_TIME_PATTERNS: [&str; 4] = ["HH':'mm", "HH':'mm':'ss", "HH':'mm':'ss' 'z", "HH':'mm':'ss' 'zzzz"];

#[rustfmt::skip]
const NB_DATE_DATETIME_PATTERNS: [&str; 4] = ["{date}, {time}", "{date}, {time}", "{date} kl. {time}", "{date} kl. {time}"];

#[rustfmt::skip]
const NB_DATE: DateData = DateData {
    months_format_wide: NB_DATE_MONTHS_FORMAT_WIDE,
    months_format_abbreviated: NB_DATE_MONTHS_FORMAT_ABBREVIATED,
    months_standalone_wide: NB_DATE_MONTHS_FORMAT_WIDE,
    months_standalone_abbreviated: NB_DATE_MONTHS_STANDALONE_ABBREVIATED,
    weekdays_wide: NB_DATE_WEEKDAYS_WIDE,
    weekdays_abbreviated: NB_DATE_WEEKDAYS_ABBREVIATED,
    first_weekday: 1u8,
    am: "a.m.",
    pm: "p.m.",
    date_patterns: NB_DATE_DATE_PATTERNS,
    flexible_am: "a.m.",
    flexible_pm: "p.m.",
    time_patterns: NB_DATE_TIME_PATTERNS,
    datetime_patterns: NB_DATE_DATETIME_PATTERNS,
};

#[rustfmt::skip]
static NB_NAMES_REGIONS: RegionNames = Names::new("Andorra|De forente arabiske emirater|Afghanistan|Antigua og Barbuda|Anguilla|Albania|Armenia|Angola|Antarktis|Argentina|Amerikansk Samoa|Østerrike|Australia|Aruba|Åland|Aserbajdsjan|Bosnia-Hercegovina|Barbados|Bangladesh|Belgia|Burkina Faso|Bulgaria|Bahrain|Burundi|Benin|Saint-Barthélemy|Bermuda|Brunei|Bolivia|Karibisk Nederland|Brasil|\
    Bahamas|Bhutan|Bouvetøya|Botswana|Belarus|Belize|Canada|Kokosøyene|Kongo|Den sentralafrikanske republikk|Kongo-Brazzaville|Sveits|Elfenbenskysten|Cookøyene|Chile|Kamerun|Kina|Colombia|Costa Rica|Cuba|Kapp Verde|Curaçao|Christmasøya|Kypros|Tsjekkia|Tyskland|Djibouti|Danmark|Dominica|Den dominikanske republikk|Algerie|Ecuador|Estland|Egypt|\
    Vest-Sahara|Eritrea|Spania|Etiopia|Finland|Fiji|Falklandsøyene|Mikronesiaføderasjonen|Færøyene|Frankrike|Gabon|Storbritannia|Grenada|Georgia|Fransk Guyana|Guernsey|Ghana|Gibraltar|Grønland|Gambia|Guinea|Guadeloupe|Ekvatorial-Guinea|Hellas|Sør-Georgia og Sør-Sandwichøyene|Guatemala|Guam|Guinea-Bissau|Guyana|Hongkong SAR Kina|\
    Heard- og McDonaldøyene|Honduras|Kroatia|Haiti|Ungarn|Indonesia|Irland|Israel|Man|India|Det britiske territoriet i Indiahavet|Irak|Iran|Island|Italia|Jersey|Jamaica|Jordan|Japan|Kenya|Kirgisistan|Kambodsja|Kiribati|Komorene|Saint Kitts og Nevis|Nord-Korea|Sør-Korea|Kuwait|Caymanøyene|Kasakhstan|Laos|Libanon|St. Lucia|Liechtenstein|\
    Sri Lanka|Liberia|Lesotho|Litauen|Luxemburg|Latvia|Libya|Marokko|Monaco|Moldova|Montenegro|Saint-Martin|Madagaskar|Marshalløyene|Nord-Makedonia|Mali|Myanmar (Burma)|Mongolia|Macao SAR Kina|Nord-Marianene|Martinique|Mauritania|Montserrat|Malta|Mauritius|Maldivene|Malawi|Mexico|Malaysia|Mosambik|Namibia|Ny-Caledonia|Niger|Norfolkøya|\
    Nigeria|Nicaragua|Nederland|Norge|Nepal|Nauru|Niue|New Zealand|Oman|Panama|Peru|Fransk Polynesia|Papua Ny-Guinea|Filippinene|Pakistan|Polen|Saint-Pierre-et-Miquelon|Pitcairnøyene|Puerto Rico|Det palestinske området|Portugal|Palau|Paraguay|Qatar|Réunion|Romania|Serbia|Russland|Rwanda|Saudi-Arabia|Salomonøyene|Seychellene|Sudan|Sverige|\
    Singapore|St. Helena|Slovenia|Svalbard og Jan Mayen|Slovakia|Sierra Leone|San Marino|Senegal|Somalia|Surinam|Sør-Sudan|São Tomé og Príncipe|El Salvador|Sint Maarten|Syria|Eswatini|Turks- og Caicosøyene|Tsjad|De franske sørterritorier|Togo|Thailand|Tadsjikistan|Tokelau|Øst-Timor|Turkmenistan|Tunisia|Tonga|Tyrkia|Trinidad og Tobago|Tuvalu|\
    Taiwan|Tanzania|Ukraina|Uganda|USAs ytre øyer|USA|Uruguay|Usbekistan|Vatikanstaten|St. Vincent og Grenadinene|Venezuela|De britiske jomfruøyene|De amerikanske jomfruøyene|Vietnam|Vanuatu|Wallis og Futuna|Samoa|Jemen|Mayotte|Sør-Afrika|Zambia|Zimbabwe");

#[rustfmt::skip]
static NB_NAMES_LANGUAGES: LanguageNames = Names::new("afar|abkhasisk|avestisk|afrikaans|akan|amharisk|aragonsk|arabisk|assamesisk|avarisk|aymara|aserbajdsjansk|basjkirsk|belarusisk|bulgarsk|bhojpuri|bislama|bambara|bengali|tibetansk|bretonsk|bosnisk|katalansk|tsjetsjensk|chamorro|korsikansk|cree|tsjekkisk|kirkeslavisk|tsjuvasjisk|walisisk|dansk|tysk|divehi|dzongkha|ewe|gresk|engelsk|\
    esperanto|spansk|estisk|baskisk|persisk|fulfulde|finsk|fijiansk|færøysk|fransk|vestfrisisk|irsk|skotsk-gælisk|galisisk|guarani|gujarati|mansk|hausa|hebraisk|hindi|hiri motu|kroatisk|haitisk|ungarsk|armensk|herero|interlingua|indonesisk|interlingue|ibo|sichuan-yi|inupiak|indonesisk|ido|islandsk|italiensk|inuktitut|hebraisk|japansk|jiddisk|\
    javanesisk|javanesisk|georgisk|kikongo|kikuyu|kuanyama|kasakhisk|grønlandsk|khmer|kannada|koreansk|kanuri|kasjmiri|kurdisk|komi|kornisk|kirgisisk|latin|luxemburgsk|ganda|limburgsk|lingala|laotisk|litauisk|luba-katanga|latvisk|gassisk|marshallesisk|maori|makedonsk|malayalam|mongolsk|rumensk|marathi|malayisk|maltesisk|burmesisk|nauru|\
    norsk bokmål|nord-ndebele|nepali|ndonga|nederlandsk|norsk nynorsk|norsk|sør-ndebele|navajo|nyanja|oksitansk|ojibwa|oromo|odia|ossetisk|panjabi|pali|polsk|pashto|portugisisk|quechua|retoromansk|rundi|rumensk|russisk|kinyarwanda|sanskrit|sardisk|sindhi|nordsamisk|sango|serbisk (latinsk)|singalesisk|slovakisk|slovensk|samoansk|shona|somali|\
    albansk|serbisk|swati|sør-sotho|sundanesisk|svensk|swahili|tamil|telugu|tadsjikisk|thai|tigrinja|turkmensk|filipino|setswana|tongansk|tyrkisk|tsonga|tatarisk|akan|tahitisk|uigurisk|ukrainsk|urdu|usbekisk|venda|vietnamesisk|volapyk|vallonsk|wolof|xhosa|jiddisk|joruba|zhuang|kinesisk|zulu");

#[rustfmt::skip]
static NB_NAMES_CURRENCIES: CurrencyNames = Names::new("emiratarabiske dirham|afghanske afghani|albanske lek|armenske dram|nederlandske antillegylden|angolanske kwanza|argentinske pesos|australske dollar|arubiske floriner|aserbajdsjanske manat|bosnisk-hercegovinske konvertible mark|barbadiske dollar|bangladeshiske taka|bulgarske lev|bahrainske dinarer|burundiske franc|bermudiske dollar|\
    bruneiske dollar|bolivianske boliviano|brasilianske real|bahamanske dollar|bhutanske ngultrum|botswanske pula|nye belarusiske rubler|beliziske dollar|kanadiske dollar|kongolesiske franc|sveitsiske franc|chilenske pesos|kinesiske yuan|colombianske pesos|costaricanske colón|kubanske konvertible pesos|kubanske pesos|kappverdiske escudos|\
    tsjekkiske koruna|djiboutiske franc|danske kroner|dominikanske pesos|algeriske dinarer|egyptiske pund|eritreiske nakfa|etiopiske birr|euro|fijianske dollar|falklandspund|britiske pund|georgiske lari|ghanesiske cedi|gibraltarske pund|gambiske dalasi|guineanske franc|guatemalanske quetzal|guyanske dollar|Hongkong-dollar|honduranske lempira|\
    kroatiske kuna|haitiske gourde|ungarske forinter|indonesiske rupier|nye israelske shekler|indiske rupier|irakske dinarer|iranske rialer|islandske kroner|jamaikanske dollar|jordanske dinarer|japanske yen|kenyanske shilling|kirgisiske som|kambodsjanske riel|komoriske franc|nordkoreanske won|sørkoreanske won|kuwaitiske dinarer|\
    caymanske dollar|kasakhstanske tenge|laotiske kip|libanesiske pund|srilankiske rupier|liberiske dollar|lesothiske loti|libyske dinarer|marokkanske dirham|moldovske leu|madagassiske ariary|makedonske denarer|myanmarske kyat|mongolske tugrik|makaoiske pataca|mauritanske ouguiya|mauritiske rupier|maldiviske rufiyaa|malawiske kwacha|\
    meksikanske pesos|malaysiske ringgit|mosambikiske metical|namibiske dollar|nigerianske naira|nicaraguanske córdoba|norske kroner|nepalske rupier|newzealandske dollar|omanske rialer|panamanske balboa|peruanske sol|papuanske kina|filippinske pesos|pakistanske rupier|polske zloty|paraguayanske guarani|qatarske rialer|rumenske leu|\
    serbiske dinarer|russiske rubler|rwandiske franc|saudiarabiske riyaler|salomonske dollar|seychelliske rupier|sudanske pund|svenske kroner|singaporske dollar|sankthelenske pund|sierraleonsk leone|sierraleonsk leone (1964–2022)|somaliske shilling|surinamske dollar|sørsudanske pund|saotomesiske dobra|salvadoranske colon|syriske pund|\
    swazilandske lilangeni|thailandske baht|tadsjikiske somoni|turkmenske manat|tunisiske dinarer|tonganske paʻanga|tyrkiske lire|trinidadiske dollar|nye taiwanske dollar|tanzanianske shilling|ukrainske hryvnia|ugandiske shilling|amerikanske dollar|uruguayanske pesos|usbekiske som|venezuelanske bolivar|vietnamesiske dong|vanuatiske vatu|\
    samoanske tala|sentralafrikanske CFA-franc|østkaribiske dollar|karibiske gylden|spesielle trekkrettigheter|vestafrikanske CFA-franc|CFP-franc|sucre|jemenittiske rialer|sørafrikanske rand|zambiske kwacha|zimbabwiske gull|zimbabwisk dollar (2009)");

#[rustfmt::skip]
static NB_NAMES_LANGUAGE_DIALECTS: LocaleNames = Names::new("bulgarsk (Bulgaria)|katalansk (Spania)|tsjekkisk (Tsjekkia)|dansk (Danmark)|tysk (Østerrike)|tysk (Sveits)|tysk (Tyskland)|gresk (Hellas)|engelsk (Storbritannia)|engelsk (USA)|spansk (Spania)|spansk (Mexico)|spansk (USA)|estisk (Estland)|finsk (Finland)|fransk (Belgia)|fransk (Canada)|fransk (Sveits)|fransk (Frankrike)|irsk (Irland)|\
    kroatisk (Kroatia)|ungarsk (Ungarn)|islandsk (Island)|italiensk (Sveits)|italiensk (Italia)|japansk (Japan)|litauisk (Litauen)|latvisk (Latvia)|maltesisk (Malta)|norsk bokmål (Norge)|flamsk|nederlandsk (Nederland)|polsk (Polen)|portugisisk (Brasil)|portugisisk (Portugal)|rumensk (Romania)|russisk (Russland)|slovakisk (Slovakia)|\
    slovensk (Slovenia)|serbisk (kyrillisk, Serbia)|serbisk (latinsk)|svensk (Sverige)|tyrkisk (Tyrkia)|ukrainsk (Ukraina)|kinesisk (Hongkong SAR Kina)|forenklet kinesisk|kinesisk (forenklet, Kina)|tradisjonell kinesisk|kinesisk (tradisjonell, Hongkong SAR Kina)|kinesisk (tradisjonell, Macao SAR Kina)|kinesisk (tradisjonell, Taiwan)|\
    kinesisk (Macao SAR Kina)|kinesisk (Taiwan)");

#[rustfmt::skip]
static NB_NAMES_ZONES: ZoneNames = Names::new("Greenwich middeltid|Greenwich middeltid|østafrikansk tid|sentraleuropeisk normaltid|østafrikansk tid|Greenwich middeltid|vestafrikansk tid|Greenwich middeltid|Greenwich middeltid|sentralafrikansk tid|vestafrikansk tid|sentralafrikansk tid|østeuropeisk tid|tidssone for Marokko|sentraleuropeisk tid|Greenwich middeltid|Greenwich middeltid|\
    østafrikansk tid|østafrikansk tid|vestafrikansk tid|tidssone for Vest-Sahara|Greenwich middeltid|sentralafrikansk tid|sentralafrikansk tid|sørafrikansk tid|sentralafrikansk tid|østafrikansk tid|sentralafrikansk tid|sentralafrikansk tid|vestafrikansk tid|vestafrikansk tid|vestafrikansk tid|Greenwich middeltid|vestafrikansk tid|\
    sentralafrikansk tid|sentralafrikansk tid|vestafrikansk tid|sentralafrikansk tid|sørafrikansk tid|sørafrikansk tid|østafrikansk tid|Greenwich middeltid|østafrikansk tid|vestafrikansk tid|vestafrikansk tid|Greenwich middeltid|Greenwich middeltid|vestafrikansk tid|Greenwich middeltid|østeuropeisk normaltid|sentraleuropeisk normaltid|\
    sentralafrikansk tid|tidssone for Hawaii og Aleutene|alaskisk tid|normaltid for den nordamerikanske atlanterhavskysten|normaltid for den nordamerikanske atlanterhavskysten|normaltid for Brasilia|argentinsk normaltid|argentinsk normaltid|argentinsk normaltid|argentinsk normaltid|argentinsk normaltid|argentinsk normaltid|\
    argentinsk normaltid|normaltid for den nordamerikanske atlanterhavskysten|paraguayansk tid|normaltid for Brasilia|normaltid for det sentrale Nord-Amerika|normaltid for den nordamerikanske atlanterhavskysten|normaltid for Brasilia|normaltid for det sentrale Nord-Amerika|normaltid for den nordamerikanske atlanterhavskysten|\
    normaltid for Amazonas|colombiansk normaltid|tidssone for Rocky Mountains (USA)|argentinsk normaltid|tidssone for Rocky Mountains (USA)|normaltid for Amazonas|normaltid for den nordamerikanske østkysten|venezuelansk tid|argentinsk normaltid|tidssone for Fransk Guyana|normaltid for den nordamerikanske østkysten|\
    tidssone for det sentrale Nord-Amerika|normaltid for det sentrale Nord-Amerika|tidssone for Rocky Mountains (USA)|normaltid for den nordamerikanske østkysten|argentinsk normaltid|normaltid for det sentrale Nord-Amerika|chilensk tid|normaltid for Rocky Mountains (USA)|normaltid for Amazonas|\
    normaltid for den nordamerikanske atlanterhavskysten|Greenwich middeltid|tidssone for Yukon|normaltid for Rocky Mountains (USA)|tidssone for Rocky Mountains (USA)|tidssone for den nordamerikanske østkysten|normaltid for den nordamerikanske atlanterhavskysten|tidssone for Rocky Mountains (USA)|Acre normaltid|\
    normaltid for det sentrale Nord-Amerika|normaltid for Rocky Mountains (USA)|normaltid for Brasilia|tidssone for den nordamerikanske atlanterhavskysten|vestgrønlandsk tid|tidssone for den nordamerikanske atlanterhavskysten|tidssone for den nordamerikanske østkysten|normaltid for den nordamerikanske atlanterhavskysten|\
    normaltid for den nordamerikanske atlanterhavskysten|normaltid for det sentrale Nord-Amerika|ecuadoriansk tid|guyansk tid|tidssone for den nordamerikanske atlanterhavskysten|cubansk tid|normaltid for den meksikanske Stillehavskysten|tidssone for det sentrale Nord-Amerika|tidssone for den nordamerikanske østkysten|\
    tidssone for den nordamerikanske østkysten|tidssone for det sentrale Nord-Amerika|tidssone for den nordamerikanske østkysten|tidssone for den nordamerikanske østkysten|tidssone for den nordamerikanske østkysten|tidssone for den nordamerikanske østkysten|tidssone for Rocky Mountains (USA)|tidssone for den nordamerikanske østkysten|\
    normaltid for den nordamerikanske østkysten|argentinsk normaltid|alaskisk tid|tidssone for den nordamerikanske østkysten|normaltid for den nordamerikanske atlanterhavskysten|boliviansk tid|peruansk normaltid|tidssone for den nordamerikanske Stillehavskysten|tidssone for den nordamerikanske østkysten|\
    normaltid for den nordamerikanske atlanterhavskysten|normaltid for Brasilia|normaltid for det sentrale Nord-Amerika|normaltid for Amazonas|normaltid for den nordamerikanske atlanterhavskysten|normaltid for den nordamerikanske atlanterhavskysten|tidssone for det sentrale Nord-Amerika|normaltid for den meksikanske Stillehavskysten|\
    argentinsk normaltid|tidssone for det sentrale Nord-Amerika|normaltid for det sentrale Nord-Amerika|alaskisk tid|normaltid for det sentrale Nord-Amerika|tidssone for Saint-Pierre-et-Miquelon|tidssone for den nordamerikanske atlanterhavskysten|normaltid for det sentrale Nord-Amerika|uruguayansk normaltid|\
    normaltid for den nordamerikanske atlanterhavskysten|tidssone for den nordamerikanske østkysten|tidssone for den nordamerikanske østkysten|alaskisk tid|normaltid for Fernando de Noronha|tidssone for det sentrale Nord-Amerika|tidssone for det sentrale Nord-Amerika|tidssone for det sentrale Nord-Amerika|\
    tidssone for det sentrale Nord-Amerika|normaltid for den nordamerikanske østkysten|surinamsk tid|normaltid for Rocky Mountains (USA)|tidssone for den nordamerikanske østkysten|normaltid for den nordamerikanske atlanterhavskysten|normaltid for Amazonas|normaltid for den nordamerikanske atlanterhavskysten|tidssone for Punta Arenas|\
    tidssone for det sentrale Nord-Amerika|normaltid for Brasilia|normaltid for det sentrale Nord-Amerika|tidssone for det sentrale Nord-Amerika|Acre normaltid|normaltid for Brasilia|chilensk tid|normaltid for den nordamerikanske atlanterhavskysten|normaltid for Brasilia|østgrønlandsk tid|alaskisk tid|\
    normaltid for den nordamerikanske atlanterhavskysten|tidssone for Newfoundland|normaltid for den nordamerikanske atlanterhavskysten|normaltid for den nordamerikanske atlanterhavskysten|normaltid for den nordamerikanske atlanterhavskysten|normaltid for den nordamerikanske atlanterhavskysten|normaltid for det sentrale Nord-Amerika|\
    normaltid for det sentrale Nord-Amerika|tidssone for den nordamerikanske atlanterhavskysten|tidssone for den nordamerikanske Stillehavskysten|tidssone for den nordamerikanske østkysten|normaltid for den nordamerikanske atlanterhavskysten|tidssone for den nordamerikanske Stillehavskysten|tidssone for Yukon|\
    tidssone for det sentrale Nord-Amerika|alaskisk tid|vestaustralsk normaltid|tidssone for Davis|tidssone for Dumont d’Urville|østaustralsk tid|tidssone for Mawson|newzealandsk tid|tidssone for Palmer|tidssone for Rothera|tidssone for Syowa|tidssone for Troll|tidssone for Vostok|sentraleuropeisk tid|arabisk standardtid|østkasakhstansk tid|\
    tidssone for Jordan|Russisk (Petropavlovsk-Kamtsjatskij) normaltid|vestkasakhstansk tid|vestkasakhstansk tid|turkmensk normaltid|vestkasakhstansk tid|arabisk standardtid|arabisk standardtid|aserbajdsjansk normaltid|indokinesisk tid|normaltid for Krasnojarsk|østeuropeisk tid|kirgisisk tid|tidssone for Brunei Darussalam|indisk tid|\
    normaltid for Jakutsk|indisk tid|tidssone for Syria|bangladeshisk normaltid|østtimoresisk tid|tidssone for Persiabukta|tadsjikisk tid|østeuropeisk tid|østeuropeisk tid|østeuropeisk tid|normaltid for Hongkong|normaltid for Khovd|normaltid for Irkutsk|vestindonesisk tid|østindonesisk tid|israelsk tid|afghansk tid|\
    Russisk (Petropavlovsk-Kamtsjatskij) normaltid|pakistansk normaltid|nepalsk tid|normaltid for Jakutsk|normaltid for Krasnojarsk|malaysisk tid|malaysisk tid|arabisk standardtid|kinesisk normaltid|normaltid for Magadan|sentralindonesisk tid|filippinsk normaltid|tidssone for Persiabukta|østeuropeisk tid|normaltid for Krasnojarsk|\
    normaltid for Krasnojarsk|normaltid for Omsk|vestkasakhstansk tid|indokinesisk tid|vestindonesisk tid|koreansk normaltid|arabisk standardtid|østkasakhstansk tid|vestkasakhstansk tid|myanmarsk tid|arabisk standardtid|indokinesisk tid|normaltid for Magadan|usbekisk normaltid|koreansk normaltid|kinesisk normaltid|singaporsk tid|\
    normaltid for Magadan|normaltid for Taipei|usbekisk normaltid|georgisk normaltid|iransk normaltid|bhutansk tid|japansk normaltid|normaltid for Krasnojarsk|normaltid for Ulan Bator|tidssone for Ürümqi|normaltid for Vladivostok|indokinesisk tid|normaltid for Vladivostok|normaltid for Jakutsk|normaltid for Jekaterinburg|armensk normaltid|\
    asorisk tid|tidssone for den nordamerikanske atlanterhavskysten|vesteuropeisk tid|kappverdisk normaltid|vesteuropeisk tid|vesteuropeisk tid|Greenwich middeltid|tidssone for Sør-Georgia|Greenwich middeltid|normaltid for Falklandsøyene|sentralaustralsk tid|østaustralsk normaltid|sentralaustralsk tid|sentralaustralsk normaltid|\
    vest-sentralaustralsk normaltid|østaustralsk tid|østaustralsk normaltid|tidssone for Lord Howe-øya|østaustralsk tid|vestaustralsk normaltid|østaustralsk tid|sentraleuropeisk tid|sentraleuropeisk tid|Russisk (Samara) normaltid|østeuropeisk tid|sentraleuropeisk tid|sentraleuropeisk tid|sentraleuropeisk tid|sentraleuropeisk tid|\
    østeuropeisk tid|sentraleuropeisk tid|sentraleuropeisk tid|østeuropeisk tid|sentraleuropeisk tid|tidssone for Irland|sentraleuropeisk tid|tidssone for Guernsey|østeuropeisk tid|tidssone for Man|tidssone for Tyrkia|tidssone for Jersey|østeuropeisk normaltid|østeuropeisk tid|normaltid for Moskva|vesteuropeisk tid|sentraleuropeisk tid|\
    tidssone for Storbritannia|sentraleuropeisk tid|sentraleuropeisk tid|sentraleuropeisk tid|østeuropeisk tid|normaltid for Moskva|sentraleuropeisk tid|normaltid for Moskva|sentraleuropeisk tid|sentraleuropeisk tid|sentraleuropeisk tid|sentraleuropeisk tid|østeuropeisk tid|sentraleuropeisk tid|Russisk (Samara) normaltid|sentraleuropeisk tid|\
    sentraleuropeisk tid|Russisk (Samara) normaltid|normaltid for Moskva|sentraleuropeisk tid|østeuropeisk tid|sentraleuropeisk tid|østeuropeisk tid|sentraleuropeisk tid|Russisk (Samara) normaltid|sentraleuropeisk tid|sentraleuropeisk tid|sentraleuropeisk tid|østeuropeisk tid|normaltid for Moskva|sentraleuropeisk tid|sentraleuropeisk tid|\
    sentraleuropeisk tid|østafrikansk tid|tidssone for Indiahavet|tidssone for Christmasøya|tidssone for Kokosøyene|østafrikansk tid|tidssone for De franske sørterritorier|seychellisk tid|maldivisk tid|mauritisk normaltid|østafrikansk tid|tidssone for Réunion|normaltid for Apia|newzealandsk tid|tidssone for Bougainville|tidssone for Chatham|\
    tidssone for Påskeøya|vanuatisk normaltid|tidssone for Phoenixøyene|tidssone for Tokelau|fijiansk normaltid|tuvalsk tid|tidssone for Galápagosøyene|tidssone for Gambier|salomonsk tid|tidssone for Chamorro|normaltid for Hawaii og Aleutene|tidssone for Linjeøyene|tidssone for Kosrae|marshallesisk tid|marshallesisk tid|\
    tidssone for Marquesasøyene|samoansk normaltid|naurisk tid|tidssone for Niue|tidssone for Norfolkøya|kaledonsk normaltid|samoansk normaltid|palauisk tid|tidssone for Pitcairn|tidssone for Pohnpei|papuansk tid|normaltid for Cookøyene|tidssone for Chamorro|tahitisk tid|tidssone for Gilbertøyene|tongansk normaltid|tidssone for Chuukøyene|\
    tidssone for Wake Island|tidssone for Wallis- og Futunaøyene");

#[rustfmt::skip]
const NB_NAMES: NamesData = NamesData {
    regions: &NB_NAMES_REGIONS,
    languages: &NB_NAMES_LANGUAGES,
    currencies: &NB_NAMES_CURRENCIES,
    language_dialects: &NB_NAMES_LANGUAGE_DIALECTS,
    locale_pattern: "{0} ({1})",
    utc_name: "koordinert universaltid",
    gmt_positive: "GMT+{hour}:{minute}",
    gmt_negative: "GMT-{hour}:{minute}",
    zones: &NB_NAMES_ZONES,
    gmt_zero: "GMT+00:00",
};

#[rustfmt::skip]
const NB_BASE: LocaleData = LocaleData { number: NB_NUMBER, date: NB_DATE, names: NB_NAMES };

#[rustfmt::skip]
pub(super) static NB: LocaleData = NB_BASE;
