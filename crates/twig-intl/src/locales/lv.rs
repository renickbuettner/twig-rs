// Generated from ICU 78.3 (CLDR 48.0); do not edit.

use super::{
    CurrencyNames, CurrencySymbols, DateData, LanguageNames, LocaleData, LocaleNames, MonthNames, Names,
    NamesData, NumberData, RegionNames, WeekdayNames, ZoneNames,
};

#[rustfmt::skip]
static LV_NUMBER_CURRENCY_SYMBOLS: CurrencySymbols = CurrencySymbols::new(&[
    (7u16, "AU$"), (19u16, "R$"), (25u16, "CA$"), (29u16, "CN¥"),
    (43u16, "€"), (46u16, "£"), (54u16, "HK$"), (60u16, "₪"),
    (61u16, "₹"), (67u16, "¥"), (73u16, "₩"), (94u16, "MX$"),
    (102u16, "NZ$"), (132u16, "฿"), (139u16, "NT$"), (143u16, "$"),
    (147u16, "₫"), (150u16, "FCFA"), (151u16, "EC$"), (152u16, "Cg."),
    (154u16, "F CFA"), (155u16, "CFPF"),
]);

#[rustfmt::skip]
const LV_NUMBER: NumberData = NumberData {
    decimal: ',',
    grouping: ' ',
    minus: "-",
    infinity: "∞",
    nan: "NS",
    percent_sign: "%",
    min_grouping_digits: 2u8,
    currency_decimal: ',',
    currency_grouping: ' ',
    percent_positive: "{number}{percent}",
    percent_negative: "{minus}{number}{percent}",
    currency_positive: "{number} {currency}",
    currency_negative: "{minus}{number} {currency}",
    currency_symbols: &LV_NUMBER_CURRENCY_SYMBOLS,
};

#[rustfmt::skip]
const LV_DATE_MONTHS_FORMAT_WIDE: MonthNames = MonthNames::new([
    "janvāris", "februāris", "marts", "aprīlis",
    "maijs", "jūnijs", "jūlijs", "augusts",
    "septembris", "oktobris", "novembris", "decembris",
]);

#[rustfmt::skip]
const LV_DATE_MONTHS_FORMAT_ABBREVIATED: MonthNames = MonthNames::new([
    "janv.", "febr.", "marts", "apr.",
    "maijs", "jūn.", "jūl.", "aug.",
    "sept.", "okt.", "nov.", "dec.",
]);

#[rustfmt::skip]
const LV_DATE_WEEKDAYS_WIDE: WeekdayNames = WeekdayNames::new([
    "svētdiena", "pirmdiena", "otrdiena", "trešdiena",
    "ceturtdiena", "piektdiena", "sestdiena",
]);

#[rustfmt::skip]
const LV_DATE_WEEKDAYS_ABBREVIATED: WeekdayNames = WeekdayNames::new([
    "svētd.", "pirmd.", "otrd.", "trešd.",
    "ceturtd.", "piektd.", "sestd.",
]);

#[rustfmt::skip]
const LV_DATE_DATE_PATTERNS: [&str; 4] = ["dd'.'MM'.'yy", "yyyy'. gada 'd'. 'MMM", "yyyy'. gada 'd'. 'MMMM", "EEEE', 'yyyy'. gada 'd'. 'MMMM"];

#[rustfmt::skip]
const LV_DATE_TIME_PATTERNS: [&str; 4] = ["HH':'mm", "HH':'mm':'ss", "HH':'mm':'ss' 'z", "HH':'mm':'ss' 'zzzz"];

#[rustfmt::skip]
const LV_DATE_DATETIME_PATTERNS: [&str; 4] = ["{date} {time}", "{date} {time}", "{date} {time}", "{date} {time}"];

