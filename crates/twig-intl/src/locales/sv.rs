// Generated from ICU 78.3 (CLDR 48.0); do not edit.

use super::{
    CurrencyNames, CurrencySymbols, DateData, LanguageNames, LocaleData, LocaleNames, MonthNames, Names,
    NamesData, NumberData, RegionNames, WeekdayNames, ZoneNames,
};

#[rustfmt::skip]
static SV_NUMBER_CURRENCY_SYMBOLS: CurrencySymbols = CurrencySymbols::new(&[
    (11u16, "Bds$"), (16u16, "BM$"), (19u16, "BR$"), (20u16, "BS$"),
    (24u16, "BZ$"), (25u16, "CA$"), (37u16, "Dkr"), (38u16, "RD$"),
    (40u16, "EG£"), (43u16, "€"), (60u16, "₪"), (64u16, "Ikr"),
    (65u16, "JM$"), (94u16, "MX$"), (100u16, "Nkr"), (120u16, "kr"),
    (143u16, "US$"), (150u16, "FCFA"), (151u16, "EC$"), (154u16, "F CFA"),
    (155u16, "CFPF"),
]);

#[rustfmt::skip]
const SV_NUMBER: NumberData = NumberData {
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
    currency_symbols: &SV_NUMBER_CURRENCY_SYMBOLS,
};

#[rustfmt::skip]
const SV_DATE_MONTHS_FORMAT_WIDE: MonthNames = MonthNames::new([
    "januari", "februari", "mars", "april",
    "maj", "juni", "juli", "augusti",
    "september", "oktober", "november", "december",
]);

#[rustfmt::skip]
const SV_DATE_MONTHS_FORMAT_ABBREVIATED: MonthNames = MonthNames::new([
    "jan.", "feb.", "mars", "apr.",
    "maj", "juni", "juli", "aug.",
    "sep.", "okt.", "nov.", "dec.",
]);

#[rustfmt::skip]
const SV_DATE_WEEKDAYS_WIDE: WeekdayNames = WeekdayNames::new([
    "söndag", "måndag", "tisdag", "onsdag",
    "torsdag", "fredag", "lördag",
]);

#[rustfmt::skip]
const SV_DATE_WEEKDAYS_ABBREVIATED: WeekdayNames = WeekdayNames::new([
    "sön", "mån", "tis", "ons",
    "tors", "fre", "lör",
]);

#[rustfmt::skip]
const SV_DATE_DATE_PATTERNS: [&str; 4] = ["yyyy'-'MM'-'dd", "d' 'MMM' 'yyyy", "d' 'MMMM' 'yyyy", "EEEE' 'd' 'MMMM' 'yyyy"];

#[rustfmt::skip]
const SV_DATE_TIME_PATTERNS: [&str; 4] = ["HH':'mm", "HH':'mm':'ss", "HH':'mm':'ss' 'z", "HH':'mm':'ss' 'zzzz"];

#[rustfmt::skip]
const SV_DATE_DATETIME_PATTERNS: [&str; 4] = ["{date} {time}", "{date} {time}", "{date} kl. {time}", "{date} kl. {time}"];

#[rustfmt::skip]
const SV_DATE: DateData = DateData {
    months_format_wide: SV_DATE_MONTHS_FORMAT_WIDE,
    months_format_abbreviated: SV_DATE_MONTHS_FORMAT_ABBREVIATED,
    months_standalone_wide: SV_DATE_MONTHS_FORMAT_WIDE,
    months_standalone_abbreviated: SV_DATE_MONTHS_FORMAT_ABBREVIATED,
    weekdays_wide: SV_DATE_WEEKDAYS_WIDE,
    weekdays_abbreviated: SV_DATE_WEEKDAYS_ABBREVIATED,
    first_weekday: 1u8,
    am: "fm",
    pm: "em",
    date_patterns: SV_DATE_DATE_PATTERNS,
    flexible_am: "fm",
    flexible_pm: "em",
    time_patterns: SV_DATE_TIME_PATTERNS,
    datetime_patterns: SV_DATE_DATETIME_PATTERNS,
};

