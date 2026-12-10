// Generated from ICU 78.3 (CLDR 48.0); do not edit.

use super::{
    CurrencyNames, CurrencySymbols, DateData, LanguageNames, LocaleData, LocaleNames, MonthNames, Names,
    NamesData, NumberData, RegionNames, WeekdayNames, ZoneNames,
};

#[rustfmt::skip]
static SL_NUMBER_CURRENCY_SYMBOLS: CurrencySymbols = CurrencySymbols::new(&[
    (29u16, "CN¥"), (43u16, "€"), (54u16, "HK$"), (60u16, "₪"),
    (61u16, "₹"), (67u16, "¥"), (73u16, "₩"), (143u16, "$"),
    (147u16, "₫"), (150u16, "FCFA"), (152u16, "Cg."), (154u16, "F CFA"),
    (155u16, "CFPF"),
]);

#[rustfmt::skip]
const SL_NUMBER: NumberData = NumberData {
    decimal: ',',
    grouping: '.',
    minus: "−",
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
    currency_symbols: &SL_NUMBER_CURRENCY_SYMBOLS,
};

#[rustfmt::skip]
const SL_DATE_MONTHS_FORMAT_WIDE: MonthNames = MonthNames::new([
    "januar", "februar", "marec", "april",
    "maj", "junij", "julij", "avgust",
    "september", "oktober", "november", "december",
]);

#[rustfmt::skip]
const SL_DATE_MONTHS_FORMAT_ABBREVIATED: MonthNames = MonthNames::new([
    "jan.", "feb.", "mar.", "apr.",
    "maj", "jun.", "jul.", "avg.",
    "sep.", "okt.", "nov.", "dec.",
]);

#[rustfmt::skip]
const SL_DATE_WEEKDAYS_WIDE: WeekdayNames = WeekdayNames::new([
    "nedelja", "ponedeljek", "torek", "sreda",
    "četrtek", "petek", "sobota",
]);

#[rustfmt::skip]
const SL_DATE_WEEKDAYS_ABBREVIATED: WeekdayNames = WeekdayNames::new([
    "ned.", "pon.", "tor.", "sre.",
    "čet.", "pet.", "sob.",
]);

#[rustfmt::skip]
const SL_DATE_DATE_PATTERNS: [&str; 4] = ["d'. 'M'. 'yyyy", "d'. 'MMM' 'yyyy", "d'. 'MMMM' 'yyyy", "EEEE', 'd'. 'MMMM' 'yyyy"];

#[rustfmt::skip]
const SL_DATE_TIME_PATTERNS: [&str; 4] = ["HH':'mm", "HH':'mm':'ss", "HH':'mm':'ss' 'z", "HH':'mm':'ss' 'zzzz"];

#[rustfmt::skip]
const SL_DATE_DATETIME_PATTERNS: [&str; 4] = ["{date}, {time}", "{date}, {time}", "{date} ob {time}", "{date} ob {time}"];

#[rustfmt::skip]
const SL_DATE: DateData = DateData {
    months_format_wide: SL_DATE_MONTHS_FORMAT_WIDE,
    months_format_abbreviated: SL_DATE_MONTHS_FORMAT_ABBREVIATED,
    months_standalone_wide: SL_DATE_MONTHS_FORMAT_WIDE,
    months_standalone_abbreviated: SL_DATE_MONTHS_FORMAT_ABBREVIATED,
    weekdays_wide: SL_DATE_WEEKDAYS_WIDE,
    weekdays_abbreviated: SL_DATE_WEEKDAYS_ABBREVIATED,
    first_weekday: 1u8,
    am: "dop.",
    pm: "pop.",
    date_patterns: SL_DATE_DATE_PATTERNS,
    flexible_am: "dop.",
    flexible_pm: "pop.",
    time_patterns: SL_DATE_TIME_PATTERNS,
    datetime_patterns: SL_DATE_DATETIME_PATTERNS,
};