#[rustfmt::skip]
const LV_DATE: DateData = DateData {
    months_format_wide: LV_DATE_MONTHS_FORMAT_WIDE,
    months_format_abbreviated: LV_DATE_MONTHS_FORMAT_ABBREVIATED,
    months_standalone_wide: LV_DATE_MONTHS_FORMAT_WIDE,
    months_standalone_abbreviated: LV_DATE_MONTHS_FORMAT_ABBREVIATED,
    weekdays_wide: LV_DATE_WEEKDAYS_WIDE,
    weekdays_abbreviated: LV_DATE_WEEKDAYS_ABBREVIATED,
    first_weekday: 1u8,
    am: "priekšp.",
    pm: "pēcp.",
    date_patterns: LV_DATE_DATE_PATTERNS,
    flexible_am: "priekšp.",
    flexible_pm: "pēcp.",
    time_patterns: LV_DATE_TIME_PATTERNS,
    datetime_patterns: LV_DATE_DATETIME_PATTERNS,
};

#[rustfmt::skip]
static LV_NAMES_REGIONS: RegionNames = Names::new("Andora|Apvienotie Arābu Emirāti|Afganistāna|Antigva un Barbuda|Angilja|Albānija|Armēnija|Angola|Antarktika|Argentīna|ASV Samoa|Austrija|Austrālija|Aruba|Olandes salas|Azerbaidžāna|Bosnija un Hercegovina|Barbadosa|Bangladeša|Beļģija|Burkinafaso|Bulgārija|Bahreina|Burundija|Benina|Senbartelmī|Bermudu salas|Bruneja|Bolīvija|\
    Nīderlandes Karību salas|Brazīlija|Bahamu salas|Butāna|Buvē sala|Botsvāna|Baltkrievija|Beliza|Kanāda|Kokosu (Kīlinga) salas|Kongo (Kinšasa)|Centrālāfrikas Republika|Kongo (Brazavila)|Šveice|Kotdivuāra|Kuka salas|Čīle|Kamerūna|Ķīna|Kolumbija|Kostarika|Kuba|Kaboverde|Kirasao|Ziemsvētku sala|Kipra|Čehija|Vācija|Džibutija|Dānija|Dominika|\
    Dominikāna|Alžīrija|Ekvadora|Igaunija|Ēģipte|Rietumsahāra|Eritreja|Spānija|Etiopija|Somija|Fidži|Folklenda salas|Mikronēzija|Fēru salas|Francija|Gabona|Apvienotā Karaliste|Grenāda|Gruzija|Francijas Gviāna|Gērnsija|Gana|Gibraltārs|Grenlande|Gambija|Gvineja|Gvadelupa|Ekvatoriālā Gvineja|Grieķija|Dienviddžordžija un Dienvidsendviču salas|\
    Gvatemala|Guama|Gvineja-Bisava|Gajāna|Ķīnas īpašās pārvaldes apgabals Honkonga|Hērda sala un Makdonalda salas|Hondurasa|Horvātija|Haiti|Ungārija|Indonēzija|Īrija|Izraēla|Menas sala|Indija|Indijas okeāna Britu teritorija|Irāka|Irāna|Islande|Itālija|Džērsija|Jamaika|Jordānija|Japāna|Kenija|Kirgizstāna|Kambodža|Kiribati|Komoru salas|\
    Sentkitsa un Nevisa|Ziemeļkoreja|Dienvidkoreja|Kuveita|Kaimanu salas|Kazahstāna|Laosa|Libāna|Sentlūsija|Lihtenšteina|Šrilanka|Libērija|Lesoto|Lietuva|Luksemburga|Latvija|Lībija|Maroka|Monako|Moldova|Melnkalne|Senmartēna|Madagaskara|Māršala salas|Ziemeļmaķedonija|Mali|Mjanma (Birma)|Mongolija|ĶTR īpašais administratīvais reģions Makao|\
    Ziemeļu Marianas salas|Martinika|Mauritānija|Montserrata|Malta|Maurīcija|Maldīvija|Malāvija|Meksika|Malaizija|Mozambika|Namībija|Jaunkaledonija|Nigēra|Norfolkas sala|Nigērija|Nikaragva|Nīderlande|Norvēģija|Nepāla|Nauru|Niue|Jaunzēlande|Omāna|Panama|Peru|Francijas Polinēzija|Papua-Jaungvineja|Filipīnas|Pakistāna|Polija|\
    Senpjēra un Mikelona|Pitkērnas salas|Puertoriko|Palestīnas teritorijas|Portugāle|Palau|Paragvaja|Katara|Reinjona|Rumānija|Serbija|Krievija|Ruanda|Saūda Arābija|Zālamana salas|Seišelu salas|Sudāna|Zviedrija|Singapūra|Sv.Helēnas sala|Slovēnija|Svalbāra un Jana Majena sala|Slovākija|Sjerraleone|Sanmarīno|Senegāla|Somālija|Surinama|\
    Dienvidsudāna|Santome un Prinsipi|Salvadora|Sintmārtena|Sīrija|Svatini|Tērksas un Kaikosas salas|Čada|Francijas Dienvidjūru teritorija|Togo|Taizeme|Tadžikistāna|Tokelau|Austrumtimora|Turkmenistāna|Tunisija|Tonga|Turcija|Trinidāda un Tobāgo|Tuvalu|Taivāna|Tanzānija|Ukraina|Uganda|ASV Mazās Aizjūras salas|Amerikas Savienotās Valstis|\
    Urugvaja|Uzbekistāna|Vatikāns|Sentvinsenta un Grenadīnas|Venecuēla|Britu Virdžīnas|ASV Virdžīnas|Vjetnama|Vanuatu|Volisa un Futunas salas|Samoa|Jemena|Majota|Dienvidāfrikas Republika|Zambija|Zimbabve");

