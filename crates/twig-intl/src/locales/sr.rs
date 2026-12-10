// Generated from ICU 78.3 (CLDR 48.0); do not edit.

use super::{
    CurrencyNames, CurrencySymbols, DateData, LanguageNames, LocaleData, LocaleNames, MonthNames, Names,
    NamesData, NumberData, RegionNames, WeekdayNames, ZoneNames,
};

#[rustfmt::skip]
static SR_NUMBER_CURRENCY_SYMBOLS: CurrencySymbols = CurrencySymbols::new(&[
    (10u16, "КМ"), (19u16, "R$"), (25u16, "CA$"), (29u16, "CN¥"),
    (43u16, "€"), (46u16, "£"), (54u16, "HK$"), (60u16, "₪"),
    (61u16, "₹"), (67u16, "¥"), (94u16, "MX$"), (139u16, "NT$"),
    (143u16, "US$"), (150u16, "FCFA"), (151u16, "EC$"), (152u16, "Cg."),
    (154u16, "F CFA"), (155u16, "CFPF"),
]);

#[rustfmt::skip]
const SR_NUMBER: NumberData = NumberData {
    decimal: ',',
    grouping: '.',
    minus: "-",
    infinity: "∞",
    nan: "NaN",
    percent_sign: "%",
    min_grouping_digits: 1u8,
    currency_decimal: ',',
    currency_grouping: '.',
    percent_positive: "{number}{percent}",
    percent_negative: "{minus}{number}{percent}",
    currency_positive: "{number} {currency}",
    currency_negative: "{minus}{number} {currency}",
    currency_symbols: &SR_NUMBER_CURRENCY_SYMBOLS,
};

#[rustfmt::skip]
const SR_DATE_MONTHS_FORMAT_WIDE: MonthNames = MonthNames::new([
    "јануар", "фебруар", "март", "април",
    "мај", "јун", "јул", "август",
    "септембар", "октобар", "новембар", "децембар",
]);

#[rustfmt::skip]
const SR_DATE_MONTHS_FORMAT_ABBREVIATED: MonthNames = MonthNames::new([
    "јан", "феб", "мар", "апр",
    "мај", "јун", "јул", "авг",
    "сеп", "окт", "нов", "дец",
]);

#[rustfmt::skip]
const SR_DATE_WEEKDAYS_WIDE: WeekdayNames = WeekdayNames::new([
    "недеља", "понедељак", "уторак", "среда",
    "четвртак", "петак", "субота",
]);

#[rustfmt::skip]
const SR_DATE_WEEKDAYS_ABBREVIATED: WeekdayNames = WeekdayNames::new([
    "нед", "пон", "уто", "сре",
    "чет", "пет", "суб",
]);

#[rustfmt::skip]
const SR_DATE_DATE_PATTERNS: [&str; 4] = ["d'. 'M'. 'yyyy'.'", "d'. 'M'. 'yyyy'.'", "d'. 'MMMM' 'yyyy'.'", "EEEE', 'd'. 'MMMM' 'yyyy'.'"];

#[rustfmt::skip]
const SR_DATE_TIME_PATTERNS: [&str; 4] = ["HH':'mm", "HH':'mm':'ss", "HH':'mm':'ss' 'z", "HH':'mm':'ss' 'zzzz"];

#[rustfmt::skip]
const SR_DATE_DATETIME_PATTERNS: [&str; 4] = ["{date} {time}", "{date} {time}", "{date} {time}", "{date} {time}"];

#[rustfmt::skip]
const SR_DATE: DateData = DateData {
    months_format_wide: SR_DATE_MONTHS_FORMAT_WIDE,
    months_format_abbreviated: SR_DATE_MONTHS_FORMAT_ABBREVIATED,
    months_standalone_wide: SR_DATE_MONTHS_FORMAT_WIDE,
    months_standalone_abbreviated: SR_DATE_MONTHS_FORMAT_ABBREVIATED,
    weekdays_wide: SR_DATE_WEEKDAYS_WIDE,
    weekdays_abbreviated: SR_DATE_WEEKDAYS_ABBREVIATED,
    first_weekday: 1u8,
    am: "AM",
    pm: "PM",
    date_patterns: SR_DATE_DATE_PATTERNS,
    flexible_am: "AM",
    flexible_pm: "PM",
    time_patterns: SR_DATE_TIME_PATTERNS,
    datetime_patterns: SR_DATE_DATETIME_PATTERNS,
};

#[rustfmt::skip]
static SR_NAMES_REGIONS: RegionNames = Names::new("Андора|Уједињени Арапски Емирати|Авганистан|Антигва и Барбуда|Ангвила|Албанија|Јерменија|Ангола|Антарктик|Аргентина|Америчка Самоа|Аустрија|Аустралија|Аруба|Оландска Острва|Азербејџан|Босна и Херцеговина|Барбадос|Бангладеш|Белгија|Буркина Фасо|Бугарска|Бахреин|Бурунди|Бенин|Свети Бартоломеј|Бермуди|Брунеј|Боливија|Карипска Холандија|\
    Бразил|Бахами|Бутан|Острво Буве|Боцвана|Белорусија|Белизе|Канада|Кокосова (Килингова) Острва|Конго - Киншаса|Централноафричка Република|Конго - Бразавил|Швајцарска|Обала Слоноваче (Кот д’Ивоар)|Кукова Острва|Чиле|Камерун|Кина|Колумбија|Костарика|Куба|Зеленортска Острва|Курасао|Божићно Острво|Кипар|Чешка|Немачка|Џибути|Данска|Доминика|\
    Доминиканска Република|Алжир|Еквадор|Естонија|Египат|Западна Сахара|Еритреја|Шпанија|Етиопија|Финска|Фиџи|Фокландска Острва|Микронезија|Фарска Острва|Француска|Габон|Уједињено Краљевство|Гренада|Грузија|Француска Гвајана|Гернзи|Гана|Гибралтар|Гренланд|Гамбија|Гвинеја|Гваделуп|Екваторијална Гвинеја|Грчка|\
    Јужна Џорџија и Јужна Сендвичка Острва|Гватемала|Гуам|Гвинеја-Бисао|Гвајана|САР Хонгконг (Кина)|Острво Херд и Мекдоналдова острва|Хондурас|Хрватска|Хаити|Мађарска|Индонезија|Ирска|Израел|Острво Ман|Индија|Британска територија Индијског океана|Ирак|Иран|Исланд|Италија|Џерзи|Јамајка|Јордан|Јапан|Кенија|Киргистан|Камбоџа|Кирибати|\
    Коморска Острва|Сент Китс и Невис|Северна Кореја|Јужна Кореја|Кувајт|Кајманска Острва|Казахстан|Лаос|Либан|Света Луција|Лихтенштајн|Шри Ланка|Либерија|Лесото|Литванија|Луксембург|Летонија|Либија|Мароко|Монако|Молдавија|Црна Гора|Свети Мартин (Француска)|Мадагаскар|Маршалска Острва|Северна Македонија|Мали|Мијанмар (Бурма)|Монголија|\
    САР Макао (Кина)|Северна Маријанска Острва|Мартиник|Мауританија|Монсерат|Малта|Маурицијус|Малдиви|Малави|Мексико|Малезија|Мозамбик|Намибија|Нова Каледонија|Нигер|Острво Норфок|Нигерија|Никарагва|Холандија|Норвешка|Непал|Науру|Ниуе|Нови Зеланд|Оман|Панама|Перу|Француска Полинезија|Папуа Нова Гвинеја|Филипини|Пакистан|Пољска|\
    Сен Пјер и Микелон|Питкерн|Порторико|Палестинске територије|Португалија|Палау|Парагвај|Катар|Реинион|Румунија|Србија|Русија|Руанда|Саудијска Арабија|Соломонска Острва|Сејшели|Судан|Шведска|Сингапур|Света Јелена|Словенија|Свалбард и Јан Мајен|Словачка|Сијера Леоне|Сан Марино|Сенегал|Сомалија|Суринам|Јужни Судан|Сао Томе и Принципе|\
    Салвадор|Свети Мартин (Холандија)|Сирија|Свазиленд|Острва Туркс и Каикос|Чад|Француске Јужне Територије|Того|Тајланд|Таџикистан|Токелау|Тимор-Лесте (Источни Тимор)|Туркменистан|Тунис|Тонга|Турска|Тринидад и Тобаго|Тувалу|Тајван|Танзанија|Украјина|Уганда|Удаљена острва САД|Сједињене Државе|Уругвај|Узбекистан|Ватикан|\
    Сент Винсент и Гренадини|Венецуела|Британска Девичанска Острва|Америчка Девичанска Острва|Вијетнам|Вануату|Валис и Футуна|Самоа|Јемен|Мајот|Јужноафричка Република|Замбија|Зимбабве");