#[rustfmt::skip]
static SL_NAMES_REGIONS: RegionNames = Names::new("Andora|Združeni arabski emirati|Afganistan|Antigva in Barbuda|Angvila|Albanija|Armenija|Angola|Antarktika|Argentina|Ameriška Samoa|Avstrija|Avstralija|Aruba|Alandski otoki|Azerbajdžan|Bosna in Hercegovina|Barbados|Bangladeš|Belgija|Burkina Faso|Bolgarija|Bahrajn|Burundi|Benin|Sveti Bartolomej|Bermudi|Brunej|Bolivija|Nizozemski Karibi|\
    Brazilija|Bahami|Butan|Bouvetov otok|Bocvana|Belorusija|Belize|Kanada|Kokosovi otoki|Demokratična republika Kongo|Srednjeafriška republika|Kongo - Brazzaville|Švica|Slonokoščena obala|Cookovi otoki|Čile|Kamerun|Kitajska|Kolumbija|Kostarika|Kuba|Zelenortski otoki|Curaçao|Božični otok|Ciper|Češka|Nemčija|Džibuti|Danska|Dominika|\
    Dominikanska republika|Alžirija|Ekvador|Estonija|Egipt|Zahodna Sahara|Eritreja|Španija|Etiopija|Finska|Fidži|Falklandski otoki|Mikronezija|Ferski otoki|Francija|Gabon|Združeno kraljestvo|Grenada|Gruzija|Francoska Gvajana|Guernsey|Gana|Gibraltar|Grenlandija|Gambija|Gvineja|Gvadelup|Ekvatorialna Gvineja|Grčija|\
    Južna Georgia in Južni Sandwichevi otoki|Gvatemala|Gvam|Gvineja Bissau|Gvajana|Posebno upravno območje Ljudske republike Kitajske Hongkong|Heardov otok in McDonaldovi otoki|Honduras|Hrvaška|Haiti|Madžarska|Indonezija|Irska|Izrael|Otok Man|Indija|Britansko ozemlje v Indijskem oceanu|Irak|Iran|Islandija|Italija|Jersey|Jamajka|Jordanija|\
    Japonska|Kenija|Kirgizistan|Kambodža|Kiribati|Komori|Sveti Krištof in Nevis|Severna Koreja|Južna Koreja|Kuvajt|Kajmanji otoki|Kazahstan|Laos|Libanon|Sveta Lucija|Lihtenštajn|Šrilanka|Liberija|Lesoto|Litva|Luksemburg|Latvija|Libija|Maroko|Monako|Moldavija|Črna gora|Francoski Sveti Martin|Madagaskar|Marshallovi otoki|Severna Makedonija|\
    Mali|Mjanmar (Burma)|Mongolija|Posebno upravno območje Kitajske Makav|Severni Marianski otoki|Martinik|Mavretanija|Montserrat|Malta|Mavricij|Maldivi|Malavi|Mehika|Malezija|Mozambik|Namibija|Nova Kaledonija|Niger|Norfolški otok|Nigerija|Nikaragva|Nizozemska|Norveška|Nepal|Nauru|Niue|Nova Zelandija|Oman|Panama|Peru|Francoska Polinezija|\
    Papua Nova Gvineja|Filipini|Pakistan|Poljska|Sveta Peter in Mihael|Pitcairn|Portoriko|Palestinsko ozemlje|Portugalska|Palav|Paragvaj|Katar|Reunion|Romunija|Srbija|Rusija|Ruanda|Saudova Arabija|Salomonovi otoki|Sejšeli|Sudan|Švedska|Singapur|Sveta Helena|Slovenija|Svalbard in Jan Mayen|Slovaška|Sierra Leone|San Marino|Senegal|Somalija|\
    Surinam|Južni Sudan|Sveti Tomaž in Princ|Salvador|Nizozemski Sveti Martin|Sirija|Esvatini|Otoki Turks in Caicos|Čad|Francosko južno ozemlje|Togo|Tajska|Tadžikistan|Tokelav|Timor-Leste|Turkmenistan|Tunizija|Tonga|Turčija|Trinidad in Tobago|Tuvalu|Tajvan|Tanzanija|Ukrajina|Uganda|Stranski zunanji otoki Združenih držav|\
    Združene države Amerike|Urugvaj|Uzbekistan|Vatikan|Sveti Vincencij in Grenadine|Venezuela|Britanski Deviški otoki|Ameriški Deviški otoki|Vietnam|Vanuatu|Wallis in Futuna|Samoa|Jemen|Mayotte|Južnoafriška republika|Zambija|Zimbabve");

