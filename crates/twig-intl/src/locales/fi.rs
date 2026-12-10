// Generated from ICU 78.3 (CLDR 48.0); do not edit.

use super::{
    CurrencyNames, CurrencySymbols, DateData, LanguageNames, LocaleData, LocaleNames, MonthNames, Names,
    NamesData, NumberData, RegionNames, WeekdayNames, ZoneNames,
};

#[rustfmt::skip]
static FI_NUMBER_CURRENCY_SYMBOLS: CurrencySymbols = CurrencySymbols::new(&[
    (43u16, "€"), (46u16, "£"), (67u16, "¥"), (143u16, "$"),
    (150u16, "FCFA"), (152u16, "Cg."), (154u16, "F CFA"),
]);

#[rustfmt::skip]
const FI_NUMBER: NumberData = NumberData {
    decimal: ',',
    grouping: ' ',
    minus: "−",
    infinity: "∞",
    nan: "epäluku",
    percent_sign: "%",
    min_grouping_digits: 1u8,
    currency_decimal: ',',
    currency_grouping: ' ',
    percent_positive: "{number} {percent}",
    percent_negative: "{minus}{number} {percent}",
    currency_positive: "{number} {currency}",
    currency_negative: "{minus}{number} {currency}",
    currency_symbols: &FI_NUMBER_CURRENCY_SYMBOLS,
};

#[rustfmt::skip]
const FI_DATE_MONTHS_FORMAT_WIDE: MonthNames = MonthNames::new([
    "tammikuuta", "helmikuuta", "maaliskuuta", "huhtikuuta",
    "toukokuuta", "kesäkuuta", "heinäkuuta", "elokuuta",
    "syyskuuta", "lokakuuta", "marraskuuta", "joulukuuta",
]);

#[rustfmt::skip]
const FI_DATE_MONTHS_FORMAT_ABBREVIATED: MonthNames = MonthNames::new([
    "1", "2", "3", "4",
    "5", "6", "7", "8",
    "9", "10", "11", "12",
]);

#[rustfmt::skip]
const FI_DATE_MONTHS_STANDALONE_WIDE: MonthNames = MonthNames::new([
    "tammikuu", "helmikuu", "maaliskuu", "huhtikuu",
    "toukokuu", "kesäkuu", "heinäkuu", "elokuu",
    "syyskuu", "lokakuu", "marraskuu", "joulukuu",
]);

#[rustfmt::skip]
const FI_DATE_MONTHS_STANDALONE_ABBREVIATED: MonthNames = MonthNames::new([
    "tammi", "helmi", "maalis", "huhti",
    "touko", "kesä", "heinä", "elo",
    "syys", "loka", "marras", "joulu",
]);

#[rustfmt::skip]
const FI_DATE_WEEKDAYS_WIDE: WeekdayNames = WeekdayNames::new([
    "sunnuntai", "maanantai", "tiistai", "keskiviikko",
    "torstai", "perjantai", "lauantai",
]);

#[rustfmt::skip]
const FI_DATE_WEEKDAYS_ABBREVIATED: WeekdayNames = WeekdayNames::new([
    "su", "ma", "ti", "ke",
    "to", "pe", "la",
]);

#[rustfmt::skip]
const FI_DATE_DATE_PATTERNS: [&str; 4] = ["d'.'M'.'yyyy", "d'.'M'.'yyyy", "d'. 'MMMM' 'yyyy", "EEEE' 'd'. 'MMMM' 'yyyy"];

#[rustfmt::skip]
const FI_DATE_TIME_PATTERNS: [&str; 4] = ["H'.'mm", "H'.'mm'.'ss", "H'.'mm'.'ss' 'z", "H'.'mm'.'ss' 'zzzz"];

#[rustfmt::skip]
const FI_DATE_DATETIME_PATTERNS: [&str; 4] = ["{date} klo {time}", "{date} klo {time}", "{date} klo {time}", "{date} klo {time}"];

