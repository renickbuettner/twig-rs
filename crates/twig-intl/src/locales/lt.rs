// Generated from ICU 78.3 (CLDR 48.0); do not edit.

use super::{
    CurrencyNames, CurrencySymbols, DateData, LanguageNames, LocaleData, LocaleNames, MonthNames, Names,
    NamesData, NumberData, RegionNames, WeekdayNames, ZoneNames,
};

#[rustfmt::skip]
static LT_NUMBER_CURRENCY_SYMBOLS: CurrencySymbols = CurrencySymbols::new(&[
    (43u16, "€"), (152u16, "Cg."),
]);

#[rustfmt::skip]
const LT_NUMBER: NumberData = NumberData {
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
    currency_symbols: &LT_NUMBER_CURRENCY_SYMBOLS,
};

#[rustfmt::skip]
const LT_DATE_MONTHS_FORMAT_WIDE: MonthNames = MonthNames::new([
    "sausio", "vasario", "kovo", "balandžio",
    "gegužės", "birželio", "liepos", "rugpjūčio",
    "rugsėjo", "spalio", "lapkričio", "gruodžio",
]);

#[rustfmt::skip]
const LT_DATE_MONTHS_FORMAT_ABBREVIATED: MonthNames = MonthNames::new([
    "01", "02", "03", "04",
    "05", "06", "07", "08",
    "09", "10", "11", "12",
]);

#[rustfmt::skip]
const LT_DATE_MONTHS_STANDALONE_WIDE: MonthNames = MonthNames::new([
    "sausis", "vasaris", "kovas", "balandis",
    "gegužė", "birželis", "liepa", "rugpjūtis",
    "rugsėjis", "spalis", "lapkritis", "gruodis",
]);

#[rustfmt::skip]
const LT_DATE_WEEKDAYS_WIDE: WeekdayNames = WeekdayNames::new([
    "sekmadienis", "pirmadienis", "antradienis", "trečiadienis",
    "ketvirtadienis", "penktadienis", "šeštadienis",
]);

#[rustfmt::skip]
const LT_DATE_WEEKDAYS_ABBREVIATED: WeekdayNames = WeekdayNames::new([
    "sk", "pr", "an", "tr",
    "kt", "pn", "št",
]);

#[rustfmt::skip]
const LT_DATE_DATE_PATTERNS: [&str; 4] = ["yyyy'-'MM'-'dd", "yyyy'-'MM'-'dd", "yyyy' m. 'MMMM' 'd' d.'", "yyyy' m. 'MMMM' 'd' d., 'EEEE"];

#[rustfmt::skip]
const LT_DATE_TIME_PATTERNS: [&str; 4] = ["HH':'mm", "HH':'mm':'ss", "HH':'mm':'ss' 'z", "HH':'mm':'ss' 'zzzz"];

#[rustfmt::skip]
const LT_DATE_DATETIME_PATTERNS: [&str; 4] = ["{date} {time}", "{date} {time}", "{date} {time}", "{date} {time}"];

#[rustfmt::skip]
const LT_DATE: DateData = DateData {
    months_format_wide: LT_DATE_MONTHS_FORMAT_WIDE,
    months_format_abbreviated: LT_DATE_MONTHS_FORMAT_ABBREVIATED,
    months_standalone_wide: LT_DATE_MONTHS_STANDALONE_WIDE,
    months_standalone_abbreviated: LT_DATE_MONTHS_FORMAT_ABBREVIATED,
    weekdays_wide: LT_DATE_WEEKDAYS_WIDE,
    weekdays_abbreviated: LT_DATE_WEEKDAYS_ABBREVIATED,
    first_weekday: 1u8,
    am: "priešpiet",
    pm: "popiet",
    date_patterns: LT_DATE_DATE_PATTERNS,
    flexible_am: "priešpiet",
    flexible_pm: "popiet",
    time_patterns: LT_DATE_TIME_PATTERNS,
    datetime_patterns: LT_DATE_DATETIME_PATTERNS,
};