#[rustfmt::skip]
static LV_NAMES_LANGUAGES: LanguageNames = Names::new("afāru|abhāzu|avesta|afrikandu|akanu|amharu|aragoniešu|arābu|asamiešu|avāru|aimaru|azerbaidžāņu|baškīru|baltkrievu|bulgāru|bhodžpūru|bišlamā|bambaru|bengāļu|tibetiešu|bretoņu|bosniešu|katalāņu|čečenu|čamorru|korsikāņu|krī|čehu|baznīcslāvu|čuvašu|velsiešu|dāņu|vācu|maldīviešu|dzongke|evu|grieķu|angļu|esperanto|spāņu|igauņu|basku|persiešu|\
    fulu|somu|fidžiešu|fēru|franču|rietumfrīzu|īru|skotu gēlu|galisiešu|gvaranu|gudžaratu|meniešu|hausu|ivrits|hindi|hirimotu|horvātu|haitiešu|ungāru|armēņu|hereru|interlingva|indonēziešu|interlingve|igbo|Sičuaņas ji|inupiaku|indonēziešu|ido|islandiešu|itāļu|inuītu|ivrits|japāņu|jidišs|javiešu|javiešu|gruzīnu|kongu|kikuju|kvaņamu|kazahu|\
    grenlandiešu|khmeru|kannadu|korejiešu|kanuru|kašmiriešu|kurdu|komiešu|korniešu|kirgīzu|latīņu|luksemburgiešu|gandu|limburgiešu|lingala|laosiešu|lietuviešu|lubakatanga|latviešu|malagasu|māršaliešu|maoru|maķedoniešu|malajalu|mongoļu|rumāņu|marathu|malajiešu|maltiešu|birmiešu|nauruiešu|norvēģu bukmols|ziemeļndebelu|nepāliešu|ndongu|\
    holandiešu|jaunnorvēģu|norvēģu|dienvidndebelu|navahu|čičeva|oksitāņu|odžibvu|oromu|oriju|osetīnu|pandžabu|pāli|poļu|puštu|portugāļu|kečvu|retoromāņu|rundu|rumāņu|krievu|kiņaruanda|sanskrits|sardīniešu|sindhu|ziemeļsāmu|sango|serbu (latīņu)|singāļu|slovāku|slovēņu|samoāņu|šonu|somāļu|albāņu|serbu|svatu|dienvidsotu|zundu|zviedru|svahili|\
    tamilu|telugu|tadžiku|taju|tigrinja|turkmēņu|filipīniešu|cvanu|tongiešu|turku|congu|tatāru|akanu|taitiešu|uiguru|ukraiņu|urdu|uzbeku|vendu|vjetnamiešu|volapiks|valoņu|volofu|khosu|jidišs|jorubu|džuanu|ķīniešu|zulu");

