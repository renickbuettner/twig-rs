// Generated from ICU 78.3 (CLDR 48.0); do not edit.

use super::{
    CurrencyNames, CurrencySymbols, DateData, LanguageNames, LocaleData, LocaleNames, MonthNames, Names,
    NamesData, NumberData, RegionNames, WeekdayNames, ZoneNames,
};

#[rustfmt::skip]
static HR_NUMBER_CURRENCY_SYMBOLS: CurrencySymbols = CurrencySymbols::new(&[
    (43u16, "€"), (56u16, "kn"), (150u16, "FCFA"), (152u16, "Cg."),
    (154u16, "F CFA"),
]);

#[rustfmt::skip]
const HR_NUMBER: NumberData = NumberData {
    decimal: ',',
    grouping: '.',
    minus: "−",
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
    currency_symbols: &HR_NUMBER_CURRENCY_SYMBOLS,
};

#[rustfmt::skip]
const HR_DATE_MONTHS_FORMAT_WIDE: MonthNames = MonthNames::new([
    "siječnja", "veljače", "ožujka", "travnja",
    "svibnja", "lipnja", "srpnja", "kolovoza",
    "rujna", "listopada", "studenoga", "prosinca",
]);

#[rustfmt::skip]
const HR_DATE_MONTHS_FORMAT_ABBREVIATED: MonthNames = MonthNames::new([
    "sij", "velj", "ožu", "tra",
    "svi", "lip", "srp", "kol",
    "ruj", "lis", "stu", "pro",
]);

#[rustfmt::skip]
const HR_DATE_MONTHS_STANDALONE_WIDE: MonthNames = MonthNames::new([
    "siječanj", "veljača", "ožujak", "travanj",
    "svibanj", "lipanj", "srpanj", "kolovoz",
    "rujan", "listopad", "studeni", "prosinac",
]);

#[rustfmt::skip]
const HR_DATE_WEEKDAYS_WIDE: WeekdayNames = WeekdayNames::new([
    "nedjelja", "ponedjeljak", "utorak", "srijeda",
    "četvrtak", "petak", "subota",
]);

#[rustfmt::skip]
const HR_DATE_WEEKDAYS_ABBREVIATED: WeekdayNames = WeekdayNames::new([
    "ned", "pon", "uto", "sri",
    "čet", "pet", "sub",
]);

#[rustfmt::skip]
const HR_DATE_DATE_PATTERNS: [&str; 4] = ["dd'. 'MM'. 'yyyy'.'", "d'. 'MMM' 'yyyy'.'", "d'. 'MMMM' 'yyyy'.'", "EEEE', 'd'. 'MMMM' 'yyyy'.'"];

#[rustfmt::skip]
const HR_DATE_TIME_PATTERNS: [&str; 4] = ["HH':'mm", "HH':'mm':'ss", "HH':'mm':'ss' 'z", "HH':'mm':'ss' ('zzzz')'"];

#[rustfmt::skip]
const HR_DATE_DATETIME_PATTERNS: [&str; 4] = ["{date} {time}", "{date} {time}", "{date} u {time}", "{date} u {time}"];

#[rustfmt::skip]
const HR_DATE: DateData = DateData {
    months_format_wide: HR_DATE_MONTHS_FORMAT_WIDE,
    months_format_abbreviated: HR_DATE_MONTHS_FORMAT_ABBREVIATED,
    months_standalone_wide: HR_DATE_MONTHS_STANDALONE_WIDE,
    months_standalone_abbreviated: HR_DATE_MONTHS_FORMAT_ABBREVIATED,
    weekdays_wide: HR_DATE_WEEKDAYS_WIDE,
    weekdays_abbreviated: HR_DATE_WEEKDAYS_ABBREVIATED,
    first_weekday: 1u8,
    am: "AM",
    pm: "PM",
    date_patterns: HR_DATE_DATE_PATTERNS,
    flexible_am: "AM",
    flexible_pm: "PM",
    time_patterns: HR_DATE_TIME_PATTERNS,
    datetime_patterns: HR_DATE_DATETIME_PATTERNS,
};