#[rustfmt::skip]
static SR_NAMES_LANGUAGES: LanguageNames = Names::new("афарски|абхаски|авестански|африканс|акански|амхарски|арагонски|арапски|асамски|аварски|ајмара|азербејџански|башкирски|белоруски|бугарски|боџпури|бислама|бамбара|бенгалски|тибетански|бретонски|босански|каталонски|чеченски|чаморо|корзикански|кри|чешки|црквенословенски|чувашки|велшки|дански|немачки|малдивски|џонга|еве|грчки|енглески|\
    есперанто|шпански|естонски|баскијски|персијски|фула|фински|фиџијски|фарски|француски|западни фризијски|ирски|шкотски гелски|галицијски|гварани|гуџарати|манкс|хауса|хебрејски|хинди|хири моту|хрватски|хаићански|мађарски|јерменски|хереро|интерлингва|индонежански|интерлингве|игбо|сечуански ји|инупик|индонежански|идо|исландски|италијански|\
    инуктитутски|хебрејски|јапански|јидиш|јавански|јавански|грузијски|конго|кикују|квањама|казашки|гренландски|кмерски|канада|корејски|канури|кашмирски|курдски|коми|корнволски|киргиски|латински|луксембуршки|ганда|лимбуршки|лингала|лаоски|литвански|луба-катанга|летонски|малгашки|маршалски|маорски|македонски|малајалам|монголски|румунски|марати|\
    малајски|малтешки|бурмански|науруски|норвешки букмол|северни ндебеле|непалски|ндонга|холандски|норвешки нинорск|норвешки|јужни ндебеле|навахо|њанџа|окситански|оџибве|оромо|одија|осетински|пенџапски|пали|пољски|паштунски|португалски|кечуа|романш|кирунди|румунски|руски|кињаруанда|санскрит|сардински|синди|северни сами|санго|\
    српски (латиница)|синхалешки|словачки|словеначки|самоански|шона|сомалски|албански|српски|свази|сесото|сундски|шведски|свахили|тамилски|телугу|таџички|тајски|тигриња|туркменски|филипински|цвана|тонгански|турски|цонга|татарски|акански|тахићански|ујгурски|украјински|урду|узбечки|венда|вијетнамски|волапик|валонски|волоф|коса|јидиш|јоруба|\
    џуаншки|кинески|зулу");

#[rustfmt::skip]
static SR_NAMES_CURRENCIES: CurrencyNames = Names::new("дирхам УАЕ|авганистански авгани|албански лек|јерменски драм|холандскоантилски гулден|анголска кванза|аргентински пезос|аустралијски долар|арубански флорин|азербејџански манат|босанскохерцеговачка конвертибилна марка|барбадошки долар|бангладешка така|бугарски лев|бахреински динар|бурундски франак|бермудски долар|брунејски долар|\
    боливијски боливијано|бразилски реал|бахамски долар|бутански нгултрум|боцванска пула|белоруска рубља|белиски долар|канадски долар|конгоански франак|швајцарски франак|чилеански пезос|кинески јуан|колумбијски пезос|костарикански колон|кубански конвертибилни пезос|кубански пезос|зеленортски ескудо|чешка круна|џибутски франак|данска круна|\
    доминикански пезос|алжирски динар|египатска фунта|еритрејска накфа|етиопијски бир|евро|фиџијски долар|фолкландска фунта|британска фунта|грузијски лари|гански седи|гибралтарска фунта|гамбијски даласи|гвинејски франак|гватемалски кецал|гвајански долар|хонгконшки долар|хондурашка лемпира|хрватска куна|хаићански гурд|мађарска форинта|\
    индонежанска рупија|израелски нови шекел|индијска рупија|ирачки динар|ирански ријал|исландска круна|јамајчански долар|јордански динар|јапански јен|кенијски шилинг|киргистански сом|камбоџански ријел|коморски франак|севернокорејски вон|јужнокорејски вон|кувајтски динар|кајмански долар|казахстански тенге|лаоски кип|либанска фунта|\
    шриланчанска рупија|либеријски долар|лесотски лоти|либијски динар|марокански дирхам|молдавски леј|малгашки аријари|македонски денар|мјанмарски кјат|монголски тугрик|макаоска патака|мауританска огија|маурицијска рупија|малдивска руфија|малавијска квача|мексички пезос|малезијски рингит|мозамбички метикал|намибијски долар|нигеријска наира|\
    никарагванска кордоба|норвешка круна|непалска рупија|новозеландски долар|омански ријал|панамска балбоа|перуански сол|папуанска кина|филипински пезос|пакистанска рупија|пољски злот|парагвајски гварани|катарски ријал|румунски леј|српски динар|руска рубља|руандски франак|саудијски ријал|соломонски долар|сејшелска рупија|суданска фунта|\
    шведска круна|сингапурски долар|фунта Свете Јелене|сијералеонски леоне|сијералеонски леоне (1964—2022)|сомалијски шилинг|суринамски долар|јужносуданска фунта|саотомска добра|Салвадорски колон|сиријска фунта|свазилендски лилангени|тајландски бат|таџикистански сомон|туркменистански манат|туниски динар|тонганска панга|турска лира|\
    тринидадскотобашки долар|нови тајвански долар|танзанијски шилинг|украјинска гривна|угандски шилинг|амерички долар|уругвајски пезос|узбекистански сом|венецуелански боливар|вијетнамски донг|вануатски вату|самоанска тала|централноафрички франак|источнокарипски долар|карипски гулден|Посебна цртаћа права|западноафрички франак|CFP франак|XSU|\
    јеменски ријал|јужноафрички ранд|замбијска квача|зимбабвеанско злато|Зимбабвеански долар (2009)");