#[rustfmt::skip]
static SV_NAMES_REGIONS: RegionNames = Names::new("Andorra|Förenade Arabemiraten|Afghanistan|Antigua och Barbuda|Anguilla|Albanien|Armenien|Angola|Antarktis|Argentina|Amerikanska Samoa|Österrike|Australien|Aruba|Åland|Azerbajdzjan|Bosnien och Hercegovina|Barbados|Bangladesh|Belgien|Burkina Faso|Bulgarien|Bahrain|Burundi|Benin|S:t Barthélemy|Bermuda|Brunei|Bolivia|Karibiska Nederländerna|\
    Brasilien|Bahamas|Bhutan|Bouvetön|Botswana|Belarus|Belize|Kanada|Kokosöarna|Kongo-Kinshasa|Centralafrikanska republiken|Kongo-Brazzaville|Schweiz|Elfenbenskusten|Cooköarna|Chile|Kamerun|Kina|Colombia|Costa Rica|Kuba|Kap Verde|Curaçao|Julön|Cypern|Tjeckien|Tyskland|Djibouti|Danmark|Dominica|Dominikanska republiken|Algeriet|Ecuador|Estland|\
    Egypten|Västsahara|Eritrea|Spanien|Etiopien|Finland|Fiji|Falklandsöarna|Mikronesien|Färöarna|Frankrike|Gabon|Storbritannien|Grenada|Georgien|Franska Guyana|Guernsey|Ghana|Gibraltar|Grönland|Gambia|Guinea|Guadeloupe|Ekvatorialguinea|Grekland|Sydgeorgien och Sydsandwichöarna|Guatemala|Guam|Guinea-Bissau|Guyana|Hongkong SAR|\
    Heardön och McDonaldöarna|Honduras|Kroatien|Haiti|Ungern|Indonesien|Irland|Israel|Isle of Man|Indien|Brittiska territoriet i Indiska oceanen|Irak|Iran|Island|Italien|Jersey|Jamaica|Jordanien|Japan|Kenya|Kirgizistan|Kambodja|Kiribati|Komorerna|S:t Kitts och Nevis|Nordkorea|Sydkorea|Kuwait|Caymanöarna|Kazakstan|Laos|Libanon|S:t Lucia|\
    Liechtenstein|Sri Lanka|Liberia|Lesotho|Litauen|Luxemburg|Lettland|Libyen|Marocko|Monaco|Moldavien|Montenegro|Saint-Martin|Madagaskar|Marshallöarna|Nordmakedonien|Mali|Myanmar (Burma)|Mongoliet|Macao SAR|Nordmarianerna|Martinique|Mauretanien|Montserrat|Malta|Mauritius|Maldiverna|Malawi|Mexiko|Malaysia|Moçambique|Namibia|Nya Kaledonien|\
    Niger|Norfolkön|Nigeria|Nicaragua|Nederländerna|Norge|Nepal|Nauru|Niue|Nya Zeeland|Oman|Panama|Peru|Franska Polynesien|Papua Nya Guinea|Filippinerna|Pakistan|Polen|S:t Pierre och Miquelon|Pitcairnöarna|Puerto Rico|Palestinska territorierna|Portugal|Palau|Paraguay|Qatar|Réunion|Rumänien|Serbien|Ryssland|Rwanda|Saudiarabien|Salomonöarna|\
    Seychellerna|Sudan|Sverige|Singapore|S:t Helena|Slovenien|Svalbard och Jan Mayen|Slovakien|Sierra Leone|San Marino|Senegal|Somalia|Surinam|Sydsudan|São Tomé och Príncipe|El Salvador|Sint Maarten|Syrien|Eswatini|Turks- och Caicosöarna|Tchad|Franska sydterritorierna|Togo|Thailand|Tadzjikistan|Tokelauöarna|Östtimor|Turkmenistan|Tunisien|\
    Tonga|Turkiet|Trinidad och Tobago|Tuvalu|Taiwan|Tanzania|Ukraina|Uganda|USA:s yttre öar|USA|Uruguay|Uzbekistan|Vatikanstaten|S:t Vincent och Grenadinerna|Venezuela|Brittiska Jungfruöarna|Amerikanska Jungfruöarna|Vietnam|Vanuatu|Wallis- och Futunaöarna|Samoa|Jemen|Mayotte|Sydafrika|Zambia|Zimbabwe");