#[rustfmt::skip]
const FI_DATE: DateData = DateData {
    months_format_wide: FI_DATE_MONTHS_FORMAT_WIDE,
    months_format_abbreviated: FI_DATE_MONTHS_FORMAT_ABBREVIATED,
    months_standalone_wide: FI_DATE_MONTHS_STANDALONE_WIDE,
    months_standalone_abbreviated: FI_DATE_MONTHS_STANDALONE_ABBREVIATED,
    weekdays_wide: FI_DATE_WEEKDAYS_WIDE,
    weekdays_abbreviated: FI_DATE_WEEKDAYS_ABBREVIATED,
    first_weekday: 1u8,
    am: "ap.",
    pm: "ip.",
    date_patterns: FI_DATE_DATE_PATTERNS,
    flexible_am: "ap.",
    flexible_pm: "ip.",
    time_patterns: FI_DATE_TIME_PATTERNS,
    datetime_patterns: FI_DATE_DATETIME_PATTERNS,
};

#[rustfmt::skip]
static FI_NAMES_REGIONS: RegionNames = Names::new("Andorra|Arabiemiirikunnat|Afganistan|Antigua ja Barbuda|Anguilla|Albania|Armenia|Angola|Antarktis|Argentiina|Amerikan Samoa|Itävalta|Australia|Aruba|Ahvenanmaa|Azerbaidžan|Bosnia ja Hertsegovina|Barbados|Bangladesh|Belgia|Burkina Faso|Bulgaria|Bahrain|Burundi|Benin|Saint-Barthélemy|Bermuda|Brunei|Bolivia|Karibian Alankomaat|Brasilia|\
    Bahama|Bhutan|Bouvet’nsaari|Botswana|Valko-Venäjä|Belize|Kanada|Kookossaaret (Keelingsaaret)|Kongon demokraattinen tasavalta|Keski-Afrikan tasavalta|Kongon tasavalta|Sveitsi|Norsunluurannikko|Cookinsaaret|Chile|Kamerun|Kiina|Kolumbia|Costa Rica|Kuuba|Kap Verde|Curaçao|Joulusaari|Kypros|Tšekki|Saksa|Djibouti|Tanska|Dominica|\
    Dominikaaninen tasavalta|Algeria|Ecuador|Viro|Egypti|Länsi-Sahara|Eritrea|Espanja|Etiopia|Suomi|Fidži|Falklandinsaaret|Mikronesia|Färsaaret|Ranska|Gabon|Iso-Britannia|Grenada|Georgia|Ranskan Guayana|Guernsey|Ghana|Gibraltar|Grönlanti|Gambia|Guinea|Guadeloupe|Päiväntasaajan Guinea|Kreikka|Etelä-Georgia ja Eteläiset Sandwichinsaaret|\
    Guatemala|Guam|Guinea-Bissau|Guyana|Hongkong – Kiinan erityishallintoalue|Heard ja McDonaldinsaaret|Honduras|Kroatia|Haiti|Unkari|Indonesia|Irlanti|Israel|Mansaari|Intia|Brittiläinen Intian valtameren alue|Irak|Iran|Islanti|Italia|Jersey|Jamaika|Jordania|Japani|Kenia|Kirgisia|Kambodža|Kiribati|Komorit|Saint Kitts ja Nevis|Pohjois-Korea|\
    Etelä-Korea|Kuwait|Caymansaaret|Kazakstan|Laos|Libanon|Saint Lucia|Liechtenstein|Sri Lanka|Liberia|Lesotho|Liettua|Luxemburg|Latvia|Libya|Marokko|Monaco|Moldova|Montenegro|Saint-Martin|Madagaskar|Marshallinsaaret|Pohjois-Makedonia|Mali|Myanmar (Burma)|Mongolia|Macao – Kiinan erityishallintoalue|Pohjois-Mariaanit|Martinique|Mauritania|\
    Montserrat|Malta|Mauritius|Malediivit|Malawi|Meksiko|Malesia|Mosambik|Namibia|Uusi-Kaledonia|Niger|Norfolkinsaari|Nigeria|Nicaragua|Alankomaat|Norja|Nepal|Nauru|Niue|Uusi-Seelanti|Oman|Panama|Peru|Ranskan Polynesia|Papua-Uusi-Guinea|Filippiinit|Pakistan|Puola|Saint-Pierre ja Miquelon|Pitcairn|Puerto Rico|Palestiinalaisalue|Portugali|\
    Palau|Paraguay|Qatar|Réunion|Romania|Serbia|Venäjä|Ruanda|Saudi-Arabia|Salomonsaaret|Seychellit|Sudan|Ruotsi|Singapore|Saint Helena|Slovenia|Huippuvuoret ja Jan Mayen|Slovakia|Sierra Leone|San Marino|Senegal|Somalia|Suriname|Etelä-Sudan|São Tomé ja Príncipe|El Salvador|Sint Maarten|Syyria|Eswatini|Turks- ja Caicossaaret|Tšad|\
    Ranskan eteläiset ja antarktiset alueet|Togo|Thaimaa|Tadžikistan|Tokelau|Itä-Timor|Turkmenistan|Tunisia|Tonga|Turkki|Trinidad ja Tobago|Tuvalu|Taiwan|Tansania|Ukraina|Uganda|Yhdysvaltain erillissaaret|Yhdysvallat|Uruguay|Uzbekistan|Vatikaani|Saint Vincent ja Grenadiinit|Venezuela|Brittiläiset Neitsytsaaret|Yhdysvaltain Neitsytsaaret|\
    Vietnam|Vanuatu|Wallis ja Futuna|Samoa|Jemen|Mayotte|Etelä-Afrikka|Sambia|Zimbabwe");