#[rustfmt::skip]
static SR_NAMES_LANGUAGE_DIALECTS: LocaleNames = Names::new("бугарски (Бугарска)|каталонски (Шпанија)|чешки (Чешка)|дански (Данска)|аустријски немачки|швајцарски високи немачки|немачки (Немачка)|грчки (Грчка)|енглески (Велика Британија)|енглески (Сједињене Америчке Државе)|европски шпански|мексички шпански|шпански (Сједињене Државе)|естонски (Естонија)|фински (Финска)|француски (Белгија)|\
    канадски француски|швајцарски француски|француски (Француска)|ирски (Ирска)|хрватски (Хрватска)|мађарски (Мађарска)|исландски (Исланд)|италијански (Швајцарска)|италијански (Италија)|јапански (Јапан)|литвански (Литванија)|летонски (Летонија)|малтешки (Малта)|норвешки букмол (Норвешка)|фламански|холандски (Холандија)|пољски (Пољска)|\
    бразилски португалски|европски португалски|румунски (Румунија)|руски (Русија)|словачки (Словачка)|словеначки (Словенија)|српски (ћирилица, Србија)|српски (латиница)|шведски (Шведска)|турски (Турска)|украјински (Украјина)|кинески (САР Хонгконг [Кина])|поједностављени кинески|кинески (поједностављено кинеско писмо, Кина)|\
    традиционални кинески|кинески (традиционално кинеско писмо, САР Хонгконг [Кина])|кинески (традиционално кинеско писмо, САР Макао [Кина])|кинески (традиционално кинеско писмо, Тајван)|кинески (САР Макао [Кина])|кинески (Тајван)");