#[rustfmt::skip]
static LV_NAMES_CURRENCIES: CurrencyNames = Names::new("Apvienoto Arābu Emirātu dirhēms|Afganistānas afgāns|Albānijas leks|Armēnijas drams|Nīderlandes Antiļu guldenis|Angolas kvanza|Argentīnas peso|Austrālijas dolārs|Arubas guldenis|Azerbaidžānas manats|Bosnijas un Hercogovinas konvertējamā marka|Barbadosas dolārs|Bangladešas taka|Bulgārijas leva|Bahreinas dinārs|Burundi franks|Bermudu dolārs|\
    Brunejas dolārs|Bolīvijas boliviano|Brazīlijas reāls|Bahamu dolārs|Butānas ngultrums|Botsvanas pula|Baltkrievijas rubelis|Belizas dolārs|Kanādas dolārs|KDR franks|Šveices franks|Čīles peso|Ķīnas juaņs|Kolumbijas peso|Kostarikas kolons|Kubas konvertējamais peso|Kubas peso|Kaboverdes eskudo|Čehijas krona|Džibutijas franks|Dānijas krona|\
    Dominikānas peso|Alžīrijas dinārs|Ēģiptes mārciņa|Eritrejas nakfa|Etiopijas birs|eiro|Fidži dolārs|Folklenda Salu mārciņa|Lielbritānijas mārciņa|Gruzijas lari|Ganas sedi|Gibraltāra mārciņa|Gambijas dalasi|Gvinejas franks|Gvatemalas ketsals|Gajānas dolārs|Honkongas dolārs|Hondurasas lempīra|Horvātijas kuna|Haiti gurds|Ungārijas forints|\
    Indonēzijas rūpija|Izraēlas šekelis|Indijas rūpija|Irākas dinārs|Irānas riāls|Islandes krona|Jamaikas dolārs|Jordānas dinārs|Japānas jena|Kenijas šiliņš|Kirgizstānas soms|Kambodžas riels|Komoru franks|Ziemeļkorejas vona|Dienvidkorejas vona|Kuveitas dinārs|Kaimanu salu dolārs|Kazahstānas tenge|Laosas kips|Libānas mārciņa|Šrilankas rūpija|\
    Libērijas dolārs|Lesoto loti|Lībijas dinārs|Marokas dirhēms|Moldovas leja|Madagaskaras ariari|Maķedonijas denārs|Mjanmas kjats|Mongolijas tugriks|Makao pataka|Mauritānijas ugija|Maurīcijas rūpija|Maldīvijas rūfija|Malāvijas kvača|Meksikas peso|Malaizijas ringits|Mozambikas metikals|Namībijas dolārs|Nigērijas naira|Nikaragvas kordoba|\
    Norvēģijas krona|Nepālas rūpija|Jaunzēlandes dolārs|Omānas riāls|Panamas balboa|Peru sols|Papua-Jaungvinejas kina|Filipīnu peso|Pakistānas rūpija|Polijas zlots|Paragvajas guarani|Kataras riāls|Rumānijas leja|Serbijas dinārs|Krievijas rublis|Ruandas franks|Saūda Arābijas riāls|Zālamana Salu dolārs|Seišelu salu rūpija|Sudānas mārciņa|\
    Zviedrijas krona|Singapūras dolārs|Sv.Helēnas salas mārciņa|Sjerraleones leone|Sjerraleones leone (1964—2022)|Somālijas šiliņš|Surinamas dolārs|Dienvidsudānas mārciņa|Santome un Prinsipi dobra|Salvadoras kolons|Sīrijas mārciņa|Svazilendas lilangeni|Taizemes bāts|Tadžikistānas somons|Turkmenistānas manats|Tunisijas dinārs|Tongas paanga|\
    Turcijas lira|Trinidādas un Tobāgo dolārs|Taivānas jaunais dolārs|Tanzānijas šiliņš|Ukrainas grivna|Ugandas šiliņš|ASV dolārs|Urugvajas peso|Uzbekistānas sums|Venecuēlas bolivārs|Vjetnamas dongi|Vanuatu vatu|Samoa tala|Centrālāfrikas CFA franks|Austrumkarību dolārs|Karību guldenis|Speciālās aizņēmuma tiesības|Rietumāfrikas CFA franks|\
    CFP franks|XSU|Jemenas riāls|Dienvidāfrikas rends|Zambijas kvača|Zimbabves zelts|Zimbabves dolārs (2009)");