#[rustfmt::skip]
static FI_NAMES_LANGUAGES: LanguageNames = Names::new("afar|abhaasi|avesta|afrikaans|akan|amhara|aragonia|arabia|assami|avaari|aimara|azeri|baškiiri|valkovenäjä|bulgaria|bhodžpuri|bislama|bambara|bengali|tiibet|bretoni|bosnia|katalaani|tšetšeeni|tšamorro|korsika|cree|tšekki|kirkkoslaavi|tšuvassi|kymri|tanska|saksa|divehi|dzongkha|ewe|kreikka|englanti|esperanto|espanja|viro|baski|persia|\
    fulani|suomi|fidži|fääri|ranska|länsifriisi|iiri|gaeli|galicia|guarani|gudžarati|manksi|hausa|heprea|hindi|hiri-motu|kroatia|haiti|unkari|armenia|herero|interlingua|indonesia|interlingue|igbo|sichuanin-yi|inupiaq|indonesia|ido|islanti|italia|inuktitut|heprea|japani|jiddiš|jaava|jaava|georgia|kongo|kikuju|kuanjama|kazakki|kalaallisut|\
    khmer|kannada|korea|kanuri|kašmiri|kurdi|komi|korni|kirgiisi|latina|luxemburg|ganda|limburg|lingala|lao|liettua|katanganluba|latvia|malagassi|marshall|maori|makedonia|malajalam|mongoli|romania|marathi|malaiji|malta|burma|nauru|norjan bokmål|pohjois-ndebele|nepali|ndonga|hollanti|norjan nynorsk|norja|etelä-ndebele|navajo|njandža|oksitaani|\
    odžibwa|oromo|orija|osseetti|pandžabi|paali|puola|paštu|portugali|ketšua|retoromaani|rundi|romania|venäjä|ruanda|sanskrit|sardi|sindhi|pohjoissaame|sango|serbia (latinalainen)|sinhala|slovakki|sloveeni|samoa|šona|somali|albania|serbia|swazi|eteläsotho|sunda|ruotsi|swahili|tamili|telugu|tadžikki|thai|tigrinja|turkmeeni|filipino|tswana|\
    tonga|turkki|tsonga|tataari|akan|tahiti|uiguuri|ukraina|urdu|uzbekki|venda|vietnam|volapük|valloni|wolof|xhosa|jiddiš|joruba|zhuang|kiina|zulu");