#[rustfmt::skip]
static SR_NAMES_ZONES: ZoneNames = Names::new("Средње време по Гриничу|Средње време по Гриничу|Источно-афричко време|Средњеевропско стандардно време|Источно-афричко време|Средње време по Гриничу|Западно-афричко време|Средње време по Гриничу|Средње време по Гриничу|Централно-афричко време|Западно-афричко време|Централно-афричко време|Источноевропско време|Мароко|Средњеевропско време|\
    Средње време по Гриничу|Средње време по Гриничу|Источно-афричко време|Источно-афричко време|Западно-афричко време|Западна Сахара|Средње време по Гриничу|Централно-афричко време|Централно-афричко време|Јужно-афричко време|Централно-афричко време|Источно-афричко време|Централно-афричко време|Централно-афричко време|Западно-афричко време|\
    Западно-афричко време|Западно-афричко време|Средње време по Гриничу|Западно-афричко време|Централно-афричко време|Централно-афричко време|Западно-афричко време|Централно-афричко време|Јужно-афричко време|Јужно-афричко време|Источно-афричко време|Средње време по Гриничу|Источно-афричко време|Западно-афричко време|Западно-афричко време|\
    Средње време по Гриничу|Средње време по Гриничу|Западно-афричко време|Средње време по Гриничу|Источноевропско стандардно време|Средњеевропско стандардно време|Централно-афричко време|Хавајско-алеутско време|Аљаска|Атлантско стандардно време|Атлантско стандардно време|Бразилија, стандардно време|Аргентина, стандардно време|\
    Аргентина, стандардно време|Аргентина, стандардно време|Аргентина, стандардно време|Аргентина, стандардно време|Аргентина, стандардно време|Аргентина, стандардно време|Атлантско стандардно време|Парагвај време|Бразилија, стандардно време|Северноамеричко централно стандардно време|Атлантско стандардно време|Бразилија, стандардно време|\
    Северноамеричко централно стандардно време|Атлантско стандардно време|Амазон, стандардно време|Колумбија, стандардно време|Северноамеричко планинско време|Аргентина, стандардно време|Северноамеричко планинско време|Амазон, стандардно време|Северноамеричко источно стандардно време|Венецуела време|Аргентина, стандардно време|\
    Француска Гвајана време|Северноамеричко источно стандардно време|Северноамеричко централно време|Северноамеричко централно стандардно време|Северноамеричко планинско време|Северноамеричко источно стандардно време|Аргентина, стандардно време|Северноамеричко централно стандардно време|Чиле време|Северноамеричко планинско стандардно време|\
    Амазон, стандардно време|Атлантско стандардно време|Средње време по Гриничу|Јукон|Северноамеричко планинско стандардно време|Северноамеричко планинско време|Северноамеричко источно време|Атлантско стандардно време|Северноамеричко планинско време|Акре стандардно време|Северноамеричко централно стандардно време|\
    Северноамеричко планинско стандардно време|Бразилија, стандардно време|Атлантско време|Западни Гренланд|Атлантско време|Северноамеричко источно време|Атлантско стандардно време|Атлантско стандардно време|Северноамеричко централно стандардно време|Еквадор време|Гвајана време|Атлантско време|Куба|Мексички Пацифик, стандардно време|\
    Северноамеричко централно време|Северноамеричко источно време|Северноамеричко источно време|Северноамеричко централно време|Северноамеричко источно време|Северноамеричко источно време|Северноамеричко источно време|Северноамеричко источно време|Северноамеричко планинско време|Северноамеричко источно време|\
    Северноамеричко источно стандардно време|Аргентина, стандардно време|Аљаска|Северноамеричко источно време|Атлантско стандардно време|Боливија време|Перу, стандардно време|Северноамеричко пацифичко време|Северноамеричко источно време|Атлантско стандардно време|Бразилија, стандардно време|Северноамеричко централно стандардно време|\
    Амазон, стандардно време|Атлантско стандардно време|Атлантско стандардно време|Северноамеричко централно време|Мексички Пацифик, стандардно време|Аргентина, стандардно време|Северноамеричко централно време|Северноамеричко централно стандардно време|Аљаска|Северноамеричко централно стандардно време|Сен Пјер и Микелон|Атлантско време|\
    Северноамеричко централно стандардно време|Уругвај, стандардно време|Атлантско стандардно време|Северноамеричко источно време|Северноамеричко источно време|Аљаска|Фернандо де Нороња, стандардно време|Северноамеричко централно време|Северноамеричко централно време|Северноамеричко централно време|Северноамеричко централно време|\
    Северноамеричко источно стандардно време|Суринам време|Северноамеричко планинско стандардно време|Северноамеричко источно време|Атлантско стандардно време|Амазон, стандардно време|Атлантско стандардно време|Пунта Аренас|Северноамеричко централно време|Бразилија, стандардно време|Северноамеричко централно стандардно време|\
    Северноамеричко централно време|Акре стандардно време|Бразилија, стандардно време|Чиле време|Атлантско стандардно време|Бразилија, стандардно време|Источни Гренланд|Аљаска|Атлантско стандардно време|Њуфаундленд|Атлантско стандардно време|Атлантско стандардно време|Атлантско стандардно време|Атлантско стандардно време|\
    Северноамеричко централно стандардно време|Северноамеричко централно стандардно време|Атлантско време|Северноамеричко пацифичко време|Северноамеричко источно време|Атлантско стандардно време|Северноамеричко пацифичко време|Јукон|Северноамеричко централно време|Аљаска|Аустралијско западно стандардно време|Дејвис време|Димон д’Урвил време|\
    Аустралијско источно време|Мосон време|Нови Зеланд време|Палмер|Ротера време|Шова време|Трол|Восток време|Средњеевропско време|Арабијско стандардно време|Источно-казахстанско време|Јордан|Петропавловско-камчатско стандардно време|Западно-казахстанско време|Западно-казахстанско време|Туркменистан, стандардно време|\
    Западно-казахстанско време|Арабијско стандардно време|Арабијско стандардно време|Азербејџан, стандардно време|Индокина време|Краснојарск, стандардно време|Источноевропско време|Киргистан време|Брунеј Дарусалум време|Индијско стандардно време|Јакутск, стандардно време|Индијско стандардно време|Сирија|Бангладеш, стандардно време|\
    Источни тимор време|Заливско време|Таџикистан време|Источноевропско време|Источноевропско време|Источноевропско време|Хонг Конг, стандардно време|Ховд, стандардно време|Иркуцк, стандардно време|Западно-индонезијско време|Источно-индонезијско време|Израелско време|Авганистан време|Петропавловско-камчатско стандардно време|\
    Пакистан, стандардно време|Непал време|Јакутск, стандардно време|Краснојарск, стандардно време|Малезија време|Малезија време|Арабијско стандардно време|Кинеско стандардно време|Магадан, стандардно време|Централно-индонезијско време|Филипини, стандардно време|Заливско време|Источноевропско време|Краснојарск, стандардно време|\
    Краснојарск, стандардно време|Омск, стандардно време|Западно-казахстанско време|Индокина време|Западно-индонезијско време|Корејско стандардно време|Арабијско стандардно време|Источно-казахстанско време|Западно-казахстанско време|Мијанмар време|Арабијско стандардно време|Индокина време|Магадан, стандардно време|\
    Узбекистан, стандардно време|Корејско стандардно време|Кинеско стандардно време|Сингапур, стандардно време|Магадан, стандардно време|Тајпеј, стандардно време|Узбекистан, стандардно време|Грузија, стандардно време|Иран, стандардно време|Бутан време|Јапанско стандардно време|Краснојарск, стандардно време|Улан Батор, стандардно време|Урумћи|\
    Владивосток, стандардно време|Индокина време|Владивосток, стандардно време|Јакутск, стандардно време|Јекатеринбург, стандардно време|Јерменија, стандардно време|Азори време|Атлантско време|Западноевропско време|Зеленортска Острва, стандардно време|Западноевропско време|Западноевропско време|Средње време по Гриничу|Јужна Џорџија време|\
    Средње време по Гриничу|Фолкландска Острва, стандардно време|Аустралијско централно време|Аустралијско источно стандардно време|Аустралијско централно време|Аустралијско централно стандардно време|Аустралијско централно западно стандардно време|Аустралијско источно време|Аустралијско источно стандардно време|Лорд Хов време|\
    Аустралијско источно време|Аустралијско западно стандардно време|Аустралијско источно време|Средњеевропско време|Средњеевропско време|Самара стандардно време|Источноевропско време|Средњеевропско време|Средњеевропско време|Средњеевропско време|Средњеевропско време|Источноевропско време|Средњеевропско време|Средњеевропско време|\
    Источноевропско време|Средњеевропско време|Ирска|Средњеевропско време|Гернзи|Источноевропско време|Острво Ман|Турска стандардно време|Џерзи|Источноевропско стандардно време|Источноевропско време|Москва, стандардно време|Западноевропско време|Средњеевропско време|Уједињено Краљевство|Средњеевропско време|Средњеевропско време|\
    Средњеевропско време|Источноевропско време|Москва, стандардно време|Средњеевропско време|Москва, стандардно време|Средњеевропско време|Средњеевропско време|Средњеевропско време|Средњеевропско време|Источноевропско време|Средњеевропско време|Самара стандардно време|Средњеевропско време|Средњеевропско време|Самара стандардно време|\
    Москва, стандардно време|Средњеевропско време|Источноевропско време|Средњеевропско време|Источноевропско време|Средњеевропско време|Самара стандардно време|Средњеевропско време|Средњеевропско време|Средњеевропско време|Источноевропско време|Москва, стандардно време|Средњеевропско време|Средњеевропско време|Средњеевропско време|\
    Источно-афричко време|Индијско океанско време|Божићно острво време|Кокос (Келинг) Острва време|Источно-афричко време|Француско јужно и антарктичко време|Сејшели време|Малдиви време|Маурицијус, стандардно време|Источно-афричко време|Реинион време|Апија, стандардно време|Нови Зеланд време|Буганвил|Чатам време|Ускршња острва време|\
    Вануату, стандардно време|Феникс острва време|Токелау време|Фиџи, стандардно време|Тувалу време|Галапагос време|Гамбије време|Соломонска Острва време|Чаморо време|Хавајско-алеутско стандардно време|Острва Лајн време|Кошре време|Маршалска Острва време|Маршалска Острва време|Маркиз време|Самоа, стандардно време|Науру време|Ниуе време|\
    Норфолк Острво време|Нова Каледонија, стандардно време|Самоа, стандардно време|Палау време|Питкерн време|Понпеј време|Папуа Нова Гвинеја време|Кукова острва, стандардно време|Чаморо време|Тахити време|Гилберт острва време|Тонга, стандардно време|Чуук време|Вејк острво време|Валис и Футуна Острва време");

#[rustfmt::skip]
const SR_NAMES: NamesData = NamesData {
    regions: &SR_NAMES_REGIONS,
    languages: &SR_NAMES_LANGUAGES,
    currencies: &SR_NAMES_CURRENCIES,
    language_dialects: &SR_NAMES_LANGUAGE_DIALECTS,
    locale_pattern: "{0} ({1})",
    utc_name: "Координисано универзално време",
    gmt_positive: "GMT+{hour}:{minute}",
    gmt_negative: "GMT-{hour}:{minute}",
    zones: &SR_NAMES_ZONES,
    gmt_zero: "GMT+00:00",
};

#[rustfmt::skip]
const SR_BASE: LocaleData = LocaleData { number: SR_NUMBER, date: SR_DATE, names: SR_NAMES };

#[rustfmt::skip]
pub(super) static SR: LocaleData = SR_BASE;

#[rustfmt::skip]
static SR_NUMBER_CURRENCY_SYMBOLS_1: CurrencySymbols = CurrencySymbols::new(&[
    (10u16, "KM"), (19u16, "R$"), (25u16, "CA$"), (29u16, "CN¥"),
    (43u16, "€"), (46u16, "£"), (54u16, "HK$"), (60u16, "₪"),
    (61u16, "₹"), (67u16, "¥"), (94u16, "MX$"), (139u16, "NT$"),
    (143u16, "US$"), (150u16, "FCFA"), (151u16, "EC$"), (152u16, "Cg."),
    (154u16, "F CFA"), (155u16, "CFPF"),
]);

