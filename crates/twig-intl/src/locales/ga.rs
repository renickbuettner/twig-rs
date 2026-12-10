// Generated from ICU 78.3 (CLDR 48.0); do not edit.

use super::{
    CurrencyNames, CurrencySymbols, DateData, LanguageNames, LocaleData, LocaleNames, MonthNames, Names,
    NamesData, NumberData, RegionNames, WeekdayNames, ZoneNames,
};

#[rustfmt::skip]
static GA_NUMBER_CURRENCY_SYMBOLS: CurrencySymbols = CurrencySymbols::new(&[
    (7u16, "A$"), (19u16, "R$"), (25u16, "CA$"), (29u16, "CN¥"),
    (43u16, "€"), (46u16, "£"), (54u16, "HK$"), (60u16, "₪"),
    (61u16, "₹"), (67u16, "¥"), (73u16, "₩"), (94u16, "MX$"),
    (102u16, "NZ$"), (107u16, "₱"), (132u16, "฿"), (139u16, "NT$"),
    (143u16, "$"), (147u16, "₫"), (150u16, "FCFA"), (151u16, "EC$"),
    (152u16, "Cg."), (154u16, "F CFA"), (155u16, "CFPF"),
]);

#[rustfmt::skip]
const GA_NUMBER: NumberData = NumberData {
    decimal: '.',
    grouping: ',',
    minus: "-",
    infinity: "∞",
    nan: "Nuimh",
    percent_sign: "%",
    min_grouping_digits: 1u8,
    currency_decimal: '.',
    currency_grouping: ',',
    percent_positive: "{number}{percent}",
    percent_negative: "{minus}{number}{percent}",
    currency_positive: "{currency}{number}",
    currency_negative: "{minus}{currency}{number}",
    currency_symbols: &GA_NUMBER_CURRENCY_SYMBOLS,
};

#[rustfmt::skip]
const GA_DATE_MONTHS_FORMAT_WIDE: MonthNames = MonthNames::new([
    "Eanáir", "Feabhra", "Márta", "Aibreán",
    "Bealtaine", "Meitheamh", "Iúil", "Lúnasa",
    "Meán Fómhair", "Deireadh Fómhair", "Samhain", "Nollaig",
]);

#[rustfmt::skip]
const GA_DATE_MONTHS_FORMAT_ABBREVIATED: MonthNames = MonthNames::new([
    "Ean", "Feabh", "Márta", "Aib",
    "Beal", "Meith", "Iúil", "Lún",
    "MFómh", "DFómh", "Samh", "Noll",
]);

#[rustfmt::skip]
const GA_DATE_WEEKDAYS_WIDE: WeekdayNames = WeekdayNames::new([
    "Dé Domhnaigh", "Dé Luain", "Dé Máirt", "Dé Céadaoin",
    "Déardaoin", "Dé hAoine", "Dé Sathairn",
]);

#[rustfmt::skip]
const GA_DATE_WEEKDAYS_ABBREVIATED: WeekdayNames = WeekdayNames::new([
    "Domh", "Luan", "Máirt", "Céad",
    "Déar", "Aoine", "Sath",
]);

#[rustfmt::skip]
const GA_DATE_DATE_PATTERNS: [&str; 4] = ["d'/'M'/'yy", "d' 'MMM' 'yyyy", "d' 'MMMM' 'yyyy", "EEEE' 'd' 'MMMM' 'yyyy"];

#[rustfmt::skip]
const GA_DATE_TIME_PATTERNS: [&str; 4] = ["HH':'mm", "HH':'mm':'ss", "HH':'mm':'ss' 'z", "HH':'mm':'ss' 'zzzz"];

#[rustfmt::skip]
const GA_DATE_DATETIME_PATTERNS: [&str; 4] = ["{date}, {time}", "{date}, {time}", "{date} ag {time}", "{date} ag {time}"];

#[rustfmt::skip]
const GA_DATE: DateData = DateData {
    months_format_wide: GA_DATE_MONTHS_FORMAT_WIDE,
    months_format_abbreviated: GA_DATE_MONTHS_FORMAT_ABBREVIATED,
    months_standalone_wide: GA_DATE_MONTHS_FORMAT_WIDE,
    months_standalone_abbreviated: GA_DATE_MONTHS_FORMAT_ABBREVIATED,
    weekdays_wide: GA_DATE_WEEKDAYS_WIDE,
    weekdays_abbreviated: GA_DATE_WEEKDAYS_ABBREVIATED,
    first_weekday: 1u8,
    am: "r.n.",
    pm: "i.n.",
    date_patterns: GA_DATE_DATE_PATTERNS,
    flexible_am: "r.n.",
    flexible_pm: "i.n.",
    time_patterns: GA_DATE_TIME_PATTERNS,
    datetime_patterns: GA_DATE_DATETIME_PATTERNS,
};