#[rustfmt::skip]
static LV_NAMES_LANGUAGE_DIALECTS: LocaleNames = Names::new("bulgāru (Bulgārija)|katalāņu (Spānija)|čehu (Čehija)|dāņu (Dānija)|vācu (Austrija)|augšvācu (Šveice)|vācu (Vācija)|grieķu (Grieķija)|angļu (Lielbritānija)|angļu (Amerikas Savienotās Valstis)|spāņu (Spānija)|spāņu (Meksika)|spāņu (Amerikas Savienotās Valstis)|igauņu (Igaunija)|somu (Somija)|franču (Beļģija)|franču (Kanāda)|franču (Šveice)|\
    franču (Francija)|īru (Īrija)|horvātu (Horvātija)|ungāru (Ungārija)|islandiešu (Islande)|itāļu (Šveice)|itāļu (Itālija)|japāņu (Japāna)|lietuviešu (Lietuva)|latviešu (Latvija)|maltiešu (Malta)|norvēģu bukmols (Norvēģija)|flāmu|holandiešu (Nīderlande)|poļu (Polija)|portugāļu (Brazīlija)|portugāļu (Portugāle)|rumāņu (Rumānija)|\
    krievu (Krievija)|slovāku (Slovākija)|slovēņu (Slovēnija)|serbu (kirilica, Serbija)|serbu (latīņu)|zviedru (Zviedrija)|turku (Turcija)|ukraiņu (Ukraina)|ķīniešu (Ķīnas īpašās pārvaldes apgabals Honkonga)|ķīniešu vienkāršotā|ķīniešu (vienkāršotā, Ķīna)|ķīniešu tradicionālā|ķīniešu (tradicionālā, Ķīnas īpašās pārvaldes apgabals Honkonga)|\
    ķīniešu (tradicionālā, ĶTR īpašais administratīvais reģions Makao)|ķīniešu (tradicionālā, Taivāna)|ķīniešu (ĶTR īpašais administratīvais reģions Makao)|ķīniešu (Taivāna)");