#[rustfmt::skip]
const SR_SR_LATN_NUMBER: NumberData = NumberData {
    currency_symbols: &SR_NUMBER_CURRENCY_SYMBOLS_1,
    ..SR_NUMBER
};

#[rustfmt::skip]
const SR_DATE_MONTHS_FORMAT_WIDE_1: MonthNames = MonthNames::new([
    "januar", "februar", "mart", "april",
    "maj", "jun", "jul", "avgust",
    "septembar", "oktobar", "novembar", "decembar",
]);

#[rustfmt::skip]
const SR_DATE_MONTHS_FORMAT_ABBREVIATED_1: MonthNames = MonthNames::new([
    "jan", "feb", "mar", "apr",
    "maj", "jun", "jul", "avg",
    "sep", "okt", "nov", "dec",
]);

#[rustfmt::skip]
const SR_DATE_WEEKDAYS_WIDE_1: WeekdayNames = WeekdayNames::new([
    "nedelja", "ponedeljak", "utorak", "sreda",
    "četvrtak", "petak", "subota",
]);

#[rustfmt::skip]
const SR_DATE_WEEKDAYS_ABBREVIATED_1: WeekdayNames = WeekdayNames::new([
    "ned", "pon", "uto", "sre",
    "čet", "pet", "sub",
]);

#[rustfmt::skip]
const SR_SR_LATN_DATE: DateData = DateData {
    months_format_wide: SR_DATE_MONTHS_FORMAT_WIDE_1,
    months_format_abbreviated: SR_DATE_MONTHS_FORMAT_ABBREVIATED_1,
    months_standalone_wide: SR_DATE_MONTHS_FORMAT_WIDE_1,
    months_standalone_abbreviated: SR_DATE_MONTHS_FORMAT_ABBREVIATED_1,
    weekdays_wide: SR_DATE_WEEKDAYS_WIDE_1,
    weekdays_abbreviated: SR_DATE_WEEKDAYS_ABBREVIATED_1,
    ..SR_DATE
};

#[rustfmt::skip]
static SR_NAMES_REGIONS_1: RegionNames = Names::new("Andora|Ujedinjeni Arapski Emirati|Avganistan|Antigva i Barbuda|Angvila|Albanija|Jermenija|Angola|Antarktik|Argentina|Američka Samoa|Austrija|Australija|Aruba|Olandska Ostrva|Azerbejdžan|Bosna i Hercegovina|Barbados|Bangladeš|Belgija|Burkina Faso|Bugarska|Bahrein|Burundi|Benin|Sveti Bartolomej|Bermudi|Brunej|Bolivija|Karipska Holandija|\
    Brazil|Bahami|Butan|Ostrvo Buve|Bocvana|Belorusija|Belize|Kanada|Kokosova (Kilingova) Ostrva|Kongo - Kinšasa|Centralnoafrička Republika|Kongo - Brazavil|Švajcarska|Obala Slonovače (Kot d’Ivoar)|Kukova Ostrva|Čile|Kamerun|Kina|Kolumbija|Kostarika|Kuba|Zelenortska Ostrva|Kurasao|Božićno Ostrvo|Kipar|Češka|Nemačka|Džibuti|Danska|Dominika|\
    Dominikanska Republika|Alžir|Ekvador|Estonija|Egipat|Zapadna Sahara|Eritreja|Španija|Etiopija|Finska|Fidži|Foklandska Ostrva|Mikronezija|Farska Ostrva|Francuska|Gabon|Ujedinjeno Kraljevstvo|Grenada|Gruzija|Francuska Gvajana|Gernzi|Gana|Gibraltar|Grenland|Gambija|Gvineja|Gvadelup|Ekvatorijalna Gvineja|Grčka|\
    Južna Džordžija i Južna Sendvička Ostrva|Gvatemala|Guam|Gvineja-Bisao|Gvajana|SAR Hongkong (Kina)|Ostrvo Herd i Mekdonaldova ostrva|Honduras|Hrvatska|Haiti|Mađarska|Indonezija|Irska|Izrael|Ostrvo Man|Indija|Britanska teritorija Indijskog okeana|Irak|Iran|Island|Italija|Džerzi|Jamajka|Jordan|Japan|Kenija|Kirgistan|Kambodža|Kiribati|\
    Komorska Ostrva|Sent Kits i Nevis|Severna Koreja|Južna Koreja|Kuvajt|Kajmanska Ostrva|Kazahstan|Laos|Liban|Sveta Lucija|Lihtenštajn|Šri Lanka|Liberija|Lesoto|Litvanija|Luksemburg|Letonija|Libija|Maroko|Monako|Moldavija|Crna Gora|Sveti Martin (Francuska)|Madagaskar|Maršalska Ostrva|Severna Makedonija|Mali|Mijanmar (Burma)|Mongolija|\
    SAR Makao (Kina)|Severna Marijanska Ostrva|Martinik|Mauritanija|Monserat|Malta|Mauricijus|Maldivi|Malavi|Meksiko|Malezija|Mozambik|Namibija|Nova Kaledonija|Niger|Ostrvo Norfok|Nigerija|Nikaragva|Holandija|Norveška|Nepal|Nauru|Niue|Novi Zeland|Oman|Panama|Peru|Francuska Polinezija|Papua Nova Gvineja|Filipini|Pakistan|Poljska|\
    Sen Pjer i Mikelon|Pitkern|Portoriko|Palestinske teritorije|Portugalija|Palau|Paragvaj|Katar|Reinion|Rumunija|Srbija|Rusija|Ruanda|Saudijska Arabija|Solomonska Ostrva|Sejšeli|Sudan|Švedska|Singapur|Sveta Jelena|Slovenija|Svalbard i Jan Majen|Slovačka|Sijera Leone|San Marino|Senegal|Somalija|Surinam|Južni Sudan|Sao Tome i Principe|\
    Salvador|Sveti Martin (Holandija)|Sirija|Svazilend|Ostrva Turks i Kaikos|Čad|Francuske Južne Teritorije|Togo|Tajland|Tadžikistan|Tokelau|Timor-Leste (Istočni Timor)|Turkmenistan|Tunis|Tonga|Turska|Trinidad i Tobago|Tuvalu|Tajvan|Tanzanija|Ukrajina|Uganda|Udaljena ostrva SAD|Sjedinjene Države|Urugvaj|Uzbekistan|Vatikan|\
    Sent Vinsent i Grenadini|Venecuela|Britanska Devičanska Ostrva|Američka Devičanska Ostrva|Vijetnam|Vanuatu|Valis i Futuna|Samoa|Jemen|Majot|Južnoafrička Republika|Zambija|Zimbabve");