#[rustfmt::skip]
static LT_NAMES_REGIONS: RegionNames = Names::new("Andora|Jungtiniai Arabų Emyratai|Afganistanas|Antigva ir Barbuda|Angilija|Albanija|Armėnija|Angola|Antarktida|Argentina|Amerikos Samoa|Austrija|Australija|Aruba|Alandų Salos|Azerbaidžanas|Bosnija ir Hercegovina|Barbadosas|Bangladešas|Belgija|Burkina Fasas|Bulgarija|Bahreinas|Burundis|Beninas|Sen Bartelemi|Bermuda|Brunėjus|Bolivija|\
    Karibų Nyderlandai|Brazilija|Bahamos|Butanas|Buvė Sala|Botsvana|Baltarusija|Belizas|Kanada|Kokosų (Kilingo) Salos|Kongas-Kinšasa|Centrinės Afrikos Respublika|Kongas-Brazavilis|Šveicarija|Dramblio Kaulo Krantas|Kuko Salos|Čilė|Kamerūnas|Kinija|Kolumbija|Kosta Rika|Kuba|Žaliasis Kyšulys|Kiurasao|Kalėdų Sala|Kipras|Čekija|Vokietija|Džibutis|\
    Danija|Dominika|Dominikos Respublika|Alžyras|Ekvadoras|Estija|Egiptas|Vakarų Sachara|Eritrėja|Ispanija|Etiopija|Suomija|Fidžis|Folklando salos|Mikronezija|Farerų Salos|Prancūzija|Gabonas|Jungtinė Karalystė|Grenada|Gruzija|Prancūzijos Gviana|Gernsis|Gana|Gibraltaras|Grenlandija|Gambija|Gvinėja|Gvadelupa|Pusiaujo Gvinėja|Graikija|\
    Pietų Džordžija ir Pietų Sandvičo salos|Gvatemala|Guamas|Bisau Gvinėja|Gajana|Ypatingasis Administracinis Kinijos Regionas Honkongas|Herdo ir Makdonaldo Salos|Hondūras|Kroatija|Haitis|Vengrija|Indonezija|Airija|Izraelis|Meno Sala|Indija|Indijos Vandenyno Britų Sritis|Irakas|Iranas|Islandija|Italija|Džersis|Jamaika|Jordanija|Japonija|\
    Kenija|Kirgizija|Kambodža|Kiribatis|Komorai|Sent Kitsas ir Nevis|Šiaurės Korėja|Pietų Korėja|Kuveitas|Kaimanų Salos|Kazachstanas|Laosas|Libanas|Sent Lusija|Lichtenšteinas|Šri Lanka|Liberija|Lesotas|Lietuva|Liuksemburgas|Latvija|Libija|Marokas|Monakas|Moldova|Juodkalnija|Sen Martenas|Madagaskaras|Maršalo Salos|Šiaurės Makedonija|Malis|\
    Mianmaras (Birma)|Mongolija|Ypatingasis Administracinis Kinijos Regionas Makao|Marianos Šiaurinės Salos|Martinika|Mauritanija|Montseratas|Malta|Mauricijus|Maldyvai|Malavis|Meksika|Malaizija|Mozambikas|Namibija|Naujoji Kaledonija|Nigeris|Norfolko sala|Nigerija|Nikaragva|Nyderlandai|Norvegija|Nepalas|Nauru|Niujė|Naujoji Zelandija|Omanas|\
    Panama|Peru|Prancūzijos Polinezija|Papua Naujoji Gvinėja|Filipinai|Pakistanas|Lenkija|Sen Pjeras ir Mikelonas|Pitkerno salos|Puerto Rikas|Palestinos teritorija|Portugalija|Palau|Paragvajus|Kataras|Reunjonas|Rumunija|Serbija|Rusija|Ruanda|Saudo Arabija|Saliamono Salos|Seišeliai|Sudanas|Švedija|Singapūras|Šv. Elenos Sala|Slovėnija|\
    Svalbardas ir Janas Majenas|Slovakija|Siera Leonė|San Marinas|Senegalas|Somalis|Surinamas|Pietų Sudanas|San Tomė ir Prinsipė|Salvadoras|Sint Martenas|Sirija|Svazilandas|Terkso ir Kaikoso Salos|Čadas|Prancūzijos Pietų sritys|Togas|Tailandas|Tadžikija|Tokelau|Rytų Timoras|Turkmėnistanas|Tunisas|Tonga|Turkija|Trinidadas ir Tobagas|Tuvalu|\
    Taivanas|Tanzanija|Ukraina|Uganda|Jungtinių Valstijų Mažosios Tolimosios Salos|Jungtinės Valstijos|Urugvajus|Uzbekistanas|Vatikano Miesto Valstybė|Šventasis Vincentas ir Grenadinai|Venesuela|Didžiosios Britanijos Mergelių Salos|Jungtinių Valstijų Mergelių Salos|Vietnamas|Vanuatu|Volisas ir Futūna|Samoa|Jemenas|Majotas|Pietų Afrika|\
    Zambija|Zimbabvė");