#[rustfmt::skip]
static GA_NAMES_REGIONS: RegionNames = Names::new("Andóra|Aontas na nÉimíríochtaí Arabacha|an Afganastáin|Antigua agus Barbúda|Angaíle|an Albáin|an Airméin|Angóla|Antartaice|an Airgintín|Samó Mheiriceá|an Ostair|an Astráil|Arúba|Oileáin Åland|an Asarbaiseáin|an Bhoisnia agus an Heirseagaivéin|Barbadós|an Bhanglaidéis|an Bheilg|Buircíne Fasó|an Bhulgáir|Bairéin|an Bhurúin|Beinin|\
    Saint Barthélemy|Beirmiúda|Brúiné|an Bholaiv|an Ísiltír Chairibeach|an Bhrasaíl|na Bahámaí|an Bhútáin|Oileán Bouvet|an Bhotsuáin|an Bhealarúis|an Bheilís|Ceanada|Oileáin Cocos (Keeling)|Poblacht Dhaonlathach an Chongó|Poblacht na hAfraice Láir|Congó-Brazzaville|an Eilvéis|Côte d’Ivoire|Oileáin Cook|an tSile|Camarún|an tSín|an Cholóim|\
    Cósta Ríce|Cúba|Poblacht Cabo Verde|Cúrasó|Oileán na Nollag|an Chipir|an tSeicia|an Ghearmáin|Djibouti|an Danmhairg|Doiminice|an Phoblacht Dhoiminiceach|an Ailgéir|Eacuadór|an Eastóin|an Éigipt|an Sahára Thiar|an Eiritré|an Spáinn|an Aetóip|an Fhionlainn|Fidsí|Oileáin Fháclainne|an Mhicrinéis|Oileáin Fharó|an Fhrainc|an Ghabúin|\
    an Ríocht Aontaithe|Greanáda|an tSeoirsia|Guáin na Fraince|Geansaí|Gána|Giobráltar|an Ghraonlainn|an Ghaimbia|an Ghuine|Guadalúip|an Ghuine Mheánchiorclach|an Ghréig|An tSeoirsia Theas agus Oileáin Sandwich Theas|Guatamala|Guam|Guine Bissau|An Ghuáin|Sainréigiún Riaracháin Hong Cong, Daonphoblacht na Síne|\
    Oileán Heard agus Oileáin McDonald|Hondúras|an Chróit|Háítí|an Ungáir|an Indinéis|Éire|Iosrael|Oileán Mhanann|an India|Críoch Aigéan Indiach na Breataine|an Iaráic|an Iaráin|an Íoslainn|an Iodáil|Geirsí|Iamáice|an Iordáin|an tSeapáin|an Chéinia|an Chirgeastáin|an Chambóid|Ciribeas|Oileáin Chomóra|San Críostóir-Nimheas|an Chóiré Thuaidh|\
    an Chóiré Theas|Cuáit|Oileáin Cayman|an Chasacstáin|Laos|an Liobáin|Saint Lucia|Lichtinstéin|Srí Lanca|an Libéir|Leosóta|an Liotuáin|Lucsamburg|an Laitvia|an Libia|Maracó|Monacó|an Mholdóiv|Montainéagró|Saint-Martin|Madagascar|Oileáin Marshall|an Mhacadóin Thuaidh|Mailí|Maenmar (Burma)|an Mhongóil|\
    Sainréigiún Riaracháin Macao, Daonphoblacht na Síne|Na hOileáin Mháirianacha Thuaidh|Martinique|an Mháratáin|Montsarat|Málta|Oileán Mhuirís|Oileáin Mhaildíve|an Mhaláiv|Meicsiceo|an Mhalaeisia|Mósaimbíc|an Namaib|an Nua-Chaladóin|an Nígir|Oileán Norfolk|an Nigéir|Nicearagua|an Ísiltír|an Iorua|Neipeal|Nárú|Niue|an Nua-Shéalainn|Óman|\
    Panama|Peiriú|Polainéis na Fraince|Nua-Ghuine Phapua|Na hOileáin Fhilipíneacha|an Phacastáin|an Pholainn|San Pierre agus Miquelon|Oileáin Pitcairn|Pórtó Ríce|na Críocha Palaistíneacha|an Phortaingéil|Oileáin Palau|Paragua|Catar|La Réunion|an Rómáin|an tSeirbia|an Rúis|Ruanda|an Araib Shádach|Oileáin Sholaimh|na Séiséil|an tSúdáin|\
    an tSualainn|Singeapór|San Héilin|an tSlóivéin|Svalbard agus Jan Mayen|an tSlóvaic|Siarra Leon|San Mairíne|an tSeineagáil|an tSomáil|Suranam|an tSúdáin Theas|São Tomé agus Príncipe|An tSalvadóir|Sint Maarten|an tSiria|Esuaitíní|Oileáin na dTurcach agus Caicos|Sead|Críocha Francacha Dheisceart an Domhain|Tóga|an Téalainn|an Táidsíceastáin|\
    Tócalá|Tíomór Thoir|an Tuircméanastáin|an Tuinéis|Tonga|an Tuirc|Oileán na Tríonóide agus Tobága|Túvalú|an Téaváin|an Tansáin|an Úcráin|Uganda|Oileáin Imeallacha S.A.M.|Stáit Aontaithe Mheiriceá|Uragua|an Úisbéiceastáin|Cathair na Vatacáine|San Uinseann agus na Greanáidíní|Veiniséala|Oileáin Bhriotanacha na Maighdean|\
    Oileáin Mheiriceánacha na Maighdean|Vítneam|Vanuatú|Vailís agus Futúna|Samó|Éimin|Mayotte|an Afraic Theas|an tSaimbia|an tSiombáib");