#[rustfmt::skip]
static SL_NAMES_LANGUAGES: LanguageNames = Names::new("afarščina|abhaščina|avestijščina|afrikanščina|akanščina|amharščina|aragonščina|arabščina|asamščina|avarščina|ajmarščina|azerbajdžanščina|baškirščina|beloruščina|bolgarščina|bodžpuri|bislamščina|bambarščina|bengalščina|tibetanščina|bretonščina|bosanščina|katalonščina|čečenščina|čamorščina|korziščina|krijščina|češčina|\
    stara cerkvena slovanščina|čuvaščina|valižanščina|danščina|nemščina|diveščina|dzonka|evenščina|grščina|angleščina|esperanto|španščina|estonščina|baskovščina|perzijščina|fulščina|finščina|fidžijščina|ferščina|francoščina|zahodna frizijščina|irščina|škotska gelščina|galicijščina|gvaranijščina|gudžaratščina|manščina|havščina|hebrejščina|\
    hindijščina|hiri motu|hrvaščina|haitijska kreolščina|madžarščina|armenščina|herero|interlingva|indonezijščina|interlingve|igboščina|sečuanska jiščina|inupiaščina|indonezijščina|ido|islandščina|italijanščina|inuktitutščina|hebrejščina|japonščina|jidiš|javanščina|javanščina|gruzijščina|kongovščina|kikujščina|kvanjama|kazaščina|\
    grenlandščina|kmerščina|kanareščina|korejščina|kanurščina|kašmirščina|kurdščina|komijščina|kornijščina|kirgiščina|latinščina|luksemburščina|ganda|limburščina|lingala|laoščina|litovščina|luba-katanga|latvijščina|malgaščina|marshallovščina|maorščina|makedonščina|malajalamščina|mongolščina|romunščina|maratščina|malajščina|malteščina|\
    burmanščina|naurujščina|knjižna norveščina|severna ndebelščina|nepalščina|ndonga|nizozemščina|novonorveščina|norveščina|južna ndebelščina|navajščina|njanščina|okcitanščina|anašinabščina|oromo|odijščina|osetinščina|pandžabščina|palijščina|poljščina|paštunščina|portugalščina|kečuanščina|retoromanščina|rundščina|romunščina|ruščina|\
    ruandščina|sanskrt|sardinščina|sindščina|severna samijščina|sango|srbščina (latinica)|sinhalščina|slovaščina|slovenščina|samoanščina|šonščina|somalščina|albanščina|srbščina|svazijščina|sesoto|sundanščina|švedščina|svahili|tamilščina|telugijščina|tadžiščina|tajščina|tigrajščina|turkmenščina|filipinščina|cvanščina|tongščina|turščina|\
    congščina|tatarščina|akanščina|tahitščina|ujgurščina|ukrajinščina|urdujščina|uzbeščina|venda|vietnamščina|volapik|valonščina|volofščina|koščina|jidiš|jorubščina|džuangščina|kitajščina|zulujščina");