#[rustfmt::skip]
static LT_NAMES_LANGUAGES: LanguageNames = Names::new("afarų|abchazų|avestų|afrikanų|akanų|amharų|aragonesų|arabų|asamų|avarikų|aimarų|azerbaidžaniečių|baškirų|baltarusių|bulgarų|baučpuri|bislama|bambarų|bengalų|tibetiečių|bretonų|bosnių|katalonų|čečėnų|čamorų|korsikiečių|kry|čekų|bažnytinė slavų|čiuvašų|valų|danų|vokiečių|divehų|botijų|evių|graikų|anglų|esperanto|ispanų|estų|baskų|persų|\
    fulahų|suomių|fidžių|farerų|prancūzų|vakarų fryzų|airių|škotų (gėlų)|galisų|gvaranių|gudžaratų|meniečių|hausų|hebrajų|hindi|hiri motu|kroatų|Haičio|vengrų|armėnų|hererų|tarpinė|indoneziečių|interkalba|igbų|sičuan ji|inupiakų|indoneziečių|ido|islandų|italų|inukitut|hebrajų|japonų|jidiš|javiečių|javiečių|gruzinų|Kongo|kikujų|kuaniama|\
    kazachų|kalalisut|khmerų|kanadų|korėjiečių|kanurių|kašmyrų|kurdų|komi|kornų|kirgizų|lotynų|liuksemburgiečių|ganda|limburgiečių|ngalų|laosiečių|lietuvių|luba katanga|latvių|malagasų|Maršalo Salų|maorių|makedonų|malajalių|mongolų|rumunų|maratų|malajiečių|maltiečių|birmiečių|naurų|norvegų bukmolas|šiaurės ndebelų|nepaliečių|ndongų|olandų|\
    naujoji norvegų|norvegų|pietų ndebele|navajų|nianjų|očitarų|ojibva|oromų|odijų|osetinų|pendžabų|pali|lenkų|puštūnų|portugalų|kečujų|retoromanų|rundi|rumunų|rusų|kinjaruandų|sanskritas|sardiniečių|sindų|šiaurės samių|sango|serbų (lotynų)|sinhalų|slovakų|slovėnų|Samoa|šonų|somaliečių|albanų|serbų|svatų|pietų Soto|sundų|švedų|suahilių|\
    tamilų|telugų|tadžikų|tajų|tigrajų|turkmėnų|filipiniečių|tsvanų|tonganų|turkų|tsongų|totorių|akanų|taitiečių|uigūrų|ukrainiečių|urdų|uzbekų|vendų|vietnamiečių|volapiuko|valonų|volofų|kosų|jidiš|jorubų|chuang|kinų|zulų");