#[rustfmt::skip]
static FI_NAMES_CURRENCIES: CurrencyNames = Names::new("Arabiemiirikuntien dirhami|Afganistanin afgaani|Albanian lek|Armenian dram|Alankomaiden Antillien guldeni|Angolan kwanza|Argentiinan peso|Australian dollari|Aruban floriini|Azerbaidžanin manat|Bosnia-Hertsegovinan vaihdettava markka|Barbadosin dollari|Bangladeshin taka|Bulgarian lev|Bahrainin dinaari|Burundin frangi|Bermudan dollari|\
    Brunein dollari|Bolivian boliviano|Brasilian real|Bahaman dollari|Bhutanin ngultrum|Botswanan pula|Valko-Venäjän rupla|Belizen dollari|Kanadan dollari|Kongon frangi|Sveitsin frangi|Chilen peso|Kiinan juan|Kolumbian peso|Costa Rican colón|Kuuban vaihdettava peso|Kuuban peso|Kap Verden escudo|Tšekin koruna|Djiboutin frangi|Tanskan kruunu|\
    Dominikaanisen tasavallan peso|Algerian dinaari|Egyptin punta|Eritrean nakfa|Etiopian birr|euro|Fidžin dollari|Falklandinsaarten punta|Englannin punta|Georgian lari|Ghanan cedi|Gibraltarin punta|Gambian dalasi|Guinean frangi|Guatemalan quetzal|Guyanan dollari|Hongkongin dollari|Hondurasin lempira|Kroatian kuna|Haitin gourde|\
    Unkarin forintti|Indonesian rupia|Israelin uusi sekeli|Intian rupia|Irakin dinaari|Iranin rial|Islannin kruunu|Jamaikan dollari|Jordanian dinaari|Japanin jeni|Kenian šillinki|Kirgisian som|Kambodžan riel|Komorien frangi|Pohjois-Korean won|Etelä-Korean won|Kuwaitin dinaari|Caymansaarten dollari|Kazakstanin tenge|Laosin kip|Libanonin punta|\
    Sri Lankan rupia|Liberian dollari|Lesothon loti|Libyan dinaari|Marokon dirhami|Moldovan leu|Madagaskarin ariary|Makedonian denaari|Myanmarin kyat|Mongolian tugrik|Macaon pataca|Mauritanian ouguiya|Mauritiuksen rupia|Malediivien rufiyaa|Malawin kwacha|Meksikon peso|Malesian ringgit|Mosambikin metical|Namibian dollari|Nigerian naira|\
    Nicaraguan córdoba|Norjan kruunu|Nepalin rupia|Uuden-Seelannin dollari|Omanin rial|Panaman balboa|Perun sol|Papua-Uuden-Guinean kina|Filippiinien peso|Pakistanin rupia|Puolan złoty|Paraguayn guarani|Qatarin rial|Romanian leu|Serbian dinaari|Venäjän rupla|Ruandan frangi|Saudi-Arabian rial|Salomonsaarten dollari|Seychellien rupia|\
    Sudanin punta|Ruotsin kruunu|Singaporen dollari|Saint Helenan punta|Sierra Leonen leone|Sierra Leonen leone (1964–2022)|Somalian šillinki|Surinamen dollari|Etelä-Sudanin punta|São Tomén ja Príncipen dobra|El Salvadorin colón|Syyrian punta|Swazimaan lilangeni|Thaimaan baht|Tadžikistanin somoni|Turkmenistanin manat|Tunisian dinaari|\
    Tongan pa’anga|Turkin liira|Trinidadin ja Tobagon dollari|Taiwanin uusi dollari|Tansanian šillinki|Ukrainan hryvnia|Ugandan šillinki|Yhdysvaltain dollari|Uruguayn peso|Uzbekistanin som|Venezuelan suvereeni bolívar|Vietnamin dong|Vanuatun vatu|Samoan tala|CFA-frangi BEAC|Itä-Karibian dollari|Karibian guldeni|erityisnosto-oikeus (SDR)|\
    CFA-frangi BCEAO|CFP-frangi|etelä-amerikkalaisen ALBA:n laskentayksikkö sucre|Jemenin rial|Etelä-Afrikan randi|Sambian kwacha|Zimbabwen kulta|Zimbabwen dollari (2009)");