#[rustfmt::skip]
static SL_NAMES_CURRENCIES: CurrencyNames = Names::new("dirham Združenih arabskih emiratov|afgani|albanski lek|armenski dram|nizozemsko-antilski gulden|angolska kvanza|argentinski peso|avstralski dolar|arubski florin|azerbajdžanski manat|bosansko-hercegovska konvertibilna marka|barbadoški dolar|bangladeška taka|bolgarski lev|bahrajnski dinar|burundski frank|bermudski dolar|brunejski dolar|\
    bolivijski boliviano|brazilski real|bahamski dolar|butanski ngultrum|bocvanska pula|beloruski rubelj|belizejski dolar|kanadski dolar|kongovski frank|švicarski frank|čilski peso|kitajski juan|kolumbijski peso|kostariški kolon|kubanski konvertibilni peso|kubanski peso|zelenortski eskudo|češka krona|džibutski frank|danska krona|\
    dominikanski peso|alžirski dinar|egiptovski funt|eritrejska nakfa|etiopski bir|evro|fidžijski dolar|falklandski funt|britanski funt|gruzijski lari|ganski cedi|gibraltarski funt|gambijski dalasi|gvinejski frank|gvatemalski kecal|gvajanski dolar|hongkonški dolar|honduraška lempira|hrvaška kuna|haitijski gurd|madžarski forint|\
    indonezijska rupija|izraelski šekel|indijska rupija|iraški dinar|iranski rial|islandska krona|jamajški dolar|jordanski dinar|japonski jen|kenijski šiling|kirgiški som|kamboški riel|komorski frank|severnokorejski von|južnokorejski von|kuvajtski dinar|kajmanski dolar|kazahstanski tenge|laoški kip|libanonski funt|šrilanška rupija|\
    liberijski dolar|lesotski loti|libijski dinar|maroški dirham|moldavski lev|madagaskarski ariari|makedonski denar|mjanmarski kjat|mongolski tugrik|macajska pataka|mavretanska uguija|mavricijska rupija|maldivska rufija|malavijska kvača|mehiški peso|malezijski ringit|mozambiški metikal|namibijski dolar|nigerijska naira|nikaragovska kordova|\
    norveška krona|nepalska rupija|novozelandski dolar|omanski rial|panamska balboa|perujski sol|kina Papue Nove Gvineje|filipinski peso|pakistanska rupija|poljski zlot|paragvajski gvarani|katarski rial|romunski lev|srbski dinar|ruski rubelj|ruandski frank|saudski rial|solomonski dolar|sejšelska rupija|sudanski funt|švedska krona|\
    singapurski dolar|funt Sv. Helene|sierraleonski leone|sierraleonski leone (1964—2022)|somalski šiling|surinamski dolar|južnosudanski funt|dobra Svetega Tomaža in Princa|salvadorski kolon|sirijski funt|esvatinski lilangeni|tajski baht|tadžikistanski somoni|turkmenistanski manat|tunizijski dinar|tongovska paanga|turška lira|\
    dolar Trinidada in Tobaga|novi tajvanski dolar|tanzanijski šiling|ukrajinska grivna|ugandski šiling|ameriški dolar|urugvajski peso|uzbeški sum|venezuelski bolivar|vietnamski dong|vanuatujski vatu|samoanska tala|srednjeafriški frank CFA|vzhodnokaribski dolar|karibski gulden|posebne pravice črpanja|zahodnoafriški frank CFA|frank CFP|XSU|\
    jemenski rial|južnoafriški rand|zambijska kvača|zimbabvejsko zlato|zimbabvejski dolar (2009)");

#[rustfmt::skip]
static SL_NAMES_LANGUAGE_DIALECTS: LocaleNames = Names::new("bolgarščina (Bolgarija)|katalonščina (Španija)|češčina (Češka)|danščina (Danska)|avstrijska nemščina|visoka nemščina (Švica)|nemščina (Nemčija)|grščina (Grčija)|britanska angleščina|ameriška angleščina|evropska španščina|mehiška španščina|španščina (Združene države Amerike)|estonščina (Estonija)|finščina (Finska)|francoščina (Belgija)|\
    kanadska francoščina|švicarska francoščina|francoščina (Francija)|irščina (Irska)|hrvaščina (Hrvaška)|madžarščina (Madžarska)|islandščina (Islandija)|italijanščina (Švica)|italijanščina (Italija)|japonščina (Japonska)|litovščina (Litva)|latvijščina (Latvija)|malteščina (Malta)|knjižna norveščina (Norveška)|flamščina|\
    nizozemščina (Nizozemska)|poljščina (Poljska)|brazilska portugalščina|evropska portugalščina|romunščina (Romunija)|ruščina (Rusija)|slovaščina (Slovaška)|slovenščina (Slovenija)|srbščina (cirilica, Srbija)|srbščina (latinica)|švedščina (Švedska)|turščina (Turčija)|ukrajinščina (Ukrajina)|\
    kitajščina (Posebno upravno območje Ljudske republike Kitajske Hongkong)|poenostavljena kitajščina|kitajščina (poenostavljena pisava, Kitajska)|tradicionalna kitajščina|kitajščina (tradicionalna pisava, Posebno upravno območje Ljudske republike Kitajske Hongkong)|kitajščina (tradicionalna pisava, Posebno upravno območje Kitajske Makav)|\
    kitajščina (tradicionalna pisava, Tajvan)|kitajščina (Posebno upravno območje Kitajske Makav)|kitajščina (Tajvan)");