#[rustfmt::skip]
static LT_NAMES_CURRENCIES: CurrencyNames = Names::new("Jungtinių Arabų Emyratų dirhamas|Afganistano afganis|Albanijos lekas|Armėnijos dramas|Olandijos Antilų guldenas|Angolos kvanza|Argentinos pesas|Australijos doleris|Arubos guldenas|Azerbaidžano manatas|Bosnijos ir Hercegovinos konvertuojamoji markė|Barbadoso doleris|Bangladešo taka|Bulgarijos levas|Bahreino dinaras|Burundžio frankas|\
    Bermudos doleris|Brunėjaus doleris|Bolivijos bolivijanas|Brazilijos realas|Bahamų doleris|Butano ngultrumas|Botsvanos pula|Baltarusijos rublis|Belizo doleris|Kanados doleris|Kongo frankas|Šveicarijos frankas|Čilės pesas|Kinijos ženminbi juanis|Kolumbijos pesas|Kosta Rikos kolonas|Kubos konvertuojamasis pesas|Kubos pesas|\
    Žaliojo Kyšulio eskudas|Čekijos krona|Džibučio frankas|Danijos krona|Dominikos pesas|Alžyro dinaras|Egipto svaras|Eritrėjos nakfa|Etiopijos biras|Euras|Fidžio doleris|Falklando salų svaras|Didžiosios Britanijos svaras|Gruzijos laris|Ganos sedis|Gibraltaro svaras|Gambijos dalasis|Gvinėjos frankas|Gvatemalos ketcalis|Gajanos doleris|\
    Honkongo doleris|Hondūro lempira|Kroatijos kuna|Haičio gurdas|Vengrijos forintas|Indonezijos rupija|Izraelio naujasis šekelis|Indijos rupija|Irako dinaras|Irano rialas|Islandijos krona|Jamaikos doleris|Jordanijos dinaras|Japonijos jena|Kenijos šilingas|Kirgizijos somas|Kambodžos rielis|Komoro frankas|Šiaurės Korėjos vonas|\
    Pietų Korėjos vonas|Kuveito dinaras|Kaimanų salų doleris|Kazachstano tengė|Laoso kipas|Libano svaras|Šri Lankos rupija|Liberijos doleris|Lesoto lotis|Libijos dinaras|Maroko dirhamas|Moldovos lėja|Madagaskaro ariaris|Makedonijos denaras|Mianmaro kijatas|Mongolijos tugrikas|Makao pataka|Mauritanijos ugija|Mauricijaus rupija|Maldyvų rufija|\
    Malavio kvača|Meksikos pesas|Malaizijos ringitas|Mozambiko metikalis|Namibijos doleris|Nigerijos naira|Nikaragvos kordoba|Norvegijos krona|Nepalo rupija|Naujosios Zelandijos doleris|Omano rialas|Panamos balboja|Peru solis|Papua Naujosios Gvinėjos kina|Filipinų pesas|Pakistano rupija|Lenkijos zlotas|Paragvajaus guaranis|Kataro rialas|\
    Rumunijos lėja|Serbijos dinaras|Rusijos rublis|Ruandos frankas|Saudo Arabijos rijalas|Saliamono salų doleris|Seišelių rupija|Sudano svaras|Švedijos krona|Singapūro doleris|Šv. Elenos salų svaras|Siera Leonės leonė|Siera Leonės leonė (1964—2022)|Somalio šilingas|Surimano doleris|Pietų Sudano svaras|San Tomės ir Principės dobra|\
    Salvadoro kolonas|Sirijos svaras|Svazilando lilangenis|Tailando batas|Tadžikistano somonis|Turkmėnistano manatas|Tuniso dinaras|Tongo paanga|Turkijos lira|Trinidado ir Tobago doleris|Taivano naujasis doleris|Tanzanijos šilingas|Ukrainos grivina|Ugandos šilingas|JAV doleris|Urugvajaus pesas|Uzbekistano sumas|Venesuelos bolivaras|\
    Vietnamo dongas|Vanuatu vatas|Samoa tala|CFA BEAC frankas|Rytų Karibų doleris|Karibų guldenas|SDR tarptautinis valiutos fondas|CFA BCEAO frankas|CFP frankas|Sukrė|Jemeno rialas|Pietų Afrikos Respublikos randas|Zambijos kvača|Zimbabvės auksas|Zimbabvės doleris (2009)");