#[rustfmt::skip]
static FI_NAMES_LANGUAGE_DIALECTS: LocaleNames = Names::new("bulgaria (Bulgaria)|katalaani (Espanja)|tšekki (Tšekki)|tanska (Tanska)|itävallansaksa|sveitsinyläsaksa|saksa (Saksa)|kreikka (Kreikka)|britannianenglanti|amerikanenglanti|euroopanespanja|meksikonespanja|espanja (Yhdysvallat)|viro (Viro)|suomi (Suomi)|ranska (Belgia)|kanadanranska|sveitsinranska|ranska (Ranska)|iiri (Irlanti)|\
    kroatia (Kroatia)|unkari (Unkari)|islanti (Islanti)|italia (Sveitsi)|italia (Italia)|japani (Japani)|liettua (Liettua)|latvia (Latvia)|malta (Malta)|norjan bokmål (Norja)|flaami|hollanti (Alankomaat)|puola (Puola)|brasilianportugali|euroopanportugali|romania (Romania)|venäjä (Venäjä)|slovakki (Slovakia)|sloveeni (Slovenia)|\
    serbia (kyrillinen, Serbia)|serbia (latinalainen)|ruotsi (Ruotsi)|turkki (Turkki)|ukraina (Ukraina)|kiina (Hongkong – Kiinan erityishallintoalue)|kiina (yksinkertaistettu)|kiina (yksinkertaistettu, Kiina)|kiina (perinteinen)|kiina (perinteinen, Hongkong – Kiinan erityishallintoalue)|kiina (perinteinen, Macao – Kiinan erityishallintoalue)|\
    kiina (perinteinen, Taiwan)|kiina (Macao – Kiinan erityishallintoalue)|kiina (Taiwan)");