#[rustfmt::skip]
static GA_NAMES_LANGUAGES: LanguageNames = Names::new("Afáiris|Abcáisis|Aivéistis|Afracáinis|Acáinis|Amáiris|Aragóinis|Araibis|Asaimis|Aváiris|Aidhmiris|Asarbaiseáinis|Baiscíris|Bealarúisis|Bulgáiris|Vóispiris|Bioslaimis|Bambairis|Beangáilis|Tibéidis|Briotáinis|Boisnis|Catalóinis|Seisnis|Seamóiris|Corsaicis|Craís|Seicis|Slavais na hEaglaise|Suvaisis|Breatnais|Danmhairgis|Gearmáinis|Divéihis|\
    Seoinicis|Éabhais|Gréigis|Béarla|Esperanto|Spáinnis|Eastóinis|Bascais|Peirsis|Fuláinis|Fionlainnis|Fidsis|Faróis|Fraincis|Freaslainnis Iartharach|Gaeilge|Gaeilge na hAlban|Gailísis|Guaráinis|Gúisearáitis|Manainnis|Hásais|Eabhrais|Hiondúis|Motúis Hírí|Cróitis|Críol Háítí|Ungáiris|Airméinis|Heiréiris|Interlingua|Indinéisis|Interlingue|\
    Íogbóis|Ís Sichuan|Iniúipiaicis|Indinéisis|Ídis|Íoslainnis|Iodáilis|Ionúitis|Eabhrais|Seapáinis|Giúdais|Iáivis|Iáivis|Seoirsis|Congóis|Ciocúis|Cuainiáimis|Casaicis|Kalaallisut|Ciméiris|Cannadais|Cóiréis|Canúiris|Caismíris|Coirdis|Coimis|Coirnis|Cirgisis|Laidin|Lucsambuirgis|Lugandais|Liombuirgis|Liongáilis|Laoisis|Liotuáinis|\
    Lúba-Cataingis|Laitvis|Malagáisis|Mairsillis|Maorais|Macadóinis|Mailéalaimis|Mongóilis|Rómáinis|Maraitis|Malaeis|Máltais|Burmais|Nárúis|Bocmál|N-deibéilis an Tuaiscirt|Neipeailis|Ndongais|Ollainnis|Nua-Ioruais|Ioruais|Ndeibéilis an Deiscirt|Navachóis|Siséivis|Ocsatáinis|Óisibis|Oraimis|Oirísis|Oiséitis|Puinseáibis|Páilis|Polainnis|\
    Paistis|Portaingéilis|Ceatsuais|Rómainis|Rúindis|Rómáinis|Rúisis|Ciniaruaindis|Sanscrait|Sairdínis|Sindis|Sáimis an Tuaiscirt|Sangóis|Seirbis (Laidineach)|Siolóinis|Slóvaicis|Slóivéinis|Samóis|Seoinis|Somáilis|Albáinis|Seirbis|Suaisis|Sútúis an Deiscirt|Sundais|Sualainnis|Svahaílis|Tamailis|Teileagúis|Taidsícis|Téalainnis|Tigrinis|\
    Tuircméinis|Filipínis|Suáinis|Tongais|Tuircis|Songais|Tatairis|Acáinis|Taihítis|Uigiúiris|Úcráinis|Urdúis|Úisbéiceastáinis|Veindis|Vítneaimis|Volapük|Vallúnais|Volaifis|Cóisis|Giúdais|Iarúibis|Siuáingis|Sínis|Súlúis");