#[rustfmt::skip]
static HR_NAMES_REGIONS: RegionNames = Names::new("Andora|Ujedinjeni Arapski Emirati|Afganistan|Antigva i Barbuda|Angvila|Albanija|Armenija|Angola|Antarktika|Argentina|Američka Samoa|Austrija|Australija|Aruba|Ålandski otoci|Azerbajdžan|Bosna i Hercegovina|Barbados|Bangladeš|Belgija|Burkina Faso|Bugarska|Bahrein|Burundi|Benin|Saint Barthélemy|Bermudi|Brunej|Bolivija|\
    Karipski otoci Nizozemske|Brazil|Bahami|Butan|Otok Bouvet|Bocvana|Bjelorusija|Belize|Kanada|Kokosovi (Keelingovi) Otoci|Kongo - Kinshasa|Srednjoafrička Republika|Kongo - Brazzaville|Švicarska|Obala Bjelokosti|Cookovi Otoci|Čile|Kamerun|Kina|Kolumbija|Kostarika|Kuba|Zelenortska Republika|Curaçao|Božićni Otok|Cipar|Češka|Njemačka|Džibuti|\
    Danska|Dominika|Dominikanska Republika|Alžir|Ekvador|Estonija|Egipat|Zapadna Sahara|Eritreja|Španjolska|Etiopija|Finska|Fidži|Falklandski Otoci|Mikronezija|Farski Otoci|Francuska|Gabon|Ujedinjeno Kraljevstvo|Grenada|Gruzija|Francuska Gijana|Guernsey|Gana|Gibraltar|Grenland|Gambija|Gvineja|Guadalupe|Ekvatorska Gvineja|Grčka|\
    Južna Georgia i Otoci Južni Sandwich|Gvatemala|Guam|Gvineja Bisau|Gvajana|PUP Hong Kong Kina|Otoci Heard i McDonald|Honduras|Hrvatska|Haiti|Mađarska|Indonezija|Irska|Izrael|Otok Man|Indija|Britanski Indijskooceanski Teritorij|Irak|Iran|Island|Italija|Jersey|Jamajka|Jordan|Japan|Kenija|Kirgistan|Kambodža|Kiribati|Komori|\
    Sveti Kristofor i Nevis|Sjeverna Koreja|Južna Koreja|Kuvajt|Kajmanski Otoci|Kazahstan|Laos|Libanon|Sveta Lucija|Lihtenštajn|Šri Lanka|Liberija|Lesoto|Litva|Luksemburg|Latvija|Libija|Maroko|Monako|Moldavija|Crna Gora|Saint Martin|Madagaskar|Maršalovi Otoci|Sjeverna Makedonija|Mali|Mjanmar (Burma)|Mongolija|PUP Makao Kina|\
    Sjevernomarijanski Otoci|Martinik|Mauretanija|Montserrat|Malta|Mauricijus|Maldivi|Malavi|Meksiko|Malezija|Mozambik|Namibija|Nova Kaledonija|Niger|Otok Norfolk|Nigerija|Nikaragva|Nizozemska|Norveška|Nepal|Nauru|Niue|Novi Zeland|Oman|Panama|Peru|Francuska Polinezija|Papua Nova Gvineja|Filipini|Pakistan|Poljska|Sveti Petar i Mikelon|\
    Pitcairnovi Otoci|Portoriko|Palestinsko područje|Portugal|Palau|Paragvaj|Katar|Réunion|Rumunjska|Srbija|Rusija|Ruanda|Saudijska Arabija|Salomonovi Otoci|Sejšeli|Sudan|Švedska|Singapur|Sveta Helena|Slovenija|Svalbard i Jan Mayen|Slovačka|Sijera Leone|San Marino|Senegal|Somalija|Surinam|Južni Sudan|Sveti Toma i Princip|Salvador|\
    Sint Maarten|Sirija|Esvatini|Otoci Turks i Caicos|Čad|Francuski Južni Teritoriji|Togo|Tajland|Tadžikistan|Tokelau|Timor-Leste|Turkmenistan|Tunis|Tonga|Turska|Trinidad i Tobago|Tuvalu|Tajvan|Tanzanija|Ukrajina|Uganda|Mali udaljeni otoci SAD-a|Sjedinjene Američke Države|Urugvaj|Uzbekistan|Vatikan|Sveti Vincent i Grenadini|Venezuela|\
    Britanski Djevičanski Otoci|Američki Djevičanski Otoci|Vijetnam|Vanuatu|Wallis i Futuna|Samoa|Jemen|Mayotte|Južnoafrička Republika|Zambija|Zimbabve");