#[rustfmt::skip]
static SV_NAMES_LANGUAGES: LanguageNames = Names::new("afar|abchaziska|avestiska|afrikaans|akan|amhariska|aragonesiska|arabiska|assamesiska|avariska|aymara|azerbajdzjanska|basjkiriska|belarusiska|bulgariska|bhojpuri|bislama|bambara|bengali|tibetanska|bretonska|bosniska|katalanska|tjetjenska|chamorro|korsikanska|cree|tjeckiska|kyrkslaviska|tjuvasjiska|walesiska|danska|tyska|divehi|dzongkha|\
    ewe|grekiska|engelska|esperanto|spanska|estniska|baskiska|persiska|fulani|finska|fijianska|färöiska|franska|västfrisiska|iriska|skotsk gaeliska|galiciska|guaraní|gujarati|manx|hausa|hebreiska|hindi|hirimotu|kroatiska|haitiska|ungerska|armeniska|herero|interlingua|indonesiska|interlingue|igbo|szezuan i|inupiak|indonesiska|ido|isländska|\
    italienska|inuktitut|hebreiska|japanska|jiddisch|javanesiska|javanesiska|georgiska|kikongo|kikuyu|kuanyama|kazakiska|grönländska|kambodjanska|kannada|koreanska|kanuri|kashmiriska|kurdiska|kome|korniska|kirgiziska|latin|luxemburgiska|luganda|limburgiska|lingala|laotiska|litauiska|luba-katanga|lettiska|malagassiska|marshalliska|maori|\
    makedonska|malayalam|mongoliska|rumänska|marathi|malajiska|maltesiska|burmesiska|nauruanska|norskt bokmål|nordndebele|nepalesiska|ndonga|nederländska|nynorska|norska|sydndebele|navaho|nyanja|occitanska|odjibwa|oromo|oriya|ossetiska|punjabi|pali|polska|afghanska|portugisiska|quechua|rätoromanska|rundi|rumänska|ryska|kinjarwanda|sanskrit|\
    sardinska|sindhi|nordsamiska|sango|serbiska (latinska)|singalesiska|slovakiska|slovenska|samoanska|shona|somaliska|albanska|serbiska|swati|sydsotho|sundanesiska|svenska|swahili|tamil|telugu|tadzjikiska|thailändska|tigrinja|turkmeniska|filippinska|tswana|tonganska|turkiska|tsonga|tatariska|akan|tahitiska|uiguriska|ukrainska|urdu|uzbekiska|\
    venda|vietnamesiska|volapük|vallonska|wolof|xhosa|jiddisch|yoruba|zhuang|kinesiska|zulu");