#[rustfmt::skip]
static GA_NAMES_CURRENCIES: CurrencyNames = Names::new("Dirham Aontas na nÉimíríochtaí Arabacha|Afghani na hAfganastáine|Lek na hAlbáine|Dram na hAirméine|Gildear Aintillí na hÍsiltíre|Kwanza Angóla|Peso na hAirgintíne|Dollar na hAstráile|Flóirín Arúba|Manat na hAsarbaiseáine|Marg Inmhalartaithe na Boisnia-Heirseagaivéine|Dollar Bharbadós|Taka na Banglaidéise|Lev na Bulgáire|Dinar Bhairéin|\
    Franc na Burúine|Dollar Bheirmiúda|Dollar Bhrúiné|Boliviano|Real na Brasaíle|Dollar na mBahámaí|Ngultrum na Bútáine|Pula na Botsuáine|Rúbal na Bealarúise|Dollar na Beilíse|Dollar Cheanada|Franc an Chongó|Franc na hEilvéise|Peso na Sile|Yuan na Síne|Peso na Colóime|Colón Chósta Ríce|Peso Inmhalartaithe Chúba|Peso Chúba|Escudo Rinn Verde|\
    Koruna Phoblacht na Seice|Franc Djibouti|Coróin na Danmhairge|Peso na Poblachta Doiminicí|Dinar na hAilgéire|Punt na hÉigipte|Nakfa na hEiritré|Birr na hAetóipe|Euro|Dollar Fhidsí|Punt Oileáin Fháclainne|Punt Steirling|Lari na Seoirsia|Cedi Ghána|Punt Ghiobráltar|Dalasi na Gaimbia|Franc na Guine|Quetzal Ghuatamala|Dollar na Guáine|\
    Dollar Hong Cong|Lempira Hondúras|Kuna na Cróite|Gourde Háítí|Forint na hUngáire|Rupiah na hIndinéise|Seiceal Nua Iosrael|Rúipí na hIndia|Dinar na hIaráice|Rial na hIaráine|Króna na hÍoslainne|Dollar na hIamáice|Dinar na hIordáine|Yen na Seapáine|Scilling na Céinia|Som na Cirgeastáine|Riel na Cambóide|Franc Oileáin Chomóra|\
    Won na Cóiré Thuaidh|Won na Cóiré Theas|Dinar Chuáit|Dollar Oileáin Cayman|Tenge na Casacstáine|Kip Laos|Punt na Liobáine|Rúipí Shrí Lanca|Dollar na Libéire|Loti Leosóta|Dinar na Libia|Dirham Mharacó|Leu na Moldóive|Ariary Mhadagascar|Denar na Macadóine|Kyat Mhaenmar|Tugrik na Mongóile|Pataca Mhacao|Ouguiya na Máratáine|\
    Rúipí Oileán Mhuirís|Rufiyaa Oileáin Mhaildíve|Kwacha na Maláive|Peso Mheicsiceo|Ringgit na Malaeisia|Metical Mhósaimbíc|Dollar na Namaibe|Naira na Nigéire|Córdoba Nicearagua|Coróin na hIorua|Rúipí Neipeal|Dollar na Nua-Shéalainne|Rial Óman|Balboa Phanama|Sol Pheiriú|Kina Nua-Ghuine Phapua|Peso na nOileán Filipíneach|Rúipí na Pacastáine|\
    Zloty na Polainne|Guaraní Pharagua|Riyal Chatar|Leu na Rómáine|Dinar na Seirbia|Rúbal na Rúise|Franc Ruanda|Riyal na hAraibe Sádaí|Dollar Oileáin Sholomón|Rúipí na Séiséal|Punt na Súdáine|Coróin na Sualainne|Dollar Shingeapór|Punt San Héilin|Leone Shiarra Leon|Leone Shiarra Leon (1964—2022)|Scilling na Somáile|Dollar Shuranam|\
    Punt na Súdáine Theas|Dobra São Tomé agus Príncipe|Colón na Salvadóire|Punt na Siria|Lilangeni na Suasalainne|Baht na Téalainne|Somoni na Táidsíceastáine|Manat na Tuircméanastáine|Dinar na Túinéise|Paʻanga Thonga|Lira na Tuirce|Dollar Oileán na Tríonóide agus Tobága|Dollar Nua na Téaváine|Scilling na Tansáine|Hryvnia na hÚcráine|\
    Scilling Uganda|Dollar S.A.M.|Peso Uragua|Sum na hÚisbéiceastáine|Bolívar Veiniséala|Dong Vítneam|Vatu Vanuatú|Tala Shamó|Franc CFA na hAfraice Láir|Dollar na Cairibe Thoir|gildear Chairib|Cearta Speisialta Tarraingthe|Franc CFA Iarthar na hAfraice|Franc CFP|XSU|Rial Éimin|Rand na hAfraice Theas|Kwacha na Saimbia|ór na Siombáibe|\
    Dollar na Siombáibe (2009)");