#[rustfmt::skip]
static LT_NAMES_LANGUAGE_DIALECTS: LocaleNames = Names::new("bulgarų (Bulgarija)|katalonų (Ispanija)|čekų (Čekija)|danų (Danija)|Austrijos vokiečių|Šveicarijos aukštutinė vokiečių|vokiečių (Vokietija)|graikų (Graikija)|Didžiosios Britanijos anglų|Jungtinių Valstijų anglų|ispanų (Ispanija)|ispanų (Meksika)|ispanų (Jungtinės Valstijos)|estų (Estija)|suomių (Suomija)|prancūzų (Belgija)|\
    Kanados prancūzų|Šveicarijos prancūzų|prancūzų (Prancūzija)|airių (Airija)|kroatų (Kroatija)|vengrų (Vengrija)|islandų (Islandija)|italų (Šveicarija)|italų (Italija)|japonų (Japonija)|lietuvių (Lietuva)|latvių (Latvija)|maltiečių (Malta)|norvegų bukmolas (Norvegija)|flamandų|olandų (Nyderlandai)|lenkų (Lenkija)|portugalų (Brazilija)|\
    portugalų (Portugalija)|rumunų (Rumunija)|rusų (Rusija)|slovakų (Slovakija)|slovėnų (Slovėnija)|serbų (kirilica, Serbija)|serbų (lotynų)|švedų (Švedija)|turkų (Turkija)|ukrainiečių (Ukraina)|kinų (Ypatingasis Administracinis Kinijos Regionas Honkongas)|supaprastintoji kinų|kinų (supaprastinti, Kinija)|tradicinė kinų|\
    kinų (tradiciniai, Ypatingasis Administracinis Kinijos Regionas Honkongas)|kinų (tradiciniai, Ypatingasis Administracinis Kinijos Regionas Makao)|kinų (tradiciniai, Taivanas)|kinų (Ypatingasis Administracinis Kinijos Regionas Makao)|kinų (Taivanas)");