#[rustfmt::skip]
static SR_NAMES_LANGUAGES_1: LanguageNames = Names::new("afarski|abhaski|avestanski|afrikans|akanski|amharski|aragonski|arapski|asamski|avarski|ajmara|azerbejdžanski|baškirski|beloruski|bugarski|bodžpuri|bislama|bambara|bengalski|tibetanski|bretonski|bosanski|katalonski|čečenski|čamoro|korzikanski|kri|češki|crkvenoslovenski|čuvaški|velški|danski|nemački|maldivski|džonga|eve|grčki|engleski|\
    esperanto|španski|estonski|baskijski|persijski|fula|finski|fidžijski|farski|francuski|zapadni frizijski|irski|škotski gelski|galicijski|gvarani|gudžarati|manks|hausa|hebrejski|hindi|hiri motu|hrvatski|haićanski|mađarski|jermenski|herero|interlingva|indonežanski|interlingve|igbo|sečuanski ji|inupik|indonežanski|ido|islandski|italijanski|\
    inuktitutski|hebrejski|japanski|jidiš|javanski|javanski|gruzijski|kongo|kikuju|kvanjama|kazaški|grenlandski|kmerski|kanada|korejski|kanuri|kašmirski|kurdski|komi|kornvolski|kirgiski|latinski|luksemburški|ganda|limburški|lingala|laoski|litvanski|luba-katanga|letonski|malgaški|maršalski|maorski|makedonski|malajalam|mongolski|rumunski|\
    marati|malajski|malteški|burmanski|nauruski|norveški bukmol|severni ndebele|nepalski|ndonga|holandski|norveški ninorsk|norveški|južni ndebele|navaho|njandža|oksitanski|odžibve|oromo|odija|osetinski|pendžapski|pali|poljski|paštunski|portugalski|kečua|romanš|kirundi|rumunski|ruski|kinjaruanda|sanskrit|sardinski|sindi|severni sami|sango|\
    srpski (latinica)|sinhaleški|slovački|slovenački|samoanski|šona|somalski|albanski|srpski|svazi|sesoto|sundski|švedski|svahili|tamilski|telugu|tadžički|tajski|tigrinja|turkmenski|filipinski|cvana|tonganski|turski|conga|tatarski|akanski|tahićanski|ujgurski|ukrajinski|urdu|uzbečki|venda|vijetnamski|volapik|valonski|volof|kosa|jidiš|joruba|\
    džuanški|kineski|zulu");

#[rustfmt::skip]
static SR_NAMES_CURRENCIES_1: CurrencyNames = Names::new("dirham UAE|avganistanski avgani|albanski lek|jermenski dram|holandskoantilski gulden|angolska kvanza|argentinski pezos|australijski dolar|arubanski florin|azerbejdžanski manat|bosanskohercegovačka konvertibilna marka|barbadoški dolar|bangladeška taka|bugarski lev|bahreinski dinar|burundski franak|bermudski dolar|brunejski dolar|\
    bolivijski bolivijano|brazilski real|bahamski dolar|butanski ngultrum|bocvanska pula|beloruska rublja|beliski dolar|kanadski dolar|kongoanski franak|švajcarski franak|čileanski pezos|kineski juan|kolumbijski pezos|kostarikanski kolon|kubanski konvertibilni pezos|kubanski pezos|zelenortski eskudo|češka kruna|džibutski franak|danska kruna|\
    dominikanski pezos|alžirski dinar|egipatska funta|eritrejska nakfa|etiopijski bir|evro|fidžijski dolar|folklandska funta|britanska funta|gruzijski lari|ganski sedi|gibraltarska funta|gambijski dalasi|gvinejski franak|gvatemalski kecal|gvajanski dolar|hongkonški dolar|honduraška lempira|hrvatska kuna|haićanski gurd|mađarska forinta|\
    indonežanska rupija|izraelski novi šekel|indijska rupija|irački dinar|iranski rijal|islandska kruna|jamajčanski dolar|jordanski dinar|japanski jen|kenijski šiling|kirgistanski som|kambodžanski rijel|komorski franak|severnokorejski von|južnokorejski von|kuvajtski dinar|kajmanski dolar|kazahstanski tenge|laoski kip|libanska funta|\
    šrilančanska rupija|liberijski dolar|lesotski loti|libijski dinar|marokanski dirham|moldavski lej|malgaški arijari|makedonski denar|mjanmarski kjat|mongolski tugrik|makaoska pataka|mauritanska ogija|mauricijska rupija|maldivska rufija|malavijska kvača|meksički pezos|malezijski ringit|mozambički metikal|namibijski dolar|nigerijska naira|\
    nikaragvanska kordoba|norveška kruna|nepalska rupija|novozelandski dolar|omanski rijal|panamska balboa|peruanski sol|papuanska kina|filipinski pezos|pakistanska rupija|poljski zlot|paragvajski gvarani|katarski rijal|rumunski lej|srpski dinar|ruska rublja|ruandski franak|saudijski rijal|solomonski dolar|sejšelska rupija|sudanska funta|\
    švedska kruna|singapurski dolar|funta Svete Jelene|sijeraleonski leone|sijeraleonski leone (1964—2022)|somalijski šiling|surinamski dolar|južnosudanska funta|saotomska dobra|Salvadorski kolon|sirijska funta|svazilendski lilangeni|tajlandski bat|tadžikistanski somon|turkmenistanski manat|tuniski dinar|tonganska panga|turska lira|\
    trinidadskotobaški dolar|novi tajvanski dolar|tanzanijski šiling|ukrajinska grivna|ugandski šiling|američki dolar|urugvajski pezos|uzbekistanski som|venecuelanski bolivar|vijetnamski dong|vanuatski vatu|samoanska tala|centralnoafrički franak|istočnokaripski dolar|karipski gulden|Posebna crtaća prava|zapadnoafrički franak|CFP franak|XSU|\
    jemenski rijal|južnoafrički rand|zambijska kvača|zimbabveansko zlato|Zimbabveanski dolar (2009)");

#[rustfmt::skip]
static SR_NAMES_LANGUAGE_DIALECTS_1: LocaleNames = Names::new("bugarski (Bugarska)|katalonski (Španija)|češki (Češka)|danski (Danska)|austrijski nemački|švajcarski visoki nemački|nemački (Nemačka)|grčki (Grčka)|engleski (Velika Britanija)|engleski (Sjedinjene Američke Države)|evropski španski|meksički španski|španski (Sjedinjene Države)|estonski (Estonija)|finski (Finska)|francuski (Belgija)|\
    kanadski francuski|švajcarski francuski|francuski (Francuska)|irski (Irska)|hrvatski (Hrvatska)|mađarski (Mađarska)|islandski (Island)|italijanski (Švajcarska)|italijanski (Italija)|japanski (Japan)|litvanski (Litvanija)|letonski (Letonija)|malteški (Malta)|norveški bukmol (Norveška)|flamanski|holandski (Holandija)|poljski (Poljska)|\
    brazilski portugalski|evropski portugalski|rumunski (Rumunija)|ruski (Rusija)|slovački (Slovačka)|slovenački (Slovenija)|srpski (ćirilica, Srbija)|srpski (latinica)|švedski (Švedska)|turski (Turska)|ukrajinski (Ukrajina)|kineski (SAR Hongkong [Kina])|pojednostavljeni kineski|kineski (pojednostavljeno kinesko pismo, Kina)|\
    tradicionalni kineski|kineski (tradicionalno kinesko pismo, SAR Hongkong [Kina])|kineski (tradicionalno kinesko pismo, SAR Makao [Kina])|kineski (tradicionalno kinesko pismo, Tajvan)|kineski (SAR Makao [Kina])|kineski (Tajvan)");