#[rustfmt::skip]
static GA_NAMES_LANGUAGE_DIALECTS: LocaleNames = Names::new("Bulgáiris (an Bhulgáir)|Catalóinis (an Spáinn)|Seicis (an tSeicia)|Danmhairgis (an Danmhairg)|Gearmáinis na hOstaire|Ard-Ghearmáinis Eilvéiseach|Gearmáinis (an Ghearmáin)|Gréigis (an Ghréig)|Béarla na Breataine|Béarla Mheiriceá|Spáinnis Eorpach|Spáinnis Mheicsiceach|Spáinnis (Stáit Aontaithe Mheiriceá)|Eastóinis (an Eastóin)|\
    Fionlainnis (an Fhionlainn)|Fraincis (an Bheilg)|Fraincis Cheanada|Fraincis na hEilvéise|Fraincis (an Fhrainc)|Gaeilge (Éire)|Cróitis (an Chróit)|Ungáiris (an Ungáir)|Íoslainnis (an Íoslainn)|Iodáilis (an Eilvéis)|Iodáilis (an Iodáil)|Seapáinis (an tSeapáin)|Liotuáinis (an Liotuáin)|Laitvis (an Laitvia)|Máltais (Málta)|Bocmál (an Iorua)|\
    Pléimeannais|Ollainnis (an Ísiltír)|Polainnis (an Pholainn)|Portaingéilis Bhrasaíleach|Portaingéilis Ibéarach|Rómáinis (an Rómáin)|Rúisis (an Rúis)|Slóvaicis (an tSlóvaic)|Slóivéinis (an tSlóivéin)|Seirbis (Coireallach, an tSeirbia)|Seirbis (Laidineach)|Sualainnis (an tSualainn)|Tuircis (an Tuirc)|Úcráinis (an Úcráin)|\
    Sínis (Sainréigiún Riaracháin Hong Cong, Daonphoblacht na Síne)|Sínis Shimplithe|Sínis (Simplithe, an tSín)|Sínis Thraidisiúnta|Sínis (Traidisiúnta, Sainréigiún Riaracháin Hong Cong, Daonphoblacht na Síne)|Sínis (Traidisiúnta, Sainréigiún Riaracháin Macao, Daonphoblacht na Síne)|Sínis (Traidisiúnta, an Téaváin)|\
    Sínis (Sainréigiún Riaracháin Macao, Daonphoblacht na Síne)|Sínis (an Téaváin)");