#[rustfmt::skip]
static HR_NAMES_LANGUAGES: LanguageNames = Names::new("afarski|abhaski|avestički|afrikaans|akanski|amharski|aragonski|arapski|asamski|avarski|ajmarski|azerbajdžanski|baškirski|bjeloruski|bugarski|bhojpuri|bislama|bambara|bangla|tibetski|bretonski|bosanski|katalonski|čečenski|chamorro|korzički|cree|češki|crkvenoslavenski|čuvaški|velški|danski|njemački|divehi|dzongkha|ewe|grčki|engleski|\
    esperanto|španjolski|estonski|baskijski|perzijski|fula|finski|fidžijski|ferojski|francuski|zapadnofrizijski|irski|škotski gaelski|galicijski|gvaranski|gudžaratski|manski|hausa|hebrejski|hindski|hiri motu|hrvatski|haićanski kreolski|mađarski|armenski|herero|interlingua|indonezijski|interligua|igbo|sichuan ji|inupiaq|indonezijski|ido|\
    islandski|talijanski|inuktitut|hebrejski|japanski|jidiš|javanski|javanski|gruzijski|kongo|kikuyu|kuanyama|kazaški|kalaallisut|kmerski|karnatački|korejski|kanuri|kašmirski|kurdski|komi|kornski|kirgiski|latinski|luksemburški|ganda|limburški|lingala|laoski|litavski|luba-katanga|latvijski|malgaški|maršalski|maorski|makedonski|malajalamski|\
    mongolski|rumunjski|marathski|malajski|malteški|burmanski|nauru|norveški bokmål|sjeverni ndebele|nepalski|ndonga|nizozemski|norveški nynorsk|norveški|južni ndebele|navajo|njandža|okcitanski|ojibwa|oromski|orijski|osetski|pandžapski|pali|poljski|paštunski|portugalski|kečuanski|retoromanski|rundi|rumunjski|ruski|kinyarwanda|sanskrtski|\
    sardski|sindski|sjeverni sami|sango|srpski (latinica)|sinhaleški|slovački|slovenski|samoanski|shona|somalski|albanski|srpski|svati|sesotski|sundanski|švedski|svahili|tamilski|teluški|tadžički|tajlandski|tigrinja|turkmenski|filipinski|cvana|tonganski|turski|tsonga|tatarski|akanski|tahićanski|ujgurski|ukrajinski|urdski|uzbečki|venda|\
    vijetnamski|volapük|valonski|volof|xhosa|jidiš|jorupski|zhuang|kineski|zulu");