#[rustfmt::skip]
static FI_NAMES_ZONES: ZoneNames = Names::new("Greenwichin normaaliaika|Greenwichin normaaliaika|Itä-Afrikan aika|Keski-Euroopan normaaliaika|Itä-Afrikan aika|Greenwichin normaaliaika|Länsi-Afrikan aika|Greenwichin normaaliaika|Greenwichin normaaliaika|Keski-Afrikan aika|Länsi-Afrikan aika|Keski-Afrikan aika|Itä-Euroopan aika|aikavyöhyke: Marokko|Keski-Euroopan aika|\
    Greenwichin normaaliaika|Greenwichin normaaliaika|Itä-Afrikan aika|Itä-Afrikan aika|Länsi-Afrikan aika|aikavyöhyke: Länsi-Sahara|Greenwichin normaaliaika|Keski-Afrikan aika|Keski-Afrikan aika|Etelä-Afrikan aika|Keski-Afrikan aika|Itä-Afrikan aika|Keski-Afrikan aika|Keski-Afrikan aika|Länsi-Afrikan aika|Länsi-Afrikan aika|\
    Länsi-Afrikan aika|Greenwichin normaaliaika|Länsi-Afrikan aika|Keski-Afrikan aika|Keski-Afrikan aika|Länsi-Afrikan aika|Keski-Afrikan aika|Etelä-Afrikan aika|Etelä-Afrikan aika|Itä-Afrikan aika|Greenwichin normaaliaika|Itä-Afrikan aika|Länsi-Afrikan aika|Länsi-Afrikan aika|Greenwichin normaaliaika|Greenwichin normaaliaika|\
    Länsi-Afrikan aika|Greenwichin normaaliaika|Itä-Euroopan normaaliaika|Keski-Euroopan normaaliaika|Keski-Afrikan aika|Havaijin-Aleuttien aika|Alaskan aika|Kanadan Atlantin normaaliaika|Kanadan Atlantin normaaliaika|Brasilian normaaliaika|Argentiinan normaaliaika|Argentiinan normaaliaika|Argentiinan normaaliaika|Argentiinan normaaliaika|\
    Argentiinan normaaliaika|Argentiinan normaaliaika|Argentiinan normaaliaika|Kanadan Atlantin normaaliaika|Paraguayn aika|Brasilian normaaliaika|Yhdysvaltain keskinen normaaliaika|Kanadan Atlantin normaaliaika|Brasilian normaaliaika|Yhdysvaltain keskinen normaaliaika|Kanadan Atlantin normaaliaika|Amazonin normaaliaika|\
    Kolumbian normaaliaika|Kalliovuorten aika|Argentiinan normaaliaika|Kalliovuorten aika|Amazonin normaaliaika|Yhdysvaltain itäinen normaaliaika|Venezuelan aika|Argentiinan normaaliaika|Ranskan Guayanan aika|Yhdysvaltain itäinen normaaliaika|Yhdysvaltain keskinen aika|Yhdysvaltain keskinen normaaliaika|Kalliovuorten aika|\
    Yhdysvaltain itäinen normaaliaika|Argentiinan normaaliaika|Yhdysvaltain keskinen normaaliaika|Chilen aika|Kalliovuorten normaaliaika|Amazonin normaaliaika|Kanadan Atlantin normaaliaika|Greenwichin normaaliaika|Yukonin aika|Kalliovuorten normaaliaika|Kalliovuorten aika|Yhdysvaltain itäinen aika|Kanadan Atlantin normaaliaika|\
    Kalliovuorten aika|Acren normaaliaika|Yhdysvaltain keskinen normaaliaika|Kalliovuorten normaaliaika|Brasilian normaaliaika|Kanadan Atlantin aika|Länsi-Grönlannin aika|Kanadan Atlantin aika|Yhdysvaltain itäinen aika|Kanadan Atlantin normaaliaika|Kanadan Atlantin normaaliaika|Yhdysvaltain keskinen normaaliaika|Ecuadorin aika|Guyanan aika|\
    Kanadan Atlantin aika|Kuuban aika|Meksikon Tyynenmeren normaaliaika|Yhdysvaltain keskinen aika|Yhdysvaltain itäinen aika|Yhdysvaltain itäinen aika|Yhdysvaltain keskinen aika|Yhdysvaltain itäinen aika|Yhdysvaltain itäinen aika|Yhdysvaltain itäinen aika|Yhdysvaltain itäinen aika|Kalliovuorten aika|Yhdysvaltain itäinen aika|\
    Yhdysvaltain itäinen normaaliaika|Argentiinan normaaliaika|Alaskan aika|Yhdysvaltain itäinen aika|Kanadan Atlantin normaaliaika|Bolivian aika|Perun normaaliaika|Yhdysvaltain Tyynenmeren aika|Yhdysvaltain itäinen aika|Kanadan Atlantin normaaliaika|Brasilian normaaliaika|Yhdysvaltain keskinen normaaliaika|Amazonin normaaliaika|\
    Kanadan Atlantin normaaliaika|Kanadan Atlantin normaaliaika|Yhdysvaltain keskinen aika|Meksikon Tyynenmeren normaaliaika|Argentiinan normaaliaika|Yhdysvaltain keskinen aika|Yhdysvaltain keskinen normaaliaika|Alaskan aika|Yhdysvaltain keskinen normaaliaika|Saint-Pierren ja Miquelonin aika|Kanadan Atlantin aika|\
    Yhdysvaltain keskinen normaaliaika|Uruguayn normaaliaika|Kanadan Atlantin normaaliaika|Yhdysvaltain itäinen aika|Yhdysvaltain itäinen aika|Alaskan aika|Fernando de Noronhan normaaliaika|Yhdysvaltain keskinen aika|Yhdysvaltain keskinen aika|Yhdysvaltain keskinen aika|Yhdysvaltain keskinen aika|Yhdysvaltain itäinen normaaliaika|\
    Surinamen aika|Kalliovuorten normaaliaika|Yhdysvaltain itäinen aika|Kanadan Atlantin normaaliaika|Amazonin normaaliaika|Kanadan Atlantin normaaliaika|aikavyöhyke: Punta Arenas|Yhdysvaltain keskinen aika|Brasilian normaaliaika|Yhdysvaltain keskinen normaaliaika|Yhdysvaltain keskinen aika|Acren normaaliaika|Brasilian normaaliaika|\
    Chilen aika|Kanadan Atlantin normaaliaika|Brasilian normaaliaika|Itä-Grönlannin aika|Alaskan aika|Kanadan Atlantin normaaliaika|Newfoundlandin aika|Kanadan Atlantin normaaliaika|Kanadan Atlantin normaaliaika|Kanadan Atlantin normaaliaika|Kanadan Atlantin normaaliaika|Yhdysvaltain keskinen normaaliaika|Yhdysvaltain keskinen normaaliaika|\
    Kanadan Atlantin aika|Yhdysvaltain Tyynenmeren aika|Yhdysvaltain itäinen aika|Kanadan Atlantin normaaliaika|Yhdysvaltain Tyynenmeren aika|Yukonin aika|Yhdysvaltain keskinen aika|Alaskan aika|Länsi-Australian normaaliaika|Davisin aika|Dumont d’Urvillen aika|Itä-Australian aika|Mawsonin aika|Uuden-Seelannin aika|aikavyöhyke: Palmer|\
    Rotheran aika|Syowan aika|aikavyöhyke: Troll|Vostokin aika|Keski-Euroopan aika|Saudi-Arabian normaaliaika|Itä-Kazakstanin aika|aikavyöhyke: Jordania|Kamtšatkan normaaliaika|Länsi-Kazakstanin aika|Länsi-Kazakstanin aika|Turkmenistanin normaaliaika|Länsi-Kazakstanin aika|Saudi-Arabian normaaliaika|Saudi-Arabian normaaliaika|\
    Azerbaidžanin normaaliaika|Indokiinan aika|Krasnojarskin normaaliaika|Itä-Euroopan aika|Kirgisian aika|Brunein aika|Intian aika|Jakutskin normaaliaika|Intian aika|aikavyöhyke: Syyria|Bangladeshin normaaliaika|Itä-Timorin aika|Arabiemiirikuntien normaaliaika|Tadžikistanin aika|Itä-Euroopan aika|Itä-Euroopan aika|Itä-Euroopan aika|\
    Hongkongin normaaliaika|Hovdin normaaliaika|Irkutskin normaaliaika|Länsi-Indonesian aika|Itä-Indonesian aika|Israelin aika|Afganistanin aika|Kamtšatkan normaaliaika|Pakistanin normaaliaika|Nepalin aika|Jakutskin normaaliaika|Krasnojarskin normaaliaika|Malesian aika|Malesian aika|Saudi-Arabian normaaliaika|Kiinan normaaliaika|\
    Magadanin normaaliaika|Keski-Indonesian aika|Filippiinien normaaliaika|Arabiemiirikuntien normaaliaika|Itä-Euroopan aika|Krasnojarskin normaaliaika|Krasnojarskin normaaliaika|Omskin normaaliaika|Länsi-Kazakstanin aika|Indokiinan aika|Länsi-Indonesian aika|Korean normaaliaika|Saudi-Arabian normaaliaika|Itä-Kazakstanin aika|\
    Länsi-Kazakstanin aika|Myanmarin aika|Saudi-Arabian normaaliaika|Indokiinan aika|Magadanin normaaliaika|Uzbekistanin normaaliaika|Korean normaaliaika|Kiinan normaaliaika|Singaporen aika|Magadanin normaaliaika|Taipein normaaliaika|Uzbekistanin normaaliaika|Georgian normaaliaika|Iranin normaaliaika|Bhutanin aika|Japanin normaaliaika|\
    Krasnojarskin normaaliaika|Ulan Batorin normaaliaika|aikavyöhyke: Ürümqi|Vladivostokin normaaliaika|Indokiinan aika|Vladivostokin normaaliaika|Jakutskin normaaliaika|Jekaterinburgin normaaliaika|Armenian normaaliaika|Azorien aika|Kanadan Atlantin aika|Länsi-Euroopan aika|Kap Verden normaaliaika|Länsi-Euroopan aika|Länsi-Euroopan aika|\
    Greenwichin normaaliaika|Etelä-Georgian aika|Greenwichin normaaliaika|Falklandinsaarten normaaliaika|Keski-Australian aika|Itä-Australian normaaliaika|Keski-Australian aika|Keski-Australian normaaliaika|Läntisen Keski-Australian normaaliaika|Itä-Australian aika|Itä-Australian normaaliaika|Lord Howen aika|Itä-Australian aika|\
    Länsi-Australian normaaliaika|Itä-Australian aika|Keski-Euroopan aika|Keski-Euroopan aika|Samaran normaaliaika|Itä-Euroopan aika|Keski-Euroopan aika|Keski-Euroopan aika|Keski-Euroopan aika|Keski-Euroopan aika|Itä-Euroopan aika|Keski-Euroopan aika|Keski-Euroopan aika|Itä-Euroopan aika|Keski-Euroopan aika|aikavyöhyke: Irlanti|\
    Keski-Euroopan aika|aikavyöhyke: Guernsey|Itä-Euroopan aika|aikavyöhyke: Mansaari|Turkin normaaliaika|aikavyöhyke: Jersey|Itä-Euroopan normaaliaika|Itä-Euroopan aika|Moskovan normaaliaika|Länsi-Euroopan aika|Keski-Euroopan aika|aikavyöhyke: Iso-Britannia|Keski-Euroopan aika|Keski-Euroopan aika|Keski-Euroopan aika|Itä-Euroopan aika|\
    Moskovan normaaliaika|Keski-Euroopan aika|Moskovan normaaliaika|Keski-Euroopan aika|Keski-Euroopan aika|Keski-Euroopan aika|Keski-Euroopan aika|Itä-Euroopan aika|Keski-Euroopan aika|Samaran normaaliaika|Keski-Euroopan aika|Keski-Euroopan aika|Samaran normaaliaika|Moskovan normaaliaika|Keski-Euroopan aika|Itä-Euroopan aika|\
    Keski-Euroopan aika|Itä-Euroopan aika|Keski-Euroopan aika|Samaran normaaliaika|Keski-Euroopan aika|Keski-Euroopan aika|Keski-Euroopan aika|Itä-Euroopan aika|Moskovan normaaliaika|Keski-Euroopan aika|Keski-Euroopan aika|Keski-Euroopan aika|Itä-Afrikan aika|Intian valtameren aika|Joulusaaren aika|Kookossaarten aika|Itä-Afrikan aika|\
    Ranskan eteläisten ja antarktisten alueiden aika|Seychellien aika|Malediivien aika|Mauritiuksen normaaliaika|Itä-Afrikan aika|Réunionin aika|Apian normaaliaika|Uuden-Seelannin aika|aikavyöhyke: Bougainville|Chathamin aika|Pääsiäissaaren aika|Vanuatun normaaliaika|Phoenixsaarten aika|Tokelaun aika|Fidžin normaaliaika|Tuvalun aika|\
    Galápagossaarten aika|Gambiersaarten aika|Salomonsaarten aika|Tšamorron aika|Havaijin-Aleuttien normaaliaika|Linesaarten aika|Kosraen aika|Marshallinsaarten aika|Marshallinsaarten aika|Marquesassaarten aika|Samoan normaaliaika|Naurun aika|Niuen aika|Norfolkinsaaren aika|Uuden-Kaledonian normaaliaika|Samoan normaaliaika|Palaun aika|\
    Pitcairnin aika|Pohnpein aika|Papua-Uuden-Guinean aika|Cookinsaarten normaaliaika|Tšamorron aika|Tahitin aika|Gilbertsaarten aika|Tongan normaaliaika|Chuukin aika|Waken aika|Wallisin ja Futunan aika");

#[rustfmt::skip]
const FI_NAMES: NamesData = NamesData {
    regions: &FI_NAMES_REGIONS,
    languages: &FI_NAMES_LANGUAGES,
    currencies: &FI_NAMES_CURRENCIES,
    language_dialects: &FI_NAMES_LANGUAGE_DIALECTS,
    locale_pattern: "{0} ({1})",
    utc_name: "UTC-yleisaika",
    gmt_positive: "UTC+05.00",
    gmt_negative: "UTC-05.00",
    zones: &FI_NAMES_ZONES,
    gmt_zero: "UTC+00.00",
};

#[rustfmt::skip]
const FI_BASE: LocaleData = LocaleData { number: FI_NUMBER, date: FI_DATE, names: FI_NAMES };

#[rustfmt::skip]
pub(super) static FI: LocaleData = FI_BASE;