#[rustfmt::skip]
static SV_NAMES_CURRENCIES: CurrencyNames = Names::new("emiratisk dirham|afghansk afghani|albansk lek|armenisk dram|antillergulden|angolansk kwanza|argentinsk peso|australisk dollar|arubansk florin|azerbajdzjansk manat|bosnisk-hercegovinsk mark (konvertibel)|barbadisk dollar|bangladeshisk taka|bulgarisk lev|bahrainsk dinar|burundisk franc|bermudisk dollar|bruneisk dollar|boliviansk boliviano|\
    brasiliansk real|bahamansk dollar|bhutanesisk ngultrum|botswansk pula|belarusisk rubel|belizisk dollar|kanadensisk dollar|kongolesisk franc|schweizisk franc|chilensk peso|kinesisk yuan|colombiansk peso|costarikansk colón|kubansk peso (konvertibel)|kubansk peso|kapverdisk escudo|tjeckisk koruna|djiboutisk franc|dansk krona|\
    dominikansk peso|algerisk dinar|egyptiskt pund|eritreansk nakfa|etiopisk birr|euro|Fijidollar|Falklandspund|brittiskt pund|georgisk lari|ghanansk cedi|gibraltiskt pund|gambisk dalasi|guineansk franc|guatemalansk quetzal|Guyanadollar|Hongkongdollar|honduransk lempira|kroatisk kuna|haitisk gourde|ungersk forint|indonesisk rupie|\
    israelisk ny shekel|indisk rupie|irakisk dinar|iransk rial|isländsk krona|jamaicansk dollar|jordansk dinar|japansk yen|kenyansk shilling|kirgizisk som|kambodjansk riel|komorisk franc|nordkoreansk won|sydkoreansk won|kuwaitisk dinar|caymansk dollar|kazakisk tenge|laotisk kip|libanesiskt pund|srilankesisk rupie|liberiansk dollar|\
    lesothisk loti|libysk dinar|marockansk dirham|moldavisk leu|madagaskisk ariary|makedonisk denar|myanmarisk kyat|mongolisk tögrög|makanesisk pataca|mauretansk ouguiya|mauritisk rupie|maldivisk rufiyaa|malawisk kwacha|mexikansk peso|malaysisk ringgit|moçambikisk metical|namibisk dollar|nigeriansk naira|nicaraguansk córdoba|norsk krona|\
    nepalesisk rupie|nyzeeländsk dollar|omansk rial|panamansk balboa|peruansk sol|papuansk kina|filippinsk peso|pakistansk rupie|polsk zloty|paraguayansk guarani|qatarisk rial|rumänsk leu|serbisk dinar|rysk rubel|rwandisk franc|saudisk riyal|Salomondollar|seychellisk rupie|sudanesiskt pund|svensk krona|singaporiansk dollar|sankthelenskt pund|\
    sierraleonsk leone|sierraleonsk leone (1964—2022)|somalisk shilling|surinamesisk dollar|sydsudanesiskt pund|saotomeansk dobra|salvadoransk colón|syriskt pund|swaziländsk lilangeni|thailändsk baht|tadzjikisk somoni|turkmenistansk manat|tunisisk dinar|tongansk paʻanga|turkisk lira|Trinidaddollar|taiwanesisk dollar|tanzanisk shilling|\
    ukrainsk hryvnia|ugandisk shilling|amerikansk dollar|uruguayansk peso|uzbekisk sum|venezuelansk bolívar|vietnamesisk dong|vanuatisk vatu|västsamoansk tala|centralafrikansk franc|östkaribisk dollar|karibisk gulden|IMF särskild dragningsrätt|västafrikansk franc|CFP-franc|latinamerikansk sucre|jemenitisk rial|sydafrikansk rand|\
    zambisk kwacha|zimbabwiskt guld|Zimbabwe-dollar (2009)");

#[rustfmt::skip]
static SV_NAMES_LANGUAGE_DIALECTS: LocaleNames = Names::new("bulgariska (Bulgarien)|katalanska (Spanien)|tjeckiska (Tjeckien)|danska (Danmark)|österrikisk tyska|schweizisk högtyska|tyska (Tyskland)|grekiska (Grekland)|brittisk engelska|amerikansk engelska|europeisk spanska|mexikansk spanska|spanska (USA)|estniska (Estland)|finska (Finland)|franska (Belgien)|kanadensisk franska|schweizisk franska|\
    franska (Frankrike)|iriska (Irland)|kroatiska (Kroatien)|ungerska (Ungern)|isländska (Island)|italienska (Schweiz)|italienska (Italien)|japanska (Japan)|litauiska (Litauen)|lettiska (Lettland)|maltesiska (Malta)|norskt bokmål (Norge)|flamländska|nederländska (Nederländerna)|polska (Polen)|brasiliansk portugisiska|europeisk portugisiska|\
    rumänska (Rumänien)|ryska (Ryssland)|slovakiska (Slovakien)|slovenska (Slovenien)|serbiska (kyrilliska, Serbien)|serbiska (latinska)|svenska (Sverige)|turkiska (Turkiet)|ukrainska (Ukraina)|kinesiska (Hongkong SAR)|förenklad kinesiska|kinesiska (förenklad, Kina)|traditionell kinesiska|kinesiska (traditionell, Hongkong SAR)|\
    kinesiska (traditionell, Macao SAR)|kinesiska (traditionell, Taiwan)|kinesiska (Macao SAR)|kinesiska (Taiwan)");