#[rustfmt::skip]
static SR_NAMES_ZONES_1: ZoneNames = Names::new("Srednje vreme po Griniču|Srednje vreme po Griniču|Istočno-afričko vreme|Srednjeevropsko standardno vreme|Istočno-afričko vreme|Srednje vreme po Griniču|Zapadno-afričko vreme|Srednje vreme po Griniču|Srednje vreme po Griniču|Centralno-afričko vreme|Zapadno-afričko vreme|Centralno-afričko vreme|Istočnoevropsko vreme|Maroko|\
    Srednjeevropsko vreme|Srednje vreme po Griniču|Srednje vreme po Griniču|Istočno-afričko vreme|Istočno-afričko vreme|Zapadno-afričko vreme|Zapadna Sahara|Srednje vreme po Griniču|Centralno-afričko vreme|Centralno-afričko vreme|Južno-afričko vreme|Centralno-afričko vreme|Istočno-afričko vreme|Centralno-afričko vreme|Centralno-afričko vreme|\
    Zapadno-afričko vreme|Zapadno-afričko vreme|Zapadno-afričko vreme|Srednje vreme po Griniču|Zapadno-afričko vreme|Centralno-afričko vreme|Centralno-afričko vreme|Zapadno-afričko vreme|Centralno-afričko vreme|Južno-afričko vreme|Južno-afričko vreme|Istočno-afričko vreme|Srednje vreme po Griniču|Istočno-afričko vreme|Zapadno-afričko vreme|\
    Zapadno-afričko vreme|Srednje vreme po Griniču|Srednje vreme po Griniču|Zapadno-afričko vreme|Srednje vreme po Griniču|Istočnoevropsko standardno vreme|Srednjeevropsko standardno vreme|Centralno-afričko vreme|Havajsko-aleutsko vreme|Aljaska|Atlantsko standardno vreme|Atlantsko standardno vreme|Brazilija, standardno vreme|\
    Argentina, standardno vreme|Argentina, standardno vreme|Argentina, standardno vreme|Argentina, standardno vreme|Argentina, standardno vreme|Argentina, standardno vreme|Argentina, standardno vreme|Atlantsko standardno vreme|Paragvaj vreme|Brazilija, standardno vreme|Severnoameričko centralno standardno vreme|Atlantsko standardno vreme|\
    Brazilija, standardno vreme|Severnoameričko centralno standardno vreme|Atlantsko standardno vreme|Amazon, standardno vreme|Kolumbija, standardno vreme|Severnoameričko planinsko vreme|Argentina, standardno vreme|Severnoameričko planinsko vreme|Amazon, standardno vreme|Severnoameričko istočno standardno vreme|Venecuela vreme|\
    Argentina, standardno vreme|Francuska Gvajana vreme|Severnoameričko istočno standardno vreme|Severnoameričko centralno vreme|Severnoameričko centralno standardno vreme|Severnoameričko planinsko vreme|Severnoameričko istočno standardno vreme|Argentina, standardno vreme|Severnoameričko centralno standardno vreme|Čile vreme|\
    Severnoameričko planinsko standardno vreme|Amazon, standardno vreme|Atlantsko standardno vreme|Srednje vreme po Griniču|Jukon|Severnoameričko planinsko standardno vreme|Severnoameričko planinsko vreme|Severnoameričko istočno vreme|Atlantsko standardno vreme|Severnoameričko planinsko vreme|Akre standardno vreme|\
    Severnoameričko centralno standardno vreme|Severnoameričko planinsko standardno vreme|Brazilija, standardno vreme|Atlantsko vreme|Zapadni Grenland|Atlantsko vreme|Severnoameričko istočno vreme|Atlantsko standardno vreme|Atlantsko standardno vreme|Severnoameričko centralno standardno vreme|Ekvador vreme|Gvajana vreme|Atlantsko vreme|Kuba|\
    Meksički Pacifik, standardno vreme|Severnoameričko centralno vreme|Severnoameričko istočno vreme|Severnoameričko istočno vreme|Severnoameričko centralno vreme|Severnoameričko istočno vreme|Severnoameričko istočno vreme|Severnoameričko istočno vreme|Severnoameričko istočno vreme|Severnoameričko planinsko vreme|\
    Severnoameričko istočno vreme|Severnoameričko istočno standardno vreme|Argentina, standardno vreme|Aljaska|Severnoameričko istočno vreme|Atlantsko standardno vreme|Bolivija vreme|Peru, standardno vreme|Severnoameričko pacifičko vreme|Severnoameričko istočno vreme|Atlantsko standardno vreme|Brazilija, standardno vreme|\
    Severnoameričko centralno standardno vreme|Amazon, standardno vreme|Atlantsko standardno vreme|Atlantsko standardno vreme|Severnoameričko centralno vreme|Meksički Pacifik, standardno vreme|Argentina, standardno vreme|Severnoameričko centralno vreme|Severnoameričko centralno standardno vreme|Aljaska|\
    Severnoameričko centralno standardno vreme|Sen Pjer i Mikelon|Atlantsko vreme|Severnoameričko centralno standardno vreme|Urugvaj, standardno vreme|Atlantsko standardno vreme|Severnoameričko istočno vreme|Severnoameričko istočno vreme|Aljaska|Fernando de Noronja, standardno vreme|Severnoameričko centralno vreme|\
    Severnoameričko centralno vreme|Severnoameričko centralno vreme|Severnoameričko centralno vreme|Severnoameričko istočno standardno vreme|Surinam vreme|Severnoameričko planinsko standardno vreme|Severnoameričko istočno vreme|Atlantsko standardno vreme|Amazon, standardno vreme|Atlantsko standardno vreme|Punta Arenas|\
    Severnoameričko centralno vreme|Brazilija, standardno vreme|Severnoameričko centralno standardno vreme|Severnoameričko centralno vreme|Akre standardno vreme|Brazilija, standardno vreme|Čile vreme|Atlantsko standardno vreme|Brazilija, standardno vreme|Istočni Grenland|Aljaska|Atlantsko standardno vreme|Njufaundlend|\
    Atlantsko standardno vreme|Atlantsko standardno vreme|Atlantsko standardno vreme|Atlantsko standardno vreme|Severnoameričko centralno standardno vreme|Severnoameričko centralno standardno vreme|Atlantsko vreme|Severnoameričko pacifičko vreme|Severnoameričko istočno vreme|Atlantsko standardno vreme|Severnoameričko pacifičko vreme|Jukon|\
    Severnoameričko centralno vreme|Aljaska|Australijsko zapadno standardno vreme|Dejvis vreme|Dimon d’Urvil vreme|Australijsko istočno vreme|Moson vreme|Novi Zeland vreme|Palmer|Rotera vreme|Šova vreme|Trol|Vostok vreme|Srednjeevropsko vreme|Arabijsko standardno vreme|Istočno-kazahstansko vreme|Jordan|\
    Petropavlovsko-kamčatsko standardno vreme|Zapadno-kazahstansko vreme|Zapadno-kazahstansko vreme|Turkmenistan, standardno vreme|Zapadno-kazahstansko vreme|Arabijsko standardno vreme|Arabijsko standardno vreme|Azerbejdžan, standardno vreme|Indokina vreme|Krasnojarsk, standardno vreme|Istočnoevropsko vreme|Kirgistan vreme|\
    Brunej Darusalum vreme|Indijsko standardno vreme|Jakutsk, standardno vreme|Indijsko standardno vreme|Sirija|Bangladeš, standardno vreme|Istočni timor vreme|Zalivsko vreme|Tadžikistan vreme|Istočnoevropsko vreme|Istočnoevropsko vreme|Istočnoevropsko vreme|Hong Kong, standardno vreme|Hovd, standardno vreme|Irkuck, standardno vreme|\
    Zapadno-indonezijsko vreme|Istočno-indonezijsko vreme|Izraelsko vreme|Avganistan vreme|Petropavlovsko-kamčatsko standardno vreme|Pakistan, standardno vreme|Nepal vreme|Jakutsk, standardno vreme|Krasnojarsk, standardno vreme|Malezija vreme|Malezija vreme|Arabijsko standardno vreme|Kinesko standardno vreme|Magadan, standardno vreme|\
    Centralno-indonezijsko vreme|Filipini, standardno vreme|Zalivsko vreme|Istočnoevropsko vreme|Krasnojarsk, standardno vreme|Krasnojarsk, standardno vreme|Omsk, standardno vreme|Zapadno-kazahstansko vreme|Indokina vreme|Zapadno-indonezijsko vreme|Korejsko standardno vreme|Arabijsko standardno vreme|Istočno-kazahstansko vreme|\
    Zapadno-kazahstansko vreme|Mijanmar vreme|Arabijsko standardno vreme|Indokina vreme|Magadan, standardno vreme|Uzbekistan, standardno vreme|Korejsko standardno vreme|Kinesko standardno vreme|Singapur, standardno vreme|Magadan, standardno vreme|Tajpej, standardno vreme|Uzbekistan, standardno vreme|Gruzija, standardno vreme|\
    Iran, standardno vreme|Butan vreme|Japansko standardno vreme|Krasnojarsk, standardno vreme|Ulan Bator, standardno vreme|Urumći|Vladivostok, standardno vreme|Indokina vreme|Vladivostok, standardno vreme|Jakutsk, standardno vreme|Jekaterinburg, standardno vreme|Jermenija, standardno vreme|Azori vreme|Atlantsko vreme|Zapadnoevropsko vreme|\
    Zelenortska Ostrva, standardno vreme|Zapadnoevropsko vreme|Zapadnoevropsko vreme|Srednje vreme po Griniču|Južna Džordžija vreme|Srednje vreme po Griniču|Folklandska Ostrva, standardno vreme|Australijsko centralno vreme|Australijsko istočno standardno vreme|Australijsko centralno vreme|Australijsko centralno standardno vreme|\
    Australijsko centralno zapadno standardno vreme|Australijsko istočno vreme|Australijsko istočno standardno vreme|Lord Hov vreme|Australijsko istočno vreme|Australijsko zapadno standardno vreme|Australijsko istočno vreme|Srednjeevropsko vreme|Srednjeevropsko vreme|Samara standardno vreme|Istočnoevropsko vreme|Srednjeevropsko vreme|\
    Srednjeevropsko vreme|Srednjeevropsko vreme|Srednjeevropsko vreme|Istočnoevropsko vreme|Srednjeevropsko vreme|Srednjeevropsko vreme|Istočnoevropsko vreme|Srednjeevropsko vreme|Irska|Srednjeevropsko vreme|Gernzi|Istočnoevropsko vreme|Ostrvo Man|Turska standardno vreme|Džerzi|Istočnoevropsko standardno vreme|Istočnoevropsko vreme|\
    Moskva, standardno vreme|Zapadnoevropsko vreme|Srednjeevropsko vreme|Ujedinjeno Kraljevstvo|Srednjeevropsko vreme|Srednjeevropsko vreme|Srednjeevropsko vreme|Istočnoevropsko vreme|Moskva, standardno vreme|Srednjeevropsko vreme|Moskva, standardno vreme|Srednjeevropsko vreme|Srednjeevropsko vreme|Srednjeevropsko vreme|Srednjeevropsko vreme|\
    Istočnoevropsko vreme|Srednjeevropsko vreme|Samara standardno vreme|Srednjeevropsko vreme|Srednjeevropsko vreme|Samara standardno vreme|Moskva, standardno vreme|Srednjeevropsko vreme|Istočnoevropsko vreme|Srednjeevropsko vreme|Istočnoevropsko vreme|Srednjeevropsko vreme|Samara standardno vreme|Srednjeevropsko vreme|Srednjeevropsko vreme|\
    Srednjeevropsko vreme|Istočnoevropsko vreme|Moskva, standardno vreme|Srednjeevropsko vreme|Srednjeevropsko vreme|Srednjeevropsko vreme|Istočno-afričko vreme|Indijsko okeansko vreme|Božićno ostrvo vreme|Kokos (Keling) Ostrva vreme|Istočno-afričko vreme|Francusko južno i antarktičko vreme|Sejšeli vreme|Maldivi vreme|\
    Mauricijus, standardno vreme|Istočno-afričko vreme|Reinion vreme|Apija, standardno vreme|Novi Zeland vreme|Buganvil|Čatam vreme|Uskršnja ostrva vreme|Vanuatu, standardno vreme|Feniks ostrva vreme|Tokelau vreme|Fidži, standardno vreme|Tuvalu vreme|Galapagos vreme|Gambije vreme|Solomonska Ostrva vreme|Čamoro vreme|\
    Havajsko-aleutsko standardno vreme|Ostrva Lajn vreme|Košre vreme|Maršalska Ostrva vreme|Maršalska Ostrva vreme|Markiz vreme|Samoa, standardno vreme|Nauru vreme|Niue vreme|Norfolk Ostrvo vreme|Nova Kaledonija, standardno vreme|Samoa, standardno vreme|Palau vreme|Pitkern vreme|Ponpej vreme|Papua Nova Gvineja vreme|\
    Kukova ostrva, standardno vreme|Čamoro vreme|Tahiti vreme|Gilbert ostrva vreme|Tonga, standardno vreme|Čuuk vreme|Vejk ostrvo vreme|Valis i Futuna Ostrva vreme");

#[rustfmt::skip]
const SR_SR_LATN_NAMES: NamesData = NamesData {
    regions: &SR_NAMES_REGIONS_1,
    languages: &SR_NAMES_LANGUAGES_1,
    currencies: &SR_NAMES_CURRENCIES_1,
    language_dialects: &SR_NAMES_LANGUAGE_DIALECTS_1,
    utc_name: "Koordinisano univerzalno vreme",
    zones: &SR_NAMES_ZONES_1,
    ..SR_NAMES
};

#[rustfmt::skip]
pub(super) static SR_LATN: LocaleData = LocaleData { number: SR_SR_LATN_NUMBER, date: SR_SR_LATN_DATE, names: SR_SR_LATN_NAMES };