#[rustfmt::skip]
static HR_NAMES_CURRENCIES: CurrencyNames = Names::new("UAE dirham|afganistanski afgani|albanski lek|armenski dram|nizozemskoantilski gulden|angolska kvanza|argentinski pezo|australski dolar|arupski florin|azerbajdžanski manat|konvertibilna marka|barbadoski dolar|bangladeška taka|bugarski lev|bahreinski dinar|burundski franak|bermudski dolar|brunejski dolar|bolivijski bolivijano|\
    brazilski real|bahamski dolar|butanski ngultrum|bocvanska pula|bjeloruski rubalj|belizeanski dolar|kanadski dolar|kongoanski franak|švicarski franak|čileanski pezo|kineski yuan|kolumbijski pezo|kostarikanski kolon|kubanski konvertibilni pezo|kubanski pezo|zelenortski eskudo|češka kruna|džibutski franak|danska kruna|dominikanski pezo|\
    alžirski dinar|egipatska funta|eritrejska nakfa|etiopski bir|euro|fidžijski dolar|falklandska funta|britanska funta|gruzijski lari|ganski cedi|gibraltarska funta|gambijski dalas|gvinejski franak|gvatemalski kvecal|gvajanski dolar|hongkonški dolar|honduraška lempira|hrvatska kuna|haićanski gourd|mađarska forinta|indonezijska rupija|\
    novi izraelski šekel|indijska rupija|irački dinar|iranski rijal|islandska kruna|jamajčanski dolar|jordanski dinar|japanski jen|kenijski šiling|kirgiski som|kambodžanski rijal|komorski franak|sjevernokorejski won|južnokorejski won|kuvajtski dinar|kajmanski dolar|kazahstanski tenge|laoski kip|libanonska funta|šrilankanska rupija|\
    liberijski dolar|lesotski loti|libijski dinar|marokanski dirham|moldavski lej|malgaški arijari|makedonski denar|mjanmarski kjat|mongolski tugrik|makaoška pataka|mauretanska ouguja|mauricijska rupija|maldivijska rufija|malavijska kvača|meksički pezo|malezijski ringit|mozambički metikal|namibijski dolar|nigerijska naira|\
    nikaragvanska zlatna kordoba|norveška kruna|nepalska rupija|novozelandski dolar|omanski rijal|panamska balboa|peruanski sol|kina Papue Nove Gvineje|filipinski pezo|pakistanska rupija|poljska zlota|paragvajski gvarani|katarski rial|rumunjski lej|srpski dinar|ruski rubalj|ruandski franak|saudijski rijal|solmonskootočni dolar|\
    sejšelska rupija|sudanska funta|švedska kruna|singapurski dolar|svetohelenska funta|sijeraleonski leone|sijeraleonski leone (1964—2022)|somalijski šiling|surinamski dolar|južnosudanska funta|dobra Svetog Tome i Principa|salvadorski kolon|sirijska funta|svazi lilangeni|tajlandski baht|tadžikistanski somoni|turkmenistanski manat|\
    tuniski dinar|tongaška pa’anga|turska lira|trininadtobaški dolar|novotajvanski dolar|tanzanijski šiling|ukrajinska hrivnja|ugandski šiling|američki dolar|urugvajski pezo|uzbekistanski som|venezuelanski bolivar|vijetnamski dong|vanuatski vatu|samoanska tala|CFA franak BEAC|istočnokaripski dolar|karipski gulden|posebna crtaća prava|\
    CFA franak BCEAO|CFP franak|sukre|jemenski rijal|južnoafrički rand|zambijska kvača|zimbabveansko zlato|zimbabveanski dolar (2009)");

#[rustfmt::skip]
static HR_NAMES_LANGUAGE_DIALECTS: LocaleNames = Names::new("bugarski (Bugarska)|katalonski (Španjolska)|češki (Češka)|danski (Danska)|austrijski njemački|gornjonjemački (švicarski)|njemački (Njemačka)|grčki (Grčka)|britanski engleski|američki engleski|europski španjolski|meksički španjolski|španjolski (Sjedinjene Američke Države)|estonski (Estonija)|finski (Finska)|francuski (Belgija)|\
    kanadski francuski|švicarski francuski|francuski (Francuska)|irski (Irska)|hrvatski (Hrvatska)|mađarski (Mađarska)|islandski (Island)|talijanski (Švicarska)|talijanski (Italija)|japanski (Japan)|litavski (Litva)|latvijski (Latvija)|malteški (Malta)|norveški bokmål (Norveška)|flamanski|nizozemski (Nizozemska)|poljski (Poljska)|\
    brazilski portugalski|europski portugalski|rumunjski (Rumunjska)|ruski (Rusija)|slovački (Slovačka)|slovenski (Slovenija)|srpski (ćirilica, Srbija)|srpski (latinica)|švedski (Švedska)|turski (Turska)|ukrajinski (Ukrajina)|kineski (PUP Hong Kong Kina)|kineski (pojednostavljeni)|kineski (pojednostavljeno pismo, Kina)|\
    kineski (tradicionalni)|kineski (tradicionalno pismo, PUP Hong Kong Kina)|kineski (tradicionalno pismo, PUP Makao Kina)|kineski (tradicionalno pismo, Tajvan)|kineski (PUP Makao Kina)|kineski (Tajvan)");