#[rustfmt::skip]
static SV_NAMES_ZONES: ZoneNames = Names::new("Greenwichtid|Greenwichtid|östafrikansk tid|centraleuropeisk normaltid|östafrikansk tid|Greenwichtid|västafrikansk tid|Greenwichtid|Greenwichtid|centralafrikansk tid|västafrikansk tid|centralafrikansk tid|östeuropeisk tid|Marockotid|centraleuropeisk tid|Greenwichtid|Greenwichtid|östafrikansk tid|östafrikansk tid|västafrikansk tid|\
    Västsaharatid|Greenwichtid|centralafrikansk tid|centralafrikansk tid|sydafrikansk tid|centralafrikansk tid|östafrikansk tid|centralafrikansk tid|centralafrikansk tid|västafrikansk tid|västafrikansk tid|västafrikansk tid|Greenwichtid|västafrikansk tid|centralafrikansk tid|centralafrikansk tid|västafrikansk tid|centralafrikansk tid|\
    sydafrikansk tid|sydafrikansk tid|östafrikansk tid|Greenwichtid|östafrikansk tid|västafrikansk tid|västafrikansk tid|Greenwichtid|Greenwichtid|västafrikansk tid|Greenwichtid|östeuropeisk normaltid|centraleuropeisk normaltid|centralafrikansk tid|aleutisk tid|Alaskatid|nordamerikansk atlantnormaltid|nordamerikansk atlantnormaltid|\
    Brasilia, normaltid|östargentinsk normaltid|östargentinsk normaltid|östargentinsk normaltid|östargentinsk normaltid|östargentinsk normaltid|östargentinsk normaltid|östargentinsk normaltid|nordamerikansk atlantnormaltid|paraguayansk tid|Brasilia, normaltid|centralnordamerikansk normaltid|nordamerikansk atlantnormaltid|Brasilia, normaltid|\
    centralnordamerikansk normaltid|nordamerikansk atlantnormaltid|Amazonas, normaltid|colombiansk normaltid|Klippiga bergentid|östargentinsk normaltid|Klippiga bergentid|Amazonas, normaltid|östnordamerikansk normaltid|venezuelansk tid|östargentinsk normaltid|Franska Guyanatid|östnordamerikansk normaltid|centralnordamerikansk tid|\
    centralnordamerikansk normaltid|Klippiga bergentid|östnordamerikansk normaltid|östargentinsk normaltid|centralnordamerikansk normaltid|chilensk tid|Klippiga bergen, normaltid|Amazonas, normaltid|nordamerikansk atlantnormaltid|Greenwichtid|Yukontid|Klippiga bergen, normaltid|Klippiga bergentid|östnordamerikansk tid|\
    nordamerikansk atlantnormaltid|Klippiga bergentid|västbrasiliansk normaltid|centralnordamerikansk normaltid|Klippiga bergen, normaltid|Brasilia, normaltid|nordamerikansk atlanttid|västgrönländsk tid|nordamerikansk atlanttid|östnordamerikansk tid|nordamerikansk atlantnormaltid|nordamerikansk atlantnormaltid|centralnordamerikansk normaltid|\
    ecuadoriansk tid|Guyanatid|nordamerikansk atlanttid|kubansk tid|mexikansk stillahavstid, normaltid|centralnordamerikansk tid|östnordamerikansk tid|östnordamerikansk tid|centralnordamerikansk tid|östnordamerikansk tid|östnordamerikansk tid|östnordamerikansk tid|östnordamerikansk tid|Klippiga bergentid|östnordamerikansk tid|\
    östnordamerikansk normaltid|östargentinsk normaltid|Alaskatid|östnordamerikansk tid|nordamerikansk atlantnormaltid|boliviansk tid|peruansk normaltid|västnordamerikansk tid|östnordamerikansk tid|nordamerikansk atlantnormaltid|Brasilia, normaltid|centralnordamerikansk normaltid|Amazonas, normaltid|nordamerikansk atlantnormaltid|\
    nordamerikansk atlantnormaltid|centralnordamerikansk tid|mexikansk stillahavstid, normaltid|östargentinsk normaltid|centralnordamerikansk tid|centralnordamerikansk normaltid|Alaskatid|centralnordamerikansk normaltid|Saint-Pierre-et-Miquelon-tid|nordamerikansk atlanttid|centralnordamerikansk normaltid|uruguayansk normaltid|\
    nordamerikansk atlantnormaltid|östnordamerikansk tid|östnordamerikansk tid|Alaskatid|Fernando de Noronha, normaltid|centralnordamerikansk tid|centralnordamerikansk tid|centralnordamerikansk tid|centralnordamerikansk tid|östnordamerikansk normaltid|Surinamtid|Klippiga bergen, normaltid|östnordamerikansk tid|nordamerikansk atlantnormaltid|\
    Amazonas, normaltid|nordamerikansk atlantnormaltid|Punta Arenastid|centralnordamerikansk tid|Brasilia, normaltid|centralnordamerikansk normaltid|centralnordamerikansk tid|västbrasiliansk normaltid|Brasilia, normaltid|chilensk tid|nordamerikansk atlantnormaltid|Brasilia, normaltid|östgrönländsk tid|Alaskatid|nordamerikansk atlantnormaltid|\
    Newfoundlandtid|nordamerikansk atlantnormaltid|nordamerikansk atlantnormaltid|nordamerikansk atlantnormaltid|nordamerikansk atlantnormaltid|centralnordamerikansk normaltid|centralnordamerikansk normaltid|nordamerikansk atlanttid|västnordamerikansk tid|östnordamerikansk tid|nordamerikansk atlantnormaltid|västnordamerikansk tid|Yukontid|\
    centralnordamerikansk tid|Alaskatid|västaustralisk normaltid|Davistid|Dumont d’Urville-tid|östaustralisk tid|Mawsontid|nyzeeländsk tid|Palmertid|Rotheratid|Syowatid|Trolltid|Vostoktid|centraleuropeisk tid|saudiarabisk normaltid|östkazakstansk tid|Jordanientid|Kamtjatkanormaltid|västkazakstansk tid|västkazakstansk tid|turkmensk normaltid|\
    västkazakstansk tid|saudiarabisk normaltid|saudiarabisk normaltid|azerbajdzjansk normaltid|indokinesisk tid|Krasnojarsk, normaltid|östeuropeisk tid|kirgizisk tid|Bruneitid|indisk tid|Jakutsk, normaltid|indisk tid|Syrientid|bangladeshisk normaltid|östtimorisk tid|Persiska vikentid|Tadzjikistantid|östeuropeisk tid|östeuropeisk tid|\
    östeuropeisk tid|Hongkong, normaltid|Chovd, normaltid|Irkutsk, normaltid|västindonesisk tid|östindonesisk tid|israelisk tid|afghansk tid|Kamtjatkanormaltid|pakistansk normaltid|nepalesisk tid|Jakutsk, normaltid|Krasnojarsk, normaltid|malaysisk tid|malaysisk tid|saudiarabisk normaltid|kinesisk normaltid|Magadan, normaltid|\
    centralindonesisk tid|filippinsk normaltid|Persiska vikentid|östeuropeisk tid|Krasnojarsk, normaltid|Krasnojarsk, normaltid|Omsk, normaltid|västkazakstansk tid|indokinesisk tid|västindonesisk tid|koreansk normaltid|saudiarabisk normaltid|östkazakstansk tid|västkazakstansk tid|burmesisk tid|saudiarabisk normaltid|indokinesisk tid|\
    Magadan, normaltid|uzbekisk normaltid|koreansk normaltid|kinesisk normaltid|Singaporetid|Magadan, normaltid|Taipei, normaltid|uzbekisk normaltid|georgisk normaltid|iransk normaltid|bhutansk tid|japansk normaltid|Krasnojarsk, normaltid|Ulaanbaatar, normaltid|Ürümqitid|Vladivostok, normaltid|indokinesisk tid|Vladivostok, normaltid|\
    Jakutsk, normaltid|Jekaterinburg, normaltid|armenisk normaltid|azorisk tid|nordamerikansk atlanttid|västeuropeisk tid|Kap Verde, normaltid|västeuropeisk tid|västeuropeisk tid|Greenwichtid|sydgeorgisk tid|Greenwichtid|Falklandsöarna, normaltid|centralaustralisk tid|östaustralisk normaltid|centralaustralisk tid|centralaustralisk normaltid|\
    västcentralaustralisk normaltid|östaustralisk tid|östaustralisk normaltid|Lord Howetid|östaustralisk tid|västaustralisk normaltid|östaustralisk tid|centraleuropeisk tid|centraleuropeisk tid|Samaranormaltid|östeuropeisk tid|centraleuropeisk tid|centraleuropeisk tid|centraleuropeisk tid|centraleuropeisk tid|östeuropeisk tid|\
    centraleuropeisk tid|centraleuropeisk tid|östeuropeisk tid|centraleuropeisk tid|Irlandtid|centraleuropeisk tid|Guernseytid|östeuropeisk tid|Isle of Mantid|turkisk normaltid|Jerseytid|östeuropeisk normaltid|östeuropeisk tid|Moskva, normaltid|västeuropeisk tid|centraleuropeisk tid|Storbritannientid|centraleuropeisk tid|centraleuropeisk tid|\
    centraleuropeisk tid|östeuropeisk tid|Moskva, normaltid|centraleuropeisk tid|Moskva, normaltid|centraleuropeisk tid|centraleuropeisk tid|centraleuropeisk tid|centraleuropeisk tid|östeuropeisk tid|centraleuropeisk tid|Samaranormaltid|centraleuropeisk tid|centraleuropeisk tid|Samaranormaltid|Moskva, normaltid|centraleuropeisk tid|\
    östeuropeisk tid|centraleuropeisk tid|östeuropeisk tid|centraleuropeisk tid|Samaranormaltid|centraleuropeisk tid|centraleuropeisk tid|centraleuropeisk tid|östeuropeisk tid|Moskva, normaltid|centraleuropeisk tid|centraleuropeisk tid|centraleuropeisk tid|östafrikansk tid|Brittiska Indiska oceanöarnas tid|Julöns tid|Keelingöarnas tid|\
    östafrikansk tid|Franska Sydterritoriernas tid|Seychellernatid|Maldivernatid|Mauritius, normaltid|östafrikansk tid|Réuniontid|Apia, normaltid|nyzeeländsk tid|Bougainvilletid|Chathamtid|Påskötid|Vanuatu, normaltid|Enderburytid|Tokelautid|Fiji, normaltid|Tuvalutid|Galápagostid|Gambiertid|Salomonöarnas tid|Chamorrotid|Honolulu, normaltid|\
    Lineöarnas tid|Kosraetid|Marshallöarnas tid|Marshallöarnas tid|Marquesastid|samoansk normaltid|Naurutid|Niuetid|Norfolköns tid|Nya Kaledonien, normaltid|samoansk normaltid|Palautid|Pitcairntid|Ponapetid|Papua Nya Guineas tid|Cooköarnas normaltid|Chamorrotid|Tahititid|Kiribatitid|Tonga, normaltid|Chuuktid|Wakeöarnas tid|\
    Wallis- och Futunaöarnas tid");

#[rustfmt::skip]
const SV_NAMES: NamesData = NamesData {
    regions: &SV_NAMES_REGIONS,
    languages: &SV_NAMES_LANGUAGES,
    currencies: &SV_NAMES_CURRENCIES,
    language_dialects: &SV_NAMES_LANGUAGE_DIALECTS,
    locale_pattern: "{0} ({1})",
    utc_name: "koordinerad universell tid",
    gmt_positive: "GMT+{hour}:{minute}",
    gmt_negative: "GMT−{hour}:{minute}",
    zones: &SV_NAMES_ZONES,
    gmt_zero: "GMT+00:00",
};

#[rustfmt::skip]
const SV_BASE: LocaleData = LocaleData { number: SV_NUMBER, date: SV_DATE, names: SV_NAMES };

#[rustfmt::skip]
pub(super) static SV: LocaleData = SV_BASE;