#[rustfmt::skip]
static LT_NAMES_ZONES: ZoneNames = Names::new("Grinvičo laikas|Grinvičo laikas|Rytų Afrikos laikas|Vidurio Europos žiemos laikas|Rytų Afrikos laikas|Grinvičo laikas|Vakarų Afrikos laikas|Grinvičo laikas|Grinvičo laikas|Centrinės Afrikos laikas|Vakarų Afrikos laikas|Centrinės Afrikos laikas|Rytų Europos laikas|Laikas: Marokas|Vidurio Europos laikas|Grinvičo laikas|Grinvičo laikas|\
    Rytų Afrikos laikas|Rytų Afrikos laikas|Vakarų Afrikos laikas|Laikas: Vakarų Sachara|Grinvičo laikas|Centrinės Afrikos laikas|Centrinės Afrikos laikas|Pietų Afrikos laikas|Centrinės Afrikos laikas|Rytų Afrikos laikas|Centrinės Afrikos laikas|Centrinės Afrikos laikas|Vakarų Afrikos laikas|Vakarų Afrikos laikas|Vakarų Afrikos laikas|\
    Grinvičo laikas|Vakarų Afrikos laikas|Centrinės Afrikos laikas|Centrinės Afrikos laikas|Vakarų Afrikos laikas|Centrinės Afrikos laikas|Pietų Afrikos laikas|Pietų Afrikos laikas|Rytų Afrikos laikas|Grinvičo laikas|Rytų Afrikos laikas|Vakarų Afrikos laikas|Vakarų Afrikos laikas|Grinvičo laikas|Grinvičo laikas|Vakarų Afrikos laikas|\
    Grinvičo laikas|Rytų Europos žiemos laikas|Vidurio Europos žiemos laikas|Centrinės Afrikos laikas|Havajų-Aleutų laikas|Aliaskos laikas|Atlanto žiemos laikas|Atlanto žiemos laikas|Brazilijos žiemos laikas|Argentinos žiemos laikas|Argentinos žiemos laikas|Argentinos žiemos laikas|Argentinos žiemos laikas|Argentinos žiemos laikas|\
    Argentinos žiemos laikas|Argentinos žiemos laikas|Atlanto žiemos laikas|Paragvajaus laikas|Brazilijos žiemos laikas|Šiaurės Amerikos centro žiemos laikas|Atlanto žiemos laikas|Brazilijos žiemos laikas|Šiaurės Amerikos centro žiemos laikas|Atlanto žiemos laikas|Amazonės žiemos laikas|Kolumbijos žiemos laikas|Šiaurės Amerikos kalnų laikas|\
    Argentinos žiemos laikas|Šiaurės Amerikos kalnų laikas|Amazonės žiemos laikas|Šiaurės Amerikos rytų žiemos laikas|Venesuelos laikas|Argentinos žiemos laikas|Prancūzijos Gvianos laikas|Šiaurės Amerikos rytų žiemos laikas|Šiaurės Amerikos centro laikas|Šiaurės Amerikos centro žiemos laikas|Šiaurės Amerikos kalnų laikas|\
    Šiaurės Amerikos rytų žiemos laikas|Argentinos žiemos laikas|Šiaurės Amerikos centro žiemos laikas|Čilės laikas|Šiaurės Amerikos kalnų žiemos laikas|Amazonės žiemos laikas|Atlanto žiemos laikas|Grinvičo laikas|Jukono laikas|Šiaurės Amerikos kalnų žiemos laikas|Šiaurės Amerikos kalnų laikas|Šiaurės Amerikos rytų laikas|\
    Atlanto žiemos laikas|Šiaurės Amerikos kalnų laikas|Ako standartinis laikas|Šiaurės Amerikos centro žiemos laikas|Šiaurės Amerikos kalnų žiemos laikas|Brazilijos žiemos laikas|Atlanto laikas|Grenlandijos vakarų laikas|Atlanto laikas|Šiaurės Amerikos rytų laikas|Atlanto žiemos laikas|Atlanto žiemos laikas|\
    Šiaurės Amerikos centro žiemos laikas|Ekvadoro laikas|Gajanos laikas|Atlanto laikas|Kubos laikas|Meksikos Ramiojo vandenyno žiemos laikas|Šiaurės Amerikos centro laikas|Šiaurės Amerikos rytų laikas|Šiaurės Amerikos rytų laikas|Šiaurės Amerikos centro laikas|Šiaurės Amerikos rytų laikas|Šiaurės Amerikos rytų laikas|\
    Šiaurės Amerikos rytų laikas|Šiaurės Amerikos rytų laikas|Šiaurės Amerikos kalnų laikas|Šiaurės Amerikos rytų laikas|Šiaurės Amerikos rytų žiemos laikas|Argentinos žiemos laikas|Aliaskos laikas|Šiaurės Amerikos rytų laikas|Atlanto žiemos laikas|Bolivijos laikas|Peru žiemos laikas|Šiaurės Amerikos Ramiojo vandenyno laikas|\
    Šiaurės Amerikos rytų laikas|Atlanto žiemos laikas|Brazilijos žiemos laikas|Šiaurės Amerikos centro žiemos laikas|Amazonės žiemos laikas|Atlanto žiemos laikas|Atlanto žiemos laikas|Šiaurės Amerikos centro laikas|Meksikos Ramiojo vandenyno žiemos laikas|Argentinos žiemos laikas|Šiaurės Amerikos centro laikas|\
    Šiaurės Amerikos centro žiemos laikas|Aliaskos laikas|Šiaurės Amerikos centro žiemos laikas|Sen Pjero ir Mikelono laikas|Atlanto laikas|Šiaurės Amerikos centro žiemos laikas|Urugvajaus žiemos laikas|Atlanto žiemos laikas|Šiaurės Amerikos rytų laikas|Šiaurės Amerikos rytų laikas|Aliaskos laikas|Fernando de Noronjos žiemos laikas|\
    Šiaurės Amerikos centro laikas|Šiaurės Amerikos centro laikas|Šiaurės Amerikos centro laikas|Šiaurės Amerikos centro laikas|Šiaurės Amerikos rytų žiemos laikas|Surinamo laikas|Šiaurės Amerikos kalnų žiemos laikas|Šiaurės Amerikos rytų laikas|Atlanto žiemos laikas|Amazonės žiemos laikas|Atlanto žiemos laikas|Laikas: Punta Arenasas|\
    Šiaurės Amerikos centro laikas|Brazilijos žiemos laikas|Šiaurės Amerikos centro žiemos laikas|Šiaurės Amerikos centro laikas|Ako standartinis laikas|Brazilijos žiemos laikas|Čilės laikas|Atlanto žiemos laikas|Brazilijos žiemos laikas|Grenlandijos rytų laikas|Aliaskos laikas|Atlanto žiemos laikas|Niufaundlendo laikas|Atlanto žiemos laikas|\
    Atlanto žiemos laikas|Atlanto žiemos laikas|Atlanto žiemos laikas|Šiaurės Amerikos centro žiemos laikas|Šiaurės Amerikos centro žiemos laikas|Atlanto laikas|Šiaurės Amerikos Ramiojo vandenyno laikas|Šiaurės Amerikos rytų laikas|Atlanto žiemos laikas|Šiaurės Amerikos Ramiojo vandenyno laikas|Jukono laikas|Šiaurės Amerikos centro laikas|\
    Aliaskos laikas|Vakarų Australijos žiemos laikas|Deiviso laikas|Diumono d’Urvilio laikas|Rytų Australijos laikas|Mosono laikas|Naujosios Zelandijos laikas|Laikas: Palmeris|Roteros laikas|Siovos laikas|Laikas: Trolis|Vostoko laikas|Vidurio Europos laikas|Arabijos žiemos laikas|Rytų Kazachstano laikas|Laikas: Jordanija|\
    Kamčiatkos Petropavlovsko žiemos laikas|Vakarų Kazachstano laikas|Vakarų Kazachstano laikas|Turkmėnistano žiemos laikas|Vakarų Kazachstano laikas|Arabijos žiemos laikas|Arabijos žiemos laikas|Azerbaidžano žiemos laikas|Indokinijos laikas|Krasnojarsko žiemos laikas|Rytų Europos laikas|Kirgistano laikas|Brunėjaus Darusalamo laikas|\
    Indijos laikas|Jakutsko žiemos laikas|Indijos laikas|Laikas: Sirija|Bangladešo žiemos laikas|Rytų Timoro laikas|Persijos įlankos laikas|Tadžikistano laikas|Rytų Europos laikas|Rytų Europos laikas|Rytų Europos laikas|Honkongo žiemos laikas|Hovdo žiemos laikas|Irkutsko žiemos laikas|Vakarų Indonezijos laikas|Rytų Indonezijos laikas|\
    Izraelio laikas|Afganistano laikas|Kamčiatkos Petropavlovsko žiemos laikas|Pakistano žiemos laikas|Nepalo laikas|Jakutsko žiemos laikas|Krasnojarsko žiemos laikas|Malaizijos laikas|Malaizijos laikas|Arabijos žiemos laikas|Kinijos žiemos laikas|Magadano žiemos laikas|Centrinės Indonezijos laikas|Filipinų žiemos laikas|\
    Persijos įlankos laikas|Rytų Europos laikas|Krasnojarsko žiemos laikas|Krasnojarsko žiemos laikas|Omsko žiemos laikas|Vakarų Kazachstano laikas|Indokinijos laikas|Vakarų Indonezijos laikas|Korėjos žiemos laikas|Arabijos žiemos laikas|Rytų Kazachstano laikas|Vakarų Kazachstano laikas|Mianmaro laikas|Arabijos žiemos laikas|\
    Indokinijos laikas|Magadano žiemos laikas|Uzbekistano žiemos laikas|Korėjos žiemos laikas|Kinijos žiemos laikas|Singapūro laikas|Magadano žiemos laikas|Taipėjaus žiemos laikas|Uzbekistano žiemos laikas|Gruzijos žiemos laikas|Irano žiemos laikas|Butano laikas|Japonijos žiemos laikas|Krasnojarsko žiemos laikas|Ulan Batoro žiemos laikas|\
    Laikas: Urumči|Vladivostoko žiemos laikas|Indokinijos laikas|Vladivostoko žiemos laikas|Jakutsko žiemos laikas|Jekaterinburgo žiemos laikas|Armėnijos žiemos laikas|Azorų Salų laikas|Atlanto laikas|Vakarų Europos laikas|Žaliojo Kyšulio žiemos laikas|Vakarų Europos laikas|Vakarų Europos laikas|Grinvičo laikas|Pietų Džordžijos laikas|\
    Grinvičo laikas|Folklandų Salų žiemos laikas|Centrinės Australijos laikas|Rytų Australijos žiemos laikas|Centrinės Australijos laikas|Centrinės Australijos žiemos laikas|Centrinės vakarų Australijos žiemos laikas|Rytų Australijos laikas|Rytų Australijos žiemos laikas|Lordo Hau laikas|Rytų Australijos laikas|\
    Vakarų Australijos žiemos laikas|Rytų Australijos laikas|Vidurio Europos laikas|Vidurio Europos laikas|Samaros žiemos laikas|Rytų Europos laikas|Vidurio Europos laikas|Vidurio Europos laikas|Vidurio Europos laikas|Vidurio Europos laikas|Rytų Europos laikas|Vidurio Europos laikas|Vidurio Europos laikas|Rytų Europos laikas|\
    Vidurio Europos laikas|Laikas: Airija|Vidurio Europos laikas|Laikas: Gernsis|Rytų Europos laikas|Laikas: Meno Sala|Turkijos žiemos laikas|Laikas: Džersis|Rytų Europos žiemos laikas|Rytų Europos laikas|Maskvos žiemos laikas|Vakarų Europos laikas|Vidurio Europos laikas|Laikas: Jungtinė Karalystė|Vidurio Europos laikas|\
    Vidurio Europos laikas|Vidurio Europos laikas|Rytų Europos laikas|Maskvos žiemos laikas|Vidurio Europos laikas|Maskvos žiemos laikas|Vidurio Europos laikas|Vidurio Europos laikas|Vidurio Europos laikas|Vidurio Europos laikas|Rytų Europos laikas|Vidurio Europos laikas|Samaros žiemos laikas|Vidurio Europos laikas|Vidurio Europos laikas|\
    Samaros žiemos laikas|Maskvos žiemos laikas|Vidurio Europos laikas|Rytų Europos laikas|Vidurio Europos laikas|Rytų Europos laikas|Vidurio Europos laikas|Samaros žiemos laikas|Vidurio Europos laikas|Vidurio Europos laikas|Vidurio Europos laikas|Rytų Europos laikas|Maskvos žiemos laikas|Vidurio Europos laikas|Vidurio Europos laikas|\
    Vidurio Europos laikas|Rytų Afrikos laikas|Indijos vandenyno laikas|Kalėdų Salos laikas|Kokosų Salų laikas|Rytų Afrikos laikas|Pietų Prancūzijos ir antarktinis laikas|Seišelių laikas|Maldyvų laikas|Mauricijaus žiemos laikas|Rytų Afrikos laikas|Reunjono laikas|Apijos žiemos laikas|Naujosios Zelandijos laikas|Laikas: Bugenvilis|\
    Čatamo laikas|Velykų Salos laikas|Vanuatu žiemos laikas|Fenikso Salų laikas|Tokelau laikas|Fidžio žiemos laikas|Tuvalu laikas|Galapagų laikas|Gambyro laikas|Saliamono Salų laikas|Čamoro laikas|Havajų–Aleutų žiemos laikas|Laino Salų laikas|Kosrajė laikas|Maršalo Salų laikas|Maršalo Salų laikas|Markizo Salų laikas|Samoa žiemos laikas|\
    Nauru laikas|Niujė laikas|Norfolko Salų laikas|Naujosios Kaledonijos žiemos laikas|Samoa žiemos laikas|Palau laikas|Pitkerno laikas|Ponapės laikas|Papua Naujosios Gvinėjos laikas|Kuko Salų žiemos laikas|Čamoro laikas|Tahičio laikas|Gilberto Salų laikas|Tongos žiemos laikas|Čuko laikas|Veiko Salos laikas|Voliso ir Futūnos laikas");

#[rustfmt::skip]
const LT_NAMES: NamesData = NamesData {
    regions: &LT_NAMES_REGIONS,
    languages: &LT_NAMES_LANGUAGES,
    currencies: &LT_NAMES_CURRENCIES,
    language_dialects: &LT_NAMES_LANGUAGE_DIALECTS,
    locale_pattern: "{0} ({1})",
    utc_name: "pasaulio suderintasis laikas",
    gmt_positive: "GMT+{hour}:{minute}",
    gmt_negative: "GMT−{hour}:{minute}",
    zones: &LT_NAMES_ZONES,
    gmt_zero: "GMT+00:00",
};

#[rustfmt::skip]
const LT_BASE: LocaleData = LocaleData { number: LT_NUMBER, date: LT_DATE, names: LT_NAMES };

#[rustfmt::skip]
pub(super) static LT: LocaleData = LT_BASE;