#[rustfmt::skip]
static HR_NAMES_ZONES: ZoneNames = Names::new("univerzalno vrijeme|univerzalno vrijeme|istočnoafričko vrijeme|srednjoeuropsko standardno vrijeme|istočnoafričko vrijeme|univerzalno vrijeme|zapadnoafričko vrijeme|univerzalno vrijeme|univerzalno vrijeme|srednjoafričko vrijeme|zapadnoafričko vrijeme|srednjoafričko vrijeme|istočnoeuropsko vrijeme|Maroko|srednjoeuropsko vrijeme|\
    univerzalno vrijeme|univerzalno vrijeme|istočnoafričko vrijeme|istočnoafričko vrijeme|zapadnoafričko vrijeme|Zapadna Sahara|univerzalno vrijeme|srednjoafričko vrijeme|srednjoafričko vrijeme|južnoafričko vrijeme|srednjoafričko vrijeme|istočnoafričko vrijeme|srednjoafričko vrijeme|srednjoafričko vrijeme|zapadnoafričko vrijeme|\
    zapadnoafričko vrijeme|zapadnoafričko vrijeme|univerzalno vrijeme|zapadnoafričko vrijeme|srednjoafričko vrijeme|srednjoafričko vrijeme|zapadnoafričko vrijeme|srednjoafričko vrijeme|južnoafričko vrijeme|južnoafričko vrijeme|istočnoafričko vrijeme|univerzalno vrijeme|istočnoafričko vrijeme|zapadnoafričko vrijeme|zapadnoafričko vrijeme|\
    univerzalno vrijeme|univerzalno vrijeme|zapadnoafričko vrijeme|univerzalno vrijeme|istočnoeuropsko standardno vrijeme|srednjoeuropsko standardno vrijeme|srednjoafričko vrijeme|havajsko-aleutsko vrijeme|aljaško vrijeme|atlantsko standardno vrijeme|atlantsko standardno vrijeme|brazilsko standardno vrijeme|argentinsko standardno vrijeme|\
    argentinsko standardno vrijeme|argentinsko standardno vrijeme|argentinsko standardno vrijeme|argentinsko standardno vrijeme|argentinsko standardno vrijeme|argentinsko standardno vrijeme|atlantsko standardno vrijeme|paragvajsko vrijeme|brazilsko standardno vrijeme|središnje standardno vrijeme|atlantsko standardno vrijeme|\
    brazilsko standardno vrijeme|središnje standardno vrijeme|atlantsko standardno vrijeme|amazonsko standardno vrijeme|kolumbijsko standardno vrijeme|planinsko vrijeme|argentinsko standardno vrijeme|planinsko vrijeme|amazonsko standardno vrijeme|istočno standardno vrijeme|venezuelsko vrijeme|argentinsko standardno vrijeme|\
    vrijeme Francuske Gijane|istočno standardno vrijeme|središnje vrijeme|središnje standardno vrijeme|planinsko vrijeme|istočno standardno vrijeme|argentinsko standardno vrijeme|središnje standardno vrijeme|čileansko vrijeme|planinsko standardno vrijeme|amazonsko standardno vrijeme|atlantsko standardno vrijeme|univerzalno vrijeme|\
    jukonško vrijeme|planinsko standardno vrijeme|planinsko vrijeme|istočno vrijeme|atlantsko standardno vrijeme|planinsko vrijeme|Acre standardno vrijeme|središnje standardno vrijeme|planinsko standardno vrijeme|brazilsko standardno vrijeme|atlantsko vrijeme|zapadnogrenlandsko vrijeme|atlantsko vrijeme|istočno vrijeme|\
    atlantsko standardno vrijeme|atlantsko standardno vrijeme|središnje standardno vrijeme|ekvadorsko vrijeme|gvajansko vrijeme|atlantsko vrijeme|kubansko vrijeme|meksičko pacifičko standardno vrijeme|središnje vrijeme|istočno vrijeme|istočno vrijeme|središnje vrijeme|istočno vrijeme|istočno vrijeme|istočno vrijeme|istočno vrijeme|\
    planinsko vrijeme|istočno vrijeme|istočno standardno vrijeme|argentinsko standardno vrijeme|aljaško vrijeme|istočno vrijeme|atlantsko standardno vrijeme|bolivijsko vrijeme|peruansko standardno vrijeme|pacifičko vrijeme|istočno vrijeme|atlantsko standardno vrijeme|brazilsko standardno vrijeme|središnje standardno vrijeme|\
    amazonsko standardno vrijeme|atlantsko standardno vrijeme|atlantsko standardno vrijeme|središnje vrijeme|meksičko pacifičko standardno vrijeme|argentinsko standardno vrijeme|središnje vrijeme|središnje standardno vrijeme|aljaško vrijeme|središnje standardno vrijeme|vrijeme za Sveti Petar i Mikelon|atlantsko vrijeme|\
    središnje standardno vrijeme|urugvajsko standardno vrijeme|atlantsko standardno vrijeme|istočno vrijeme|istočno vrijeme|aljaško vrijeme|standardno vrijeme grada Fernando de Noronha|središnje vrijeme|središnje vrijeme|središnje vrijeme|središnje vrijeme|istočno standardno vrijeme|surinamsko vrijeme|planinsko standardno vrijeme|\
    istočno vrijeme|atlantsko standardno vrijeme|amazonsko standardno vrijeme|atlantsko standardno vrijeme|Punta Arenas|središnje vrijeme|brazilsko standardno vrijeme|središnje standardno vrijeme|središnje vrijeme|Acre standardno vrijeme|brazilsko standardno vrijeme|čileansko vrijeme|atlantsko standardno vrijeme|brazilsko standardno vrijeme|\
    istočnogrenlandsko vrijeme|aljaško vrijeme|atlantsko standardno vrijeme|newfoundlandsko vrijeme|atlantsko standardno vrijeme|atlantsko standardno vrijeme|atlantsko standardno vrijeme|atlantsko standardno vrijeme|središnje standardno vrijeme|središnje standardno vrijeme|atlantsko vrijeme|pacifičko vrijeme|istočno vrijeme|\
    atlantsko standardno vrijeme|pacifičko vrijeme|jukonško vrijeme|središnje vrijeme|aljaško vrijeme|zapadnoaustralsko standardno vrijeme|vrijeme Davisa|vrijeme Dumont-d’Urvillea|istočnoaustralsko vrijeme|mawsonsko vrijeme|novozelandsko vrijeme|Palmer|vrijeme Rothere|vrijeme Syowe|Troll|vostočko vrijeme|srednjoeuropsko vrijeme|\
    arapsko standardno vrijeme|istočnokazahstansko vrijeme|Jordan|Petropavlovsk-kamčatsko standardno vrijeme|zapadnokazahstansko vrijeme|zapadnokazahstansko vrijeme|turkmenistansko standardno vrijeme|zapadnokazahstansko vrijeme|arapsko standardno vrijeme|arapsko standardno vrijeme|azerbajdžansko standardno vrijeme|indokinesko vrijeme|\
    krasnojarsko standardno vrijeme|istočnoeuropsko vrijeme|kirgistansko vrijeme|vrijeme za Brunej Darussalam|indijsko vrijeme|jakutsko standardno vrijeme|indijsko vrijeme|Sirija|bangladeško standardno vrijeme|istočnotimorsko vrijeme|zaljevsko standardno vrijeme|tadžikistansko vrijeme|istočnoeuropsko vrijeme|istočnoeuropsko vrijeme|\
    istočnoeuropsko vrijeme|hongkonško standardno vrijeme|hovdsko standardno vrijeme|irkutsko standardno vrijeme|zapadnoindonezijsko vrijeme|istočnoindonezijsko vrijeme|izraelsko vrijeme|afganistansko vrijeme|Petropavlovsk-kamčatsko standardno vrijeme|pakistansko standardno vrijeme|nepalsko vrijeme|jakutsko standardno vrijeme|\
    krasnojarsko standardno vrijeme|malezijsko vrijeme|malezijsko vrijeme|arapsko standardno vrijeme|kinesko standardno vrijeme|magadansko standardno vrijeme|srednjoindonezijsko vrijeme|filipinsko standardno vrijeme|zaljevsko standardno vrijeme|istočnoeuropsko vrijeme|krasnojarsko standardno vrijeme|krasnojarsko standardno vrijeme|\
    omsko standardno vrijeme|zapadnokazahstansko vrijeme|indokinesko vrijeme|zapadnoindonezijsko vrijeme|korejsko standardno vrijeme|arapsko standardno vrijeme|istočnokazahstansko vrijeme|zapadnokazahstansko vrijeme|mjanmarsko vrijeme|arapsko standardno vrijeme|indokinesko vrijeme|magadansko standardno vrijeme|\
    uzbekistansko standardno vrijeme|korejsko standardno vrijeme|kinesko standardno vrijeme|singapursko vrijeme|magadansko standardno vrijeme|tajpeško standardno vrijeme|uzbekistansko standardno vrijeme|gruzijsko standardno vrijeme|iransko standardno vrijeme|butansko vrijeme|japansko standardno vrijeme|krasnojarsko standardno vrijeme|\
    ulanbatorsko standardno vrijeme|Urumči|vladivostočko standardno vrijeme|indokinesko vrijeme|vladivostočko standardno vrijeme|jakutsko standardno vrijeme|jekaterinburško standardno vrijeme|armensko standardno vrijeme|azorsko vrijeme|atlantsko vrijeme|zapadnoeuropsko vrijeme|standardno vrijeme Zelenortskog otočja|zapadnoeuropsko vrijeme|\
    zapadnoeuropsko vrijeme|univerzalno vrijeme|vrijeme Južne Georgije|univerzalno vrijeme|falklandsko standardno vrijeme|srednjoaustralsko vrijeme|istočnoaustralsko standardno vrijeme|srednjoaustralsko vrijeme|srednjoaustralsko standardno vrijeme|australsko središnje zapadno standardno vrijeme|istočnoaustralsko vrijeme|\
    istočnoaustralsko standardno vrijeme|vrijeme otoka Lord Howe|istočnoaustralsko vrijeme|zapadnoaustralsko standardno vrijeme|istočnoaustralsko vrijeme|srednjoeuropsko vrijeme|srednjoeuropsko vrijeme|samarsko standardno vrijeme|istočnoeuropsko vrijeme|srednjoeuropsko vrijeme|srednjoeuropsko vrijeme|srednjoeuropsko vrijeme|\
    srednjoeuropsko vrijeme|istočnoeuropsko vrijeme|srednjoeuropsko vrijeme|srednjoeuropsko vrijeme|istočnoeuropsko vrijeme|srednjoeuropsko vrijeme|Irska|srednjoeuropsko vrijeme|Guernsey|istočnoeuropsko vrijeme|Otok Man|tursko standardno vrijeme|Jersey|istočnoeuropsko standardno vrijeme|istočnoeuropsko vrijeme|moskovsko standardno vrijeme|\
    zapadnoeuropsko vrijeme|srednjoeuropsko vrijeme|Ujedinjeno Kraljevstvo|srednjoeuropsko vrijeme|srednjoeuropsko vrijeme|srednjoeuropsko vrijeme|istočnoeuropsko vrijeme|moskovsko standardno vrijeme|srednjoeuropsko vrijeme|moskovsko standardno vrijeme|srednjoeuropsko vrijeme|srednjoeuropsko vrijeme|srednjoeuropsko vrijeme|\
    srednjoeuropsko vrijeme|istočnoeuropsko vrijeme|srednjoeuropsko vrijeme|samarsko standardno vrijeme|srednjoeuropsko vrijeme|srednjoeuropsko vrijeme|samarsko standardno vrijeme|moskovsko standardno vrijeme|srednjoeuropsko vrijeme|istočnoeuropsko vrijeme|srednjoeuropsko vrijeme|istočnoeuropsko vrijeme|srednjoeuropsko vrijeme|\
    samarsko standardno vrijeme|srednjoeuropsko vrijeme|srednjoeuropsko vrijeme|srednjoeuropsko vrijeme|istočnoeuropsko vrijeme|moskovsko standardno vrijeme|srednjoeuropsko vrijeme|srednjoeuropsko vrijeme|srednjoeuropsko vrijeme|istočnoafričko vrijeme|vrijeme Indijskog oceana|vrijeme Božićnog Otoka|vrijeme Kokosovih Otoka|\
    istočnoafričko vrijeme|vrijeme Francuskih Južnih Teritorija|sejšelsko vrijeme|maldivsko vrijeme|standardno vrijeme Mauricijusa|istočnoafričko vrijeme|vrijeme Reuniona|standardno vrijeme Apije|novozelandsko vrijeme|Bougainville|vrijeme Chathama|vrijeme Uskršnjeg otoka|standardno vrijeme Vanuatua|vrijeme Otoka Phoenix|vrijeme Tokelaua|\
    standardno vrijeme Fidžija|vrijeme Tuvalua|vrijeme Galapagosa|vrijeme Gambiera|vrijeme Salomonovih Otoka|standardno vrijeme Chamorra|havajsko-aleutsko standardno vrijeme|vrijeme Ekvatorskih otoka|vrijeme Kosrae|vrijeme Maršalovih Otoka|vrijeme Maršalovih Otoka|markižansko vrijeme|samoansko standardno vrijeme|vrijeme Naurua|vrijeme Niuea|\
    vrijeme Otoka Norfolk|standardno vrijeme Nove Kaledonije|samoansko standardno vrijeme|vrijeme Palaua|pitcairnsko vrijeme|ponapejsko vrijeme|vrijeme Papue Nove Gvineje|standardno vrijeme Cookovih Otoka|standardno vrijeme Chamorra|vrijeme Tahitija|vrijeme Gilbertovih otoka|standardno vrijeme Tonge|vrijeme Chuuka|vrijeme Otoka Wake|\
    vrijeme Otoka Wallis i Futuna");

#[rustfmt::skip]
const HR_NAMES: NamesData = NamesData {
    regions: &HR_NAMES_REGIONS,
    languages: &HR_NAMES_LANGUAGES,
    currencies: &HR_NAMES_CURRENCIES,
    language_dialects: &HR_NAMES_LANGUAGE_DIALECTS,
    locale_pattern: "{0} ({1})",
    utc_name: "koordinirano svjetsko vrijeme",
    gmt_positive: "GMT+{hour}:{minute}",
    gmt_negative: "GMT -{hour}:{minute}",
    zones: &HR_NAMES_ZONES,
    gmt_zero: "GMT+00:00",
};

#[rustfmt::skip]
const HR_BASE: LocaleData = LocaleData { number: HR_NUMBER, date: HR_DATE, names: HR_NAMES };

#[rustfmt::skip]
pub(super) static HR: LocaleData = HR_BASE;