#[rustfmt::skip]
static LV_NAMES_ZONES: ZoneNames = Names::new("Griničas laiks|Griničas laiks|Austrumāfrikas laiks|Centrāleiropas ziemas laiks|Austrumāfrikas laiks|Griničas laiks|Rietumāfrikas laiks|Griničas laiks|Griničas laiks|Centrālāfrikas laiks|Rietumāfrikas laiks|Centrālāfrikas laiks|Austrumeiropas laiks|Laika josla: Maroka|Centrāleiropas laiks|Griničas laiks|Griničas laiks|Austrumāfrikas laiks|\
    Austrumāfrikas laiks|Rietumāfrikas laiks|Laika josla: Rietumsahāra|Griničas laiks|Centrālāfrikas laiks|Centrālāfrikas laiks|Dienvidāfrikas ziemas laiks|Centrālāfrikas laiks|Austrumāfrikas laiks|Centrālāfrikas laiks|Centrālāfrikas laiks|Rietumāfrikas laiks|Rietumāfrikas laiks|Rietumāfrikas laiks|Griničas laiks|Rietumāfrikas laiks|\
    Centrālāfrikas laiks|Centrālāfrikas laiks|Rietumāfrikas laiks|Centrālāfrikas laiks|Dienvidāfrikas ziemas laiks|Dienvidāfrikas ziemas laiks|Austrumāfrikas laiks|Griničas laiks|Austrumāfrikas laiks|Rietumāfrikas laiks|Rietumāfrikas laiks|Griničas laiks|Griničas laiks|Rietumāfrikas laiks|Griničas laiks|Austrumeiropas ziemas laiks|\
    Centrāleiropas ziemas laiks|Centrālāfrikas laiks|Havaju–Aleutu laiks|Aļaskas laiks|Atlantijas ziemas laiks|Atlantijas ziemas laiks|Brazīlijas ziemas laiks|Argentīnas ziemas laiks|Argentīnas ziemas laiks|Argentīnas ziemas laiks|Argentīnas ziemas laiks|Argentīnas ziemas laiks|Argentīnas ziemas laiks|Argentīnas ziemas laiks|\
    Atlantijas ziemas laiks|Paragvajas laiks|Brazīlijas ziemas laiks|Centrālais ziemas laiks|Atlantijas ziemas laiks|Brazīlijas ziemas laiks|Centrālais ziemas laiks|Atlantijas ziemas laiks|Amazones ziemas laiks|Kolumbijas ziemas laiks|Kalnu laiks|Argentīnas ziemas laiks|Kalnu laiks|Amazones ziemas laiks|Austrumu ziemas laiks|Venecuēlas laiks|\
    Argentīnas ziemas laiks|Francijas Gviānas laiks|Austrumu ziemas laiks|Centrālais laiks|Centrālais ziemas laiks|Kalnu laiks|Austrumu ziemas laiks|Argentīnas ziemas laiks|Centrālais ziemas laiks|Čīles laiks|Kalnu ziemas laiks|Amazones ziemas laiks|Atlantijas ziemas laiks|Griničas laiks|Jukonas laiks|Kalnu ziemas laiks|Kalnu laiks|\
    Austrumu laiks|Atlantijas ziemas laiks|Kalnu laiks|Laika josla: Eirunepé|Centrālais ziemas laiks|Kalnu ziemas laiks|Brazīlijas ziemas laiks|Atlantijas laiks|Rietumgrenlandes laiks|Atlantijas laiks|Austrumu laiks|Atlantijas ziemas laiks|Atlantijas ziemas laiks|Centrālais ziemas laiks|Ekvadoras laiks|Gajānas laiks|Atlantijas laiks|\
    Kubas laiks|Meksikas Klusā okeāna piekrastes ziemas laiks|Centrālais laiks|Austrumu laiks|Austrumu laiks|Centrālais laiks|Austrumu laiks|Austrumu laiks|Austrumu laiks|Austrumu laiks|Kalnu laiks|Austrumu laiks|Austrumu ziemas laiks|Argentīnas ziemas laiks|Aļaskas laiks|Austrumu laiks|Atlantijas ziemas laiks|Bolīvijas laiks|\
    Peru ziemas laiks|Klusā okeāna laiks|Austrumu laiks|Atlantijas ziemas laiks|Brazīlijas ziemas laiks|Centrālais ziemas laiks|Amazones ziemas laiks|Atlantijas ziemas laiks|Atlantijas ziemas laiks|Centrālais laiks|Meksikas Klusā okeāna piekrastes ziemas laiks|Argentīnas ziemas laiks|Centrālais laiks|Centrālais ziemas laiks|Aļaskas laiks|\
    Centrālais ziemas laiks|Senpjēras un Mikelonas laiks|Atlantijas laiks|Centrālais ziemas laiks|Urugvajas ziemas laiks|Atlantijas ziemas laiks|Austrumu laiks|Austrumu laiks|Aļaskas laiks|Fernandu di Noroņas ziemas laiks|Centrālais laiks|Centrālais laiks|Centrālais laiks|Centrālais laiks|Austrumu ziemas laiks|Surinamas laiks|\
    Kalnu ziemas laiks|Austrumu laiks|Atlantijas ziemas laiks|Amazones ziemas laiks|Atlantijas ziemas laiks|Laika josla: Puntaarenasa|Centrālais laiks|Brazīlijas ziemas laiks|Centrālais ziemas laiks|Centrālais laiks|Laika josla: Riobranko|Brazīlijas ziemas laiks|Čīles laiks|Atlantijas ziemas laiks|Brazīlijas ziemas laiks|\
    Austrumgrenlandes laiks|Aļaskas laiks|Atlantijas ziemas laiks|Ņūfaundlendas laiks|Atlantijas ziemas laiks|Atlantijas ziemas laiks|Atlantijas ziemas laiks|Atlantijas ziemas laiks|Centrālais ziemas laiks|Centrālais ziemas laiks|Atlantijas laiks|Klusā okeāna laiks|Austrumu laiks|Atlantijas ziemas laiks|Klusā okeāna laiks|Jukonas laiks|\
    Centrālais laiks|Aļaskas laiks|Austrālijas rietumu ziemas laiks|Deivisas laiks|Dimondirvilas laiks|Austrālijas austrumu laiks|Mosonas laiks|Jaunzēlandes laiks|Laika josla: Pālmera|Roteras laiks|Šovas laiks|Laika josla: Trolla|Vostokas laiks|Centrāleiropas laiks|Arābijas pussalas ziemas laiks|Austrumkazahstānas laiks|\
    Laika josla: Jordānija|Petropavlovskas-Kamčatskas ziemas laiks|Rietumkazahstānas laiks|Rietumkazahstānas laiks|Turkmenistānas ziemas laiks|Rietumkazahstānas laiks|Arābijas pussalas ziemas laiks|Arābijas pussalas ziemas laiks|Azerbaidžānas ziemas laiks|Indoķīnas laiks|Krasnojarskas ziemas laiks|Austrumeiropas laiks|Kirgizstānas laiks|\
    Brunejas Darusalamas laiks|Indijas ziemas laiks|Jakutskas ziemas laiks|Indijas ziemas laiks|Laika josla: Sīrija|Bangladešas ziemas laiks|Austrumtimoras laiks|Persijas līča laiks|Tadžikistānas laiks|Austrumeiropas laiks|Austrumeiropas laiks|Austrumeiropas laiks|Honkongas ziemas laiks|Hovdas ziemas laiks|Irkutskas ziemas laiks|\
    Rietumindonēzijas laiks|Austrumindonēzijas laiks|Izraēlas laiks|Afganistānas laiks|Petropavlovskas-Kamčatskas ziemas laiks|Pakistānas ziemas laiks|Nepālas laiks|Jakutskas ziemas laiks|Krasnojarskas ziemas laiks|Malaizijas laiks|Malaizijas laiks|Arābijas pussalas ziemas laiks|Ķīnas ziemas laiks|Magadanas ziemas laiks|\
    Centrālindonēzijas laiks|Filipīnu ziemas laiks|Persijas līča laiks|Austrumeiropas laiks|Krasnojarskas ziemas laiks|Krasnojarskas ziemas laiks|Omskas ziemas laiks|Rietumkazahstānas laiks|Indoķīnas laiks|Rietumindonēzijas laiks|Korejas ziemas laiks|Arābijas pussalas ziemas laiks|Austrumkazahstānas laiks|Rietumkazahstānas laiks|\
    Mjanmas laiks|Arābijas pussalas ziemas laiks|Indoķīnas laiks|Magadanas ziemas laiks|Uzbekistānas ziemas laiks|Korejas ziemas laiks|Ķīnas ziemas laiks|Singapūras laiks|Magadanas ziemas laiks|Taibei ziemas laiks|Uzbekistānas ziemas laiks|Gruzijas ziemas laiks|Irānas ziemas laiks|Butānas laiks|Japānas ziemas laiks|Krasnojarskas ziemas laiks|\
    Ulanbatoras ziemas laiks|Laika josla: Urumči|Vladivostokas ziemas laiks|Indoķīnas laiks|Vladivostokas ziemas laiks|Jakutskas ziemas laiks|Jekaterinburgas ziemas laiks|Armēnijas ziemas laiks|Azoru salu laiks|Atlantijas laiks|Rietumeiropas laiks|Kaboverdes ziemas laiks|Rietumeiropas laiks|Rietumeiropas laiks|Griničas laiks|\
    Dienviddžordžijas laiks|Griničas laiks|Folklenda (Malvinu) salu ziemas laiks|Austrālijas centrālais laiks|Austrālijas austrumu ziemas laiks|Austrālijas centrālais laiks|Austrālijas centrālais ziemas laiks|Austrālijas centrālais rietumu ziemas laiks|Austrālijas austrumu laiks|Austrālijas austrumu ziemas laiks|Lorda Hava salas laiks|\
    Austrālijas austrumu laiks|Austrālijas rietumu ziemas laiks|Austrālijas austrumu laiks|Centrāleiropas laiks|Centrāleiropas laiks|Samaras ziemas laiks|Austrumeiropas laiks|Centrāleiropas laiks|Centrāleiropas laiks|Centrāleiropas laiks|Centrāleiropas laiks|Austrumeiropas laiks|Centrāleiropas laiks|Centrāleiropas laiks|Austrumeiropas laiks|\
    Centrāleiropas laiks|Laika josla: Īrija|Centrāleiropas laiks|Laika josla: Gērnsija|Austrumeiropas laiks|Laika josla: Menas sala|Turcijas ziemas laiks|Laika josla: Džērsija|Austrumeiropas ziemas laiks|Austrumeiropas laiks|Maskavas ziemas laiks|Rietumeiropas laiks|Centrāleiropas laiks|Laika josla: Apvienotā Karaliste|Centrāleiropas laiks|\
    Centrāleiropas laiks|Centrāleiropas laiks|Austrumeiropas laiks|Maskavas ziemas laiks|Centrāleiropas laiks|Maskavas ziemas laiks|Centrāleiropas laiks|Centrāleiropas laiks|Centrāleiropas laiks|Centrāleiropas laiks|Austrumeiropas laiks|Centrāleiropas laiks|Samaras ziemas laiks|Centrāleiropas laiks|Centrāleiropas laiks|Samaras ziemas laiks|\
    Maskavas ziemas laiks|Centrāleiropas laiks|Austrumeiropas laiks|Centrāleiropas laiks|Austrumeiropas laiks|Centrāleiropas laiks|Samaras ziemas laiks|Centrāleiropas laiks|Centrāleiropas laiks|Centrāleiropas laiks|Austrumeiropas laiks|Maskavas ziemas laiks|Centrāleiropas laiks|Centrāleiropas laiks|Centrāleiropas laiks|Austrumāfrikas laiks|\
    Indijas okeāna laiks|Ziemsvētku salas laiks|Kokosu (Kīlinga) salu laiks|Austrumāfrikas laiks|Francijas Dienvidjūru un Antarktikas teritorijas laiks|Seišeļu salu laiks|Maldīvijas laiks|Maurīcijas ziemas laiks|Austrumāfrikas laiks|Reinjonas laiks|Apijas ziemas laiks|Jaunzēlandes laiks|Laika josla: Bugenvila sala|Četemas laiks|\
    Lieldienu salas laiks|Vanuatu ziemas laiks|Fēniksa salu laiks|Tokelau laiks|Fidži ziemas laiks|Tuvalu laiks|Galapagu laiks|Gambjē salu laiks|Zālamana salu laiks|Čamorra ziemas laiks|Havaju–Aleutu ziemas laiks|Lainas salu laiks|Kosrae laiks|Māršala salu laiks|Māršala salu laiks|Marķīza salu laiks|Samoa ziemas laiks|Nauru laiks|Niues laiks|\
    Norfolkas salas laiks|Jaunkaledonijas ziemas laiks|Samoa ziemas laiks|Palau laiks|Pitkērnas laiks|Ponapē laiks|Papua-Jaungvinejas laiks|Kuka salu ziemas laiks|Čamorra ziemas laiks|Taiti laiks|Gilberta salu laiks|Tongas ziemas laiks|Čūkas laiks|Veika salas laiks|Volisas un Futunas laiks");

#[rustfmt::skip]
const LV_NAMES: NamesData = NamesData {
    regions: &LV_NAMES_REGIONS,
    languages: &LV_NAMES_LANGUAGES,
    currencies: &LV_NAMES_CURRENCIES,
    language_dialects: &LV_NAMES_LANGUAGE_DIALECTS,
    locale_pattern: "{0} ({1})",
    utc_name: "Universālais koordinētais laiks",
    gmt_positive: "GMT+{hour}:{minute}",
    gmt_negative: "GMT-{hour}:{minute}",
    zones: &LV_NAMES_ZONES,
    gmt_zero: "GMT+00:00",
};

#[rustfmt::skip]
const LV_BASE: LocaleData = LocaleData { number: LV_NUMBER, date: LV_DATE, names: LV_NAMES };

#[rustfmt::skip]
pub(super) static LV: LocaleData = LV_BASE;