#[rustfmt::skip]
static SL_NAMES_ZONES: ZoneNames = Names::new("Greenwiški srednji čas|Greenwiški srednji čas|Vzhodnoafriški čas|Srednjeevropski standardni čas|Vzhodnoafriški čas|Greenwiški srednji čas|Zahodnoafriški čas|Greenwiški srednji čas|Greenwiški srednji čas|Centralnoafriški čas|Zahodnoafriški čas|Centralnoafriški čas|Vzhodnoevropski čas|Maroko (lokalni čas)|Srednjeevropski čas|\
    Greenwiški srednji čas|Greenwiški srednji čas|Vzhodnoafriški čas|Vzhodnoafriški čas|Zahodnoafriški čas|Zahodna Sahara (lokalni čas)|Greenwiški srednji čas|Centralnoafriški čas|Centralnoafriški čas|Južnoafriški čas|Centralnoafriški čas|Vzhodnoafriški čas|Centralnoafriški čas|Centralnoafriški čas|Zahodnoafriški čas|Zahodnoafriški čas|\
    Zahodnoafriški čas|Greenwiški srednji čas|Zahodnoafriški čas|Centralnoafriški čas|Centralnoafriški čas|Zahodnoafriški čas|Centralnoafriški čas|Južnoafriški čas|Južnoafriški čas|Vzhodnoafriški čas|Greenwiški srednji čas|Vzhodnoafriški čas|Zahodnoafriški čas|Zahodnoafriški čas|Greenwiški srednji čas|Greenwiški srednji čas|\
    Zahodnoafriški čas|Greenwiški srednji čas|Vzhodnoevropski standardni čas|Srednjeevropski standardni čas|Centralnoafriški čas|Havajski aleutski čas|Aljaški čas|Atlantski standardni čas|Atlantski standardni čas|Brasilski standardni čas|Argentinski standardni čas|Argentinski standardni čas|Argentinski standardni čas|\
    Argentinski standardni čas|Argentinski standardni čas|Argentinski standardni čas|Argentinski standardni čas|Atlantski standardni čas|Paragvajski čas|Brasilski standardni čas|Centralni standardni čas|Atlantski standardni čas|Brasilski standardni čas|Centralni standardni čas|Atlantski standardni čas|Amazonski standardni čas|\
    Kolumbijski standardni čas|Gorski čas|Argentinski standardni čas|Gorski čas|Amazonski standardni čas|Vzhodni standardni čas|Venezuelski čas|Argentinski standardni čas|Čas: Francoska Gvajana|Vzhodni standardni čas|Centralni čas|Centralni standardni čas|Gorski čas|Vzhodni standardni čas|Argentinski standardni čas|Centralni standardni čas|\
    Čilski čas|Gorski standardni čas|Amazonski standardni čas|Atlantski standardni čas|Greenwiški srednji čas|Jukonski čas|Gorski standardni čas|Gorski čas|Vzhodni čas|Atlantski standardni čas|Gorski čas|Eirunepé (lokalni čas)|Centralni standardni čas|Gorski standardni čas|Brasilski standardni čas|Atlantski čas|Zahodnogrenlandski čas|\
    Atlantski čas|Vzhodni čas|Atlantski standardni čas|Atlantski standardni čas|Centralni standardni čas|Ekvadorski čas|Gvajanski čas|Atlantski čas|Kubanski čas|Mehiški pacifiški standardni čas|Centralni čas|Vzhodni čas|Vzhodni čas|Centralni čas|Vzhodni čas|Vzhodni čas|Vzhodni čas|Vzhodni čas|Gorski čas|Vzhodni čas|Vzhodni standardni čas|\
    Argentinski standardni čas|Aljaški čas|Vzhodni čas|Atlantski standardni čas|Bolivijski čas|Perujski standardni čas|Pacifiški čas|Vzhodni čas|Atlantski standardni čas|Brasilski standardni čas|Centralni standardni čas|Amazonski standardni čas|Atlantski standardni čas|Atlantski standardni čas|Centralni čas|Mehiški pacifiški standardni čas|\
    Argentinski standardni čas|Centralni čas|Centralni standardni čas|Aljaški čas|Centralni standardni čas|Čas: Saint Pierre in Miquelon|Atlantski čas|Centralni standardni čas|Urugvajski standardni čas|Atlantski standardni čas|Vzhodni čas|Vzhodni čas|Aljaški čas|Fernando de Noronški standardni čas|Centralni čas|Centralni čas|Centralni čas|\
    Centralni čas|Vzhodni standardni čas|Surinamski čas|Gorski standardni čas|Vzhodni čas|Atlantski standardni čas|Amazonski standardni čas|Atlantski standardni čas|Punta Arenas (lokalni čas)|Centralni čas|Brasilski standardni čas|Centralni standardni čas|Centralni čas|Rio Branco (lokalni čas)|Brasilski standardni čas|Čilski čas|\
    Atlantski standardni čas|Brasilski standardni čas|Vzhodnogrenlandski čas|Aljaški čas|Atlantski standardni čas|Novofundlandski čas|Atlantski standardni čas|Atlantski standardni čas|Atlantski standardni čas|Atlantski standardni čas|Centralni standardni čas|Centralni standardni čas|Atlantski čas|Pacifiški čas|Vzhodni čas|\
    Atlantski standardni čas|Pacifiški čas|Jukonski čas|Centralni čas|Aljaški čas|Avstralski zahodni standardni čas|Čas: Davis|Čas: Dumont-d’Urville|Avstralski vzhodni čas|Mawsonski čas|Novozelandski čas|Palmer (lokalni čas)|Rotherski čas|Čas: Syowa|Troll (lokalni čas)|Vostoški čas|Srednjeevropski čas|Arabski standardni čas|\
    Vzhodni kazahstanski čas|Jordanija (lokalni čas)|Petropavlovsk-Kamčatski standardni čas|Zahodni kazahstanski čas|Zahodni kazahstanski čas|Turkmenistanski standardni čas|Zahodni kazahstanski čas|Arabski standardni čas|Arabski standardni čas|Azerbajdžanski standardni čas|Indokitajski čas|Krasnojarski standardni čas|Vzhodnoevropski čas|\
    Kirgizistanski čas|Brunejski čas|Indijski standardni čas|Jakutski standardni čas|Indijski standardni čas|Sirija (lokalni čas)|Bangladeški standardni čas|Vzhodnotimorski čas|Zalivski standardni čas|Tadžikistanski čas|Vzhodnoevropski čas|Vzhodnoevropski čas|Vzhodnoevropski čas|Hongkonški standardni čas|Hovdski standardni čas|\
    Irkutski standardni čas|Indonezijski zahodni čas|Indonezijski vzhodni čas|Izraelski čas|Afganistanski čas|Petropavlovsk-Kamčatski standardni čas|Pakistanski standardni čas|Nepalski čas|Jakutski standardni čas|Krasnojarski standardni čas|Malezijski čas|Malezijski čas|Arabski standardni čas|Kitajski standardni čas|Magadanski standardni čas|\
    Indonezijski osrednji čas|Filipinski standardni čas|Zalivski standardni čas|Vzhodnoevropski čas|Krasnojarski standardni čas|Krasnojarski standardni čas|Omski standardni čas|Zahodni kazahstanski čas|Indokitajski čas|Indonezijski zahodni čas|Korejski standardni čas|Arabski standardni čas|Vzhodni kazahstanski čas|Zahodni kazahstanski čas|\
    Mjanmarski čas|Arabski standardni čas|Indokitajski čas|Magadanski standardni čas|Uzbekistanski standardni čas|Korejski standardni čas|Kitajski standardni čas|Singapurski standardni čas|Magadanski standardni čas|Tajpejski standardni čas|Uzbekistanski standardni čas|Gruzijski standardni čas|Iranski standardni čas|Butanski čas|\
    Japonski standardni čas|Krasnojarski standardni čas|Ulanbatorski standardni čas|Urumči (lokalni čas)|Vladivostoški standardni čas|Indokitajski čas|Vladivostoški standardni čas|Jakutski standardni čas|Jekaterinburški standardni čas|Armenski standardni čas|Azorski čas|Atlantski čas|Zahodnoevropski čas|Kapverdski standardni čas|\
    Zahodnoevropski čas|Zahodnoevropski čas|Greenwiški srednji čas|Južnogeorgijski čas|Greenwiški srednji čas|Standardni čas: Falklandsko otočje|Avstralski centralni čas|Avstralski vzhodni standardni čas|Avstralski centralni čas|Avstralski centralni standardni čas|Avstralski centralni zahodni standardni čas|Avstralski vzhodni čas|\
    Avstralski vzhodni standardni čas|Čas otoka Lord Howe|Avstralski vzhodni čas|Avstralski zahodni standardni čas|Avstralski vzhodni čas|Srednjeevropski čas|Srednjeevropski čas|Samarski standardni čas|Vzhodnoevropski čas|Srednjeevropski čas|Srednjeevropski čas|Srednjeevropski čas|Srednjeevropski čas|Vzhodnoevropski čas|Srednjeevropski čas|\
    Srednjeevropski čas|Vzhodnoevropski čas|Srednjeevropski čas|Irska (lokalni čas)|Srednjeevropski čas|Guernsey (lokalni čas)|Vzhodnoevropski čas|Otok Man (lokalni čas)|Turški standardni čas|Jersey (lokalni čas)|Vzhodnoevropski standardni čas|Vzhodnoevropski čas|Moskovski standardni čas|Zahodnoevropski čas|Srednjeevropski čas|\
    Združeno kraljestvo (lokalni čas)|Srednjeevropski čas|Srednjeevropski čas|Srednjeevropski čas|Vzhodnoevropski čas|Moskovski standardni čas|Srednjeevropski čas|Moskovski standardni čas|Srednjeevropski čas|Srednjeevropski čas|Srednjeevropski čas|Srednjeevropski čas|Vzhodnoevropski čas|Srednjeevropski čas|Samarski standardni čas|\
    Srednjeevropski čas|Srednjeevropski čas|Samarski standardni čas|Moskovski standardni čas|Srednjeevropski čas|Vzhodnoevropski čas|Srednjeevropski čas|Vzhodnoevropski čas|Srednjeevropski čas|Samarski standardni čas|Srednjeevropski čas|Srednjeevropski čas|Srednjeevropski čas|Vzhodnoevropski čas|Moskovski standardni čas|Srednjeevropski čas|\
    Srednjeevropski čas|Srednjeevropski čas|Vzhodnoafriški čas|Indijskooceanski čas|Božičnootoški čas|Čas: Kokosovi otoki|Vzhodnoafriški čas|Francoski južni in antarktični čas|Sejšelski čas|Maldivski čas|Mauricijski standardni čas|Vzhodnoafriški čas|Reunionski čas|Standardni čas: Apia|Novozelandski čas|Bougainville (lokalni čas)|Čatamski čas|\
    Čas: Velikonočni otok|Vanuatujski standardni čas|Čas: Otočje Feniks|Tokelavski čas|Fidžijski standardni čas|Tuvalujski čas|Galapaški čas|Gambierski čas|Salomonovootoški čas|Čamorski standardni čas|Havajski aleutski standardni čas|Čas: Ekvatorski otoki|Kosrajški čas|Čas: Marshallovi otoki|Čas: Marshallovi otoki|Čas: Markizni otoki|\
    Samoanski standardni čas|Naurujski čas|Niuejski čas|Čas: Norfolški otoki|Novokaledonijski standardni čas|Samoanski standardni čas|Palavski čas|Pitcairnski čas|Ponapski čas|Papuanski čas|Cookovootoški standardni čas|Čamorski standardni čas|Tahitijski čas|Čas: Gilbertovi otoki|Tongovski standardni čas|Čas: Otok Chuuk|Čas: Otok Wake|\
    Čas: Wallis in Futuna");

#[rustfmt::skip]
const SL_NAMES: NamesData = NamesData {
    regions: &SL_NAMES_REGIONS,
    languages: &SL_NAMES_LANGUAGES,
    currencies: &SL_NAMES_CURRENCIES,
    language_dialects: &SL_NAMES_LANGUAGE_DIALECTS,
    locale_pattern: "{0} ({1})",
    utc_name: "univerzalni koordinirani čas",
    gmt_positive: "GMT +05.00",
    gmt_negative: "GMT -05.00",
    zones: &SL_NAMES_ZONES,
    gmt_zero: "GMT +00.00",
};

#[rustfmt::skip]
const SL_BASE: LocaleData = LocaleData { number: SL_NUMBER, date: SL_DATE, names: SL_NAMES };

#[rustfmt::skip]
pub(super) static SL: LocaleData = SL_BASE;