#[rustfmt::skip]
static GA_NAMES_ZONES: ZoneNames = Names::new("Meán-Am Greenwich|Meán-Am Greenwich|Am Oirthear na hAfraice|Am Caighdeánach Lár na hEorpa|Am Oirthear na hAfraice|Meán-Am Greenwich|Am Iarthar na hAfraice|Meán-Am Greenwich|Meán-Am Greenwich|Am na hAfraice Láir|Am Iarthar na hAfraice|Am na hAfraice Láir|Am Oirthear na hEorpa|Maracó|Am Lár na hEorpa|Meán-Am Greenwich|Meán-Am Greenwich|\
    Am Oirthear na hAfraice|Am Oirthear na hAfraice|Am Iarthar na hAfraice|an Sahára Thiar|Meán-Am Greenwich|Am na hAfraice Láir|Am na hAfraice Láir|Am na hAfraice Theas|Am na hAfraice Láir|Am Oirthear na hAfraice|Am na hAfraice Láir|Am na hAfraice Láir|Am Iarthar na hAfraice|Am Iarthar na hAfraice|Am Iarthar na hAfraice|Meán-Am Greenwich|\
    Am Iarthar na hAfraice|Am na hAfraice Láir|Am na hAfraice Láir|Am Iarthar na hAfraice|Am na hAfraice Láir|Am na hAfraice Theas|Am na hAfraice Theas|Am Oirthear na hAfraice|Meán-Am Greenwich|Am Oirthear na hAfraice|Am Iarthar na hAfraice|Am Iarthar na hAfraice|Meán-Am Greenwich|Meán-Am Greenwich|Am Iarthar na hAfraice|Meán-Am Greenwich|\
    Am Caighdeánach Oirthear na hEorpa|Am Caighdeánach Lár na hEorpa|Am na hAfraice Láir|Am Haváí-Ailiúit|Am Alasca|Am Caighdeánach an Atlantaigh|Am Caighdeánach an Atlantaigh|Am Caighdeánach Bhrasília|Am Caighdeánach na hAirgintíne|Am Caighdeánach na hAirgintíne|Am Caighdeánach na hAirgintíne|Am Caighdeánach na hAirgintíne|\
    Am Caighdeánach na hAirgintíne|Am Caighdeánach na hAirgintíne|Am Caighdeánach na hAirgintíne|Am Caighdeánach an Atlantaigh|Am Pharagua|Am Caighdeánach Bhrasília|Am Caighdeánach Lárnach Mheiriceá Thuaidh|Am Caighdeánach an Atlantaigh|Am Caighdeánach Bhrasília|Am Caighdeánach Lárnach Mheiriceá Thuaidh|Am Caighdeánach an Atlantaigh|\
    Am Caighdeánach na hAmasóine|Am Caighdeánach na Colóime|Am Sléibhte Mheiriceá Thuaidh|Am Caighdeánach na hAirgintíne|Am Sléibhte Mheiriceá Thuaidh|Am Caighdeánach na hAmasóine|Am Caighdeánach Oirthearach Mheiriceá Thuaidh|Am Veiniséala|Am Caighdeánach na hAirgintíne|Am Ghuáin na Fraince|Am Caighdeánach Oirthearach Mheiriceá Thuaidh|\
    Am Lárnach Mheiriceá Thuaidh|Am Caighdeánach Lárnach Mheiriceá Thuaidh|Am Sléibhte Mheiriceá Thuaidh|Am Caighdeánach Oirthearach Mheiriceá Thuaidh|Am Caighdeánach na hAirgintíne|Am Caighdeánach Lárnach Mheiriceá Thuaidh|Am na Sile|Am Caighdeánach Sléibhte Mheiriceá Thuaidh|Am Caighdeánach na hAmasóine|Am Caighdeánach an Atlantaigh|\
    Meán-Am Greenwich|Am Yukon|Am Caighdeánach Sléibhte Mheiriceá Thuaidh|Am Sléibhte Mheiriceá Thuaidh|Am Oirthearach Mheiriceá Thuaidh|Am Caighdeánach an Atlantaigh|Am Sléibhte Mheiriceá Thuaidh|Am Caighdeánach Acre|Am Caighdeánach Lárnach Mheiriceá Thuaidh|Am Caighdeánach Sléibhte Mheiriceá Thuaidh|Am Caighdeánach Bhrasília|\
    Am an Atlantaigh|Am Iarthar na Graonlainne|Am an Atlantaigh|Am Oirthearach Mheiriceá Thuaidh|Am Caighdeánach an Atlantaigh|Am Caighdeánach an Atlantaigh|Am Caighdeánach Lárnach Mheiriceá Thuaidh|Am Eacuadór|Am na Guáine|Am an Atlantaigh|Am Chúba|Am Caighdeánach Meicsiceach an Aigéin Chiúin|Am Lárnach Mheiriceá Thuaidh|\
    Am Oirthearach Mheiriceá Thuaidh|Am Oirthearach Mheiriceá Thuaidh|Am Lárnach Mheiriceá Thuaidh|Am Oirthearach Mheiriceá Thuaidh|Am Oirthearach Mheiriceá Thuaidh|Am Oirthearach Mheiriceá Thuaidh|Am Oirthearach Mheiriceá Thuaidh|Am Sléibhte Mheiriceá Thuaidh|Am Oirthearach Mheiriceá Thuaidh|Am Caighdeánach Oirthearach Mheiriceá Thuaidh|\
    Am Caighdeánach na hAirgintíne|Am Alasca|Am Oirthearach Mheiriceá Thuaidh|Am Caighdeánach an Atlantaigh|Am na Bolaive|Am Caighdeánach Pheiriú|Am an Aigéin Chiúin|Am Oirthearach Mheiriceá Thuaidh|Am Caighdeánach an Atlantaigh|Am Caighdeánach Bhrasília|Am Caighdeánach Lárnach Mheiriceá Thuaidh|Am Caighdeánach na hAmasóine|\
    Am Caighdeánach an Atlantaigh|Am Caighdeánach an Atlantaigh|Am Lárnach Mheiriceá Thuaidh|Am Caighdeánach Meicsiceach an Aigéin Chiúin|Am Caighdeánach na hAirgintíne|Am Lárnach Mheiriceá Thuaidh|Am Caighdeánach Lárnach Mheiriceá Thuaidh|Am Alasca|Am Caighdeánach Lárnach Mheiriceá Thuaidh|Am Saint-Pierre-et-Miquelon|Am an Atlantaigh|\
    Am Caighdeánach Lárnach Mheiriceá Thuaidh|Am Caighdeánach Uragua|Am Caighdeánach an Atlantaigh|Am Oirthearach Mheiriceá Thuaidh|Am Oirthearach Mheiriceá Thuaidh|Am Alasca|Am Caighdeánach Fernando de Noronha|Am Lárnach Mheiriceá Thuaidh|Am Lárnach Mheiriceá Thuaidh|Am Lárnach Mheiriceá Thuaidh|Am Lárnach Mheiriceá Thuaidh|\
    Am Caighdeánach Oirthearach Mheiriceá Thuaidh|Am Shuranam|Am Caighdeánach Sléibhte Mheiriceá Thuaidh|Am Oirthearach Mheiriceá Thuaidh|Am Caighdeánach an Atlantaigh|Am Caighdeánach na hAmasóine|Am Caighdeánach an Atlantaigh|Punta Arenas|Am Lárnach Mheiriceá Thuaidh|Am Caighdeánach Bhrasília|Am Caighdeánach Lárnach Mheiriceá Thuaidh|\
    Am Lárnach Mheiriceá Thuaidh|Am Caighdeánach Acre|Am Caighdeánach Bhrasília|Am na Sile|Am Caighdeánach an Atlantaigh|Am Caighdeánach Bhrasília|Am Oirthear na Graonlainne|Am Alasca|Am Caighdeánach an Atlantaigh|Am Thalamh an Éisc|Am Caighdeánach an Atlantaigh|Am Caighdeánach an Atlantaigh|Am Caighdeánach an Atlantaigh|\
    Am Caighdeánach an Atlantaigh|Am Caighdeánach Lárnach Mheiriceá Thuaidh|Am Caighdeánach Lárnach Mheiriceá Thuaidh|Am an Atlantaigh|Am an Aigéin Chiúin|Am Oirthearach Mheiriceá Thuaidh|Am Caighdeánach an Atlantaigh|Am an Aigéin Chiúin|Am Yukon|Am Lárnach Mheiriceá Thuaidh|Am Alasca|Am Caighdeánach Iarthar na hAstráile|Am Davis|\
    Am Dumont-d’Urville|Am Oirthear na hAstráile|Am Mawson|Am na Nua-Shéalainne|Tír Palmer|Am Rothera|Am Syowa|Stáisiún Troll|Am Vostok|Am Lár na hEorpa|Am Caighdeánach na hAraibe|Am Oirthear na Casacstáine|an Iordáin|Am Caighdeánach Phetropavlovsk-Kamchatski|Am Iarthar na Casacstáine|Am Iarthar na Casacstáine|\
    Am Caighdeánach na Tuircméanastáine|Am Iarthar na Casacstáine|Am Caighdeánach na hAraibe|Am Caighdeánach na hAraibe|Am Caighdeánach na hAsarbaiseáine|Am na hInd-Síne|Am Caighdeánach Krasnoyarsk|Am Oirthear na hEorpa|Am na Cirgeastáine|Am Bhrúiné Darasalám|Am Caighdeánach na hIndia|Am Caighdeánach Iacútsc|Am Caighdeánach na hIndia|\
    an tSiria|Am Caighdeánach na Banglaidéise|Am Thíomór Thoir|Am Caighdeánach na Murascaille|Am na Táidsíceastáine|Am Oirthear na hEorpa|Am Oirthear na hEorpa|Am Oirthear na hEorpa|Am Caighdeánach Hong Cong|Am Caighdeánach Khovd|Am Caighdeánach Irkutsk|Am Iarthar na hIndinéise|Am Oirthear na hIndinéise|Am Iosrael|Am na hAfganastáine|\
    Am Caighdeánach Phetropavlovsk-Kamchatski|Am Caighdeánach na Pacastáine|Am Neipeal|Am Caighdeánach Iacútsc|Am Caighdeánach Krasnoyarsk|Am na Malaeisia|Am na Malaeisia|Am Caighdeánach na hAraibe|Am Caighdeánach na Síne|Am Caighdeánach Mhagadan|Am Lár na hIndinéise|Am Caighdeánach na nOileán Filipíneach|Am Caighdeánach na Murascaille|\
    Am Oirthear na hEorpa|Am Caighdeánach Krasnoyarsk|Am Caighdeánach Krasnoyarsk|Am Caighdeánach Omsk|Am Iarthar na Casacstáine|Am na hInd-Síne|Am Iarthar na hIndinéise|Am Caighdeánach na Cóiré|Am Caighdeánach na hAraibe|Am Oirthear na Casacstáine|Am Iarthar na Casacstáine|Am Mhaenmar|Am Caighdeánach na hAraibe|Am na hInd-Síne|\
    Am Caighdeánach Mhagadan|Am Caighdeánach na hÚisbéiceastáine|Am Caighdeánach na Cóiré|Am Caighdeánach na Síne|Am Caighdeánach Shingeapór|Am Caighdeánach Mhagadan|Am Caighdeánach Taipei|Am Caighdeánach na hÚisbéiceastáine|Am Caighdeánach na Seoirsia|Am Caighdeánach na hIaráine|Am na Bútáine|Am Caighdeánach na Seapáine|\
    Am Caighdeánach Krasnoyarsk|Am Caighdeánach Ulan Bator|Ürümqi|Am Caighdeánach Vladivostok|Am na hInd-Síne|Am Caighdeánach Vladivostok|Am Caighdeánach Iacútsc|Am Caighdeánach Yekaterinburg|Am Caighdeánach na hAirméine|Am na nAsór|Am an Atlantaigh|Am Iarthar na hEorpa|Am Caighdeánach Rinn Verde|Am Iarthar na hEorpa|Am Iarthar na hEorpa|\
    Meán-Am Greenwich|Am na Seoirsia Theas|Meán-Am Greenwich|Am Caighdeánach Oileáin Fháclainne|Am Lár na hAstráile|Am Caighdeánach Oirthear na hAstráile|Am Lár na hAstráile|Am Caighdeánach Lár na hAstráile|Am Caighdeánach Mheániarthar na hAstráile|Am Oirthear na hAstráile|Am Caighdeánach Oirthear na hAstráile|Am Lord Howe|\
    Am Oirthear na hAstráile|Am Caighdeánach Iarthar na hAstráile|Am Oirthear na hAstráile|Am Lár na hEorpa|Am Lár na hEorpa|Am Caighdeánach Shamara|Am Oirthear na hEorpa|Am Lár na hEorpa|Am Lár na hEorpa|Am Lár na hEorpa|Am Lár na hEorpa|Am Oirthear na hEorpa|Am Lár na hEorpa|Am Lár na hEorpa|Am Oirthear na hEorpa|Am Lár na hEorpa|Éire|\
    Am Lár na hEorpa|Geansaí|Am Oirthear na hEorpa|Oileán Mhanann|an Tuirc|Geirsí|Am Caighdeánach Oirthear na hEorpa|Am Oirthear na hEorpa|Am Caighdeánach Mhoscó|Am Iarthar na hEorpa|Am Lár na hEorpa|an Ríocht Aontaithe|Am Lár na hEorpa|Am Lár na hEorpa|Am Lár na hEorpa|Am Oirthear na hEorpa|Am Caighdeánach Mhoscó|Am Lár na hEorpa|\
    Am Caighdeánach Mhoscó|Am Lár na hEorpa|Am Lár na hEorpa|Am Lár na hEorpa|Am Lár na hEorpa|Am Oirthear na hEorpa|Am Lár na hEorpa|Am Caighdeánach Shamara|Am Lár na hEorpa|Am Lár na hEorpa|Am Caighdeánach Shamara|Am Caighdeánach Mhoscó|Am Lár na hEorpa|Am Oirthear na hEorpa|Am Lár na hEorpa|Am Oirthear na hEorpa|Am Lár na hEorpa|\
    Am Caighdeánach Shamara|Am Lár na hEorpa|Am Lár na hEorpa|Am Lár na hEorpa|Am Oirthear na hEorpa|Am Caighdeánach Mhoscó|Am Lár na hEorpa|Am Lár na hEorpa|Am Lár na hEorpa|Am Oirthear na hAfraice|Am an Aigéin Indiaigh|Am Oileán na Nollag|Am Oileáin Cocos|Am Oirthear na hAfraice|Am Francach Dheisceart an Domhain agus an Antartaigh|\
    Am na Séiséal|Am Oileáin Mhaildíve|Am Caighdeánach Oileán Mhuirís|Am Oirthear na hAfraice|Am Réunion|Am Caighdeánach Shamó|Am na Nua-Shéalainne|Bougainville|Am Chatham|Am Oileán na Cásca|Am Caighdeánach Vanuatú|Am Oileáin an Fhéinics|Am Oileáin Thócaláú|Am Caighdeánach Fhidsí|Am Thúvalú|Am Oileáin Galápagos|Am Gambier|Am Oileáin Sholaimh|\
    Am Caighdeánach Seamórach|Am Caighdeánach Haváí-Ailiúit|Am Oileáin na Líne|Am Kosrae|Am Oileáin Marshall|Am Oileáin Marshall|Am na nOileán Marcasach|Am Caighdeánach Shamó Mheiriceá|Am Nárú|Am Niue|Am Oileán Norfolk|Am Caighdeánach na Nua-Chaladóine|Am Caighdeánach Shamó Mheiriceá|Am Oileáin Palau|Am Pitcairn|Am Pohnpei|\
    Am Nua-Ghuine Phapua|Am Caighdeánach Oileáin Cook|Am Caighdeánach Seamórach|Am Thaihítí|Am Chiribeas|Am Caighdeánach Thonga|Am Chuuk|Am Oileán Wake|Am Wallis agus Futuna");

#[rustfmt::skip]
const GA_NAMES: NamesData = NamesData {
    regions: &GA_NAMES_REGIONS,
    languages: &GA_NAMES_LANGUAGES,
    currencies: &GA_NAMES_CURRENCIES,
    language_dialects: &GA_NAMES_LANGUAGE_DIALECTS,
    locale_pattern: "{0} ({1})",
    utc_name: "Am Uilíoch Lárnach",
    gmt_positive: "MAG+{hour}:{minute}",
    gmt_negative: "MAG-{hour}:{minute}",
    zones: &GA_NAMES_ZONES,
    gmt_zero: "MAG+00:00",
};

#[rustfmt::skip]
const GA_BASE: LocaleData = LocaleData { number: GA_NUMBER, date: GA_DATE, names: GA_NAMES };

#[rustfmt::skip]
pub(super) static GA: LocaleData = GA_BASE;
