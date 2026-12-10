// Generated from ICU 78.3 (CLDR 48.0); do not edit.

use super::{
    CurrencyNames, CurrencySymbols, DateData, LanguageNames, LocaleData, LocaleNames, MonthNames, Names,
    NamesData, NumberData, RegionNames, WeekdayNames, ZoneNames,
};

#[rustfmt::skip]
static PL_NUMBER_CURRENCY_SYMBOLS: CurrencySymbols = CurrencySymbols::new(&[
    (19u16, "R$"), (43u16, "€"), (109u16, "zł"), (150u16, "FCFA"),
    (151u16, "EC$"), (154u16, "F CFA"), (155u16, "CFPF"),
]);

#[rustfmt::skip]
const PL_NUMBER: NumberData = NumberData {
    decimal: ',',
    grouping: ' ',
    minus: "-",
    infinity: "∞",
    nan: "NaN",
    percent_sign: "%",
    min_grouping_digits: 2u8,
    currency_decimal: ',',
    currency_grouping: ' ',
    percent_positive: "{number}{percent}",
    percent_negative: "{minus}{number}{percent}",
    currency_positive: "{number} {currency}",
    currency_negative: "{minus}{number} {currency}",
    currency_symbols: &PL_NUMBER_CURRENCY_SYMBOLS,
};

#[rustfmt::skip]
const PL_DATE_MONTHS_FORMAT_WIDE: MonthNames = MonthNames::new([
    "stycznia", "lutego", "marca", "kwietnia",
    "maja", "czerwca", "lipca", "sierpnia",
    "września", "października", "listopada", "grudnia",
]);

#[rustfmt::skip]
const PL_DATE_MONTHS_FORMAT_ABBREVIATED: MonthNames = MonthNames::new([
    "sty", "lut", "mar", "kwi",
    "maj", "cze", "lip", "sie",
    "wrz", "paź", "lis", "gru",
]);

#[rustfmt::skip]
const PL_DATE_MONTHS_STANDALONE_WIDE: MonthNames = MonthNames::new([
    "styczeń", "luty", "marzec", "kwiecień",
    "maj", "czerwiec", "lipiec", "sierpień",
    "wrzesień", "październik", "listopad", "grudzień",
]);

#[rustfmt::skip]
const PL_DATE_WEEKDAYS_WIDE: WeekdayNames = WeekdayNames::new([
    "niedziela", "poniedziałek", "wtorek", "środa",
    "czwartek", "piątek", "sobota",
]);

#[rustfmt::skip]
const PL_DATE_WEEKDAYS_ABBREVIATED: WeekdayNames = WeekdayNames::new([
    "niedz.", "pon.", "wt.", "śr.",
    "czw.", "pt.", "sob.",
]);

#[rustfmt::skip]
const PL_DATE_DATE_PATTERNS: [&str; 4] = ["d'.'MM'.'yyyy", "d' 'MMM' 'yyyy", "d' 'MMMM' 'yyyy", "EEEE', 'd' 'MMMM' 'yyyy"];

#[rustfmt::skip]
const PL_DATE_TIME_PATTERNS: [&str; 4] = ["HH':'mm", "HH':'mm':'ss", "HH':'mm':'ss' 'z", "HH':'mm':'ss' 'zzzz"];

#[rustfmt::skip]
const PL_DATE_DATETIME_PATTERNS: [&str; 4] = ["{date}, {time}", "{date}, {time}", "{date} {time}", "{date} {time}"];

#[rustfmt::skip]
const PL_DATE: DateData = DateData {
    months_format_wide: PL_DATE_MONTHS_FORMAT_WIDE,
    months_format_abbreviated: PL_DATE_MONTHS_FORMAT_ABBREVIATED,
    months_standalone_wide: PL_DATE_MONTHS_STANDALONE_WIDE,
    months_standalone_abbreviated: PL_DATE_MONTHS_FORMAT_ABBREVIATED,
    weekdays_wide: PL_DATE_WEEKDAYS_WIDE,
    weekdays_abbreviated: PL_DATE_WEEKDAYS_ABBREVIATED,
    first_weekday: 1u8,
    am: "AM",
    pm: "PM",
    date_patterns: PL_DATE_DATE_PATTERNS,
    flexible_am: "AM",
    flexible_pm: "PM",
    time_patterns: PL_DATE_TIME_PATTERNS,
    datetime_patterns: PL_DATE_DATETIME_PATTERNS,
};

#[rustfmt::skip]
static PL_NAMES_REGIONS: RegionNames = Names::new("Andora|Zjednoczone Emiraty Arabskie|Afganistan|Antigua i Barbuda|Anguilla|Albania|Armenia|Angola|Antarktyda|Argentyna|Samoa Amerykańskie|Austria|Australia|Aruba|Wyspy Alandzkie|Azerbejdżan|Bośnia i Hercegowina|Barbados|Bangladesz|Belgia|Burkina Faso|Bułgaria|Bahrajn|Burundi|Benin|Saint-Barthélemy|Bermudy|Brunei|Boliwia|\
    Niderlandy Karaibskie|Brazylia|Bahamy|Bhutan|Wyspa Bouveta|Botswana|Białoruś|Belize|Kanada|Wyspy Kokosowe|Demokratyczna Republika Konga|Republika Środkowoafrykańska|Kongo|Szwajcaria|Côte d’Ivoire|Wyspy Cooka|Chile|Kamerun|Chiny|Kolumbia|Kostaryka|Kuba|Republika Zielonego Przylądka|Curaçao|Wyspa Bożego Narodzenia|Cypr|Czechy|Niemcy|\
    Dżibuti|Dania|Dominika|Dominikana|Algieria|Ekwador|Estonia|Egipt|Sahara Zachodnia|Erytrea|Hiszpania|Etiopia|Finlandia|Fidżi|Falklandy|Mikronezja|Wyspy Owcze|Francja|Gabon|Wielka Brytania|Grenada|Gruzja|Gujana Francuska|Guernsey|Ghana|Gibraltar|Grenlandia|Gambia|Gwinea|Gwadelupa|Gwinea Równikowa|Grecja|\
    Georgia Południowa i Sandwich Południowy|Gwatemala|Guam|Gwinea Bissau|Gujana|SRA Hongkong (Chiny)|Wyspy Heard i McDonalda|Honduras|Chorwacja|Haiti|Węgry|Indonezja|Irlandia|Izrael|Wyspa Man|Indie|Brytyjskie Terytorium Oceanu Indyjskiego|Irak|Iran|Islandia|Włochy|Jersey|Jamajka|Jordania|Japonia|Kenia|Kirgistan|Kambodża|Kiribati|Komory|\
    Saint Kitts i Nevis|Korea Północna|Korea Południowa|Kuwejt|Kajmany|Kazachstan|Laos|Liban|Saint Lucia|Liechtenstein|Sri Lanka|Liberia|Lesotho|Litwa|Luksemburg|Łotwa|Libia|Maroko|Monako|Mołdawia|Czarnogóra|Saint-Martin|Madagaskar|Wyspy Marshalla|Macedonia Północna|Mali|Mjanma (Birma)|Mongolia|SRA Makau (Chiny)|Mariany Północne|Martynika|\
    Mauretania|Montserrat|Malta|Mauritius|Malediwy|Malawi|Meksyk|Malezja|Mozambik|Namibia|Nowa Kaledonia|Niger|Norfolk|Nigeria|Nikaragua|Holandia|Norwegia|Nepal|Nauru|Niue|Nowa Zelandia|Oman|Panama|Peru|Polinezja Francuska|Papua-Nowa Gwinea|Filipiny|Pakistan|Polska|Saint-Pierre i Miquelon|Pitcairn|Portoryko|Terytoria Palestyńskie|Portugalia|\
    Palau|Paragwaj|Katar|Reunion|Rumunia|Serbia|Rosja|Rwanda|Arabia Saudyjska|Wyspy Salomona|Seszele|Sudan|Szwecja|Singapur|Wyspa Świętej Heleny|Słowenia|Svalbard i Jan Mayen|Słowacja|Sierra Leone|San Marino|Senegal|Somalia|Surinam|Sudan Południowy|Wyspy Świętego Tomasza i Książęca|Salwador|Sint Maarten|Syria|Eswatini|Turks i Caicos|Czad|\
    Francuskie Terytoria Południowe i Antarktyczne|Togo|Tajlandia|Tadżykistan|Tokelau|Timor Wschodni|Turkmenistan|Tunezja|Tonga|Turcja|Trynidad i Tobago|Tuvalu|Tajwan|Tanzania|Ukraina|Uganda|Dalekie Wyspy Mniejsze Stanów Zjednoczonych|Stany Zjednoczone|Urugwaj|Uzbekistan|Watykan|Saint Vincent i Grenadyny|Wenezuela|Brytyjskie Wyspy Dziewicze|\
    Wyspy Dziewicze Stanów Zjednoczonych|Wietnam|Vanuatu|Wallis i Futuna|Samoa|Jemen|Majotta|Republika Południowej Afryki|Zambia|Zimbabwe");

#[rustfmt::skip]
static PL_NAMES_LANGUAGES: LanguageNames = Names::new("afar|abchaski|awestyjski|afrikaans|akan|amharski|aragoński|arabski|asamski|awarski|ajmara|azerbejdżański|baszkirski|białoruski|bułgarski|bhodżpuri|bislama|bambara|bengalski|tybetański|bretoński|bośniacki|kataloński|czeczeński|czamorro|korsykański|kri|czeski|cerkiewnosłowiański|czuwaski|walijski|duński|niemiecki|malediwski|dzongkha|ewe|\
    grecki|angielski|esperanto|hiszpański|estoński|baskijski|perski|fulani|fiński|fidżijski|farerski|francuski|zachodniofryzyjski|irlandzki|szkocki gaelicki|galicyjski|guarani|gudżarati|manx|hausa|hebrajski|hindi|hiri motu|chorwacki|kreolski haitański|węgierski|ormiański|herero|interlingua|indonezyjski|interlingue|igbo|syczuański|inupiak|\
    indonezyjski|ido|islandzki|włoski|inuktitut|hebrajski|japoński|jidysz|jawajski|jawajski|gruziński|kongo|kikuju|kwanyama|kazachski|grenlandzki|khmerski|kannada|koreański|kanuri|kaszmirski|kurdyjski|komi|kornijski|kirgiski|łaciński|luksemburski|ganda|limburski|lingala|laotański|litewski|luba-katanga|łotewski|malgaski|marszalski|maoryjski|\
    macedoński|malajalam|mongolski|rumuński|marathi|malajski|maltański|birmański|nauruański|norweski (bokmål)|ndebele północny|nepalski|ndonga|niderlandzki|norweski (nynorsk)|norweski|ndebele południowy|nawaho|njandża|oksytański|odżibwa|oromo|orija|osetyjski|pendżabski|palijski|polski|paszto|portugalski|keczua|retoromański|rundi|rumuński|\
    rosyjski|kinya-ruanda|sanskryt|sardyński|sindhi|północnolapoński|sango|serbski (łacińskie)|syngaleski|słowacki|słoweński|samoański|shona|somalijski|albański|serbski|suazi|sotho południowy|sundajski|szwedzki|suahili|tamilski|telugu|tadżycki|tajski|tigrinia|turkmeński|filipiński|setswana|tonga|turecki|tsonga|tatarski|akan|tahitański|\
    ujgurski|ukraiński|urdu|uzbecki|venda|wietnamski|wolapik|waloński|wolof|khosa|jidysz|joruba|czuang|chiński|zulu");

#[rustfmt::skip]
static PL_NAMES_CURRENCIES: CurrencyNames = Names::new("dirham ZEA|afgani afgańskie|lek albański|dram armeński|gulden antylski|kwanza angolska|peso argentyńskie|dolar australijski|florin arubański|manat azerski|marka zamienna Bośni i Hercegowiny|dolar barbadoski|taka bengalska|lew bułgarski|dinar bahrański|frank burundyjski|dolar bermudzki|dolar brunejski|boliviano boliwijskie|\
    real brazylijski|dolar bahamski|ngultrum bhutański|pula botswańska|rubel białoruski|dolar belizeński|dolar kanadyjski|frank kongijski|frank szwajcarski|peso chilijskie|juan chiński|peso kolumbijskie|colon kostarykański|peso kubańskie wymienialne|peso kubańskie|escudo zielonoprzylądkowe|korona czeska|frank dżibutyjski|korona duńska|\
    peso dominikańskie|dinar algierski|funt egipski|nakfa erytrejska|birr etiopski|euro|dolar fidżyjski|funt falklandzki|funt szterling|lari gruzińskie|cedi ghańskie|funt gibraltarski|dalasi gambijskie|frank gwinejski|quetzal gwatemalski|dolar gujański|dolar hongkoński|lempira honduraska|kuna chorwacka|gourde haitański|forint węgierski|\
    rupia indonezyjska|nowy szekel izraelski|rupia indyjska|dinar iracki|rial irański|korona islandzka|dolar jamajski|dinar jordański|jen japoński|szyling kenijski|som kirgiski|riel kambodżański|frank komoryjski|won północnokoreański|won południowokoreański|dinar kuwejcki|dolar kajmański|tenge kazachskie|kip laotański|funt libański|\
    rupia lankijska|dolar liberyjski|loti sotyjskie|dinar libijski|dirham marokański|lej mołdawski|ariary malgaski|denar macedoński|kiat birmański|tugrik mongolski|pataca Makau|ugija mauretańska|rupia maurytyjska|rupia malediwska|kwacha malawijska|peso meksykańskie|ringgit malezyjski|metical mozambicki|dolar namibijski|naira nigeryjska|\
    cordoba nikaraguańska|korona norweska|rupia nepalska|dolar nowozelandzki|rial omański|balboa panamski|sol peruwiański|kina papuańska|peso filipińskie|rupia pakistańska|złoty polski|guarani paragwajskie|rial katarski|lej rumuński|dinar serbski|rubel rosyjski|frank ruandyjski|rial saudyjski|dolar Wysp Salomona|rupia seszelska|funt sudański|\
    korona szwedzka|dolar singapurski|funt Świętej Heleny|leone sierraleoński|leone sierraleoński (1964–2022)|szyling somalijski|dolar surinamski|funt południowosudański|dobra Wysp Świętego Tomasza i Książęcej|colon salwadorski|funt syryjski|lilangeni Suazi|baht tajski|somoni tadżyckie|manat turkmeński|dinar tunezyjski|pa’anga tongijska|\
    lira turecka|dolar trynidadzki|nowy dolar tajwański|szyling tanzański|hrywna ukraińska|szyling ugandyjski|dolar amerykański|peso urugwajskie|som uzbecki|boliwar wenezuelski|dong wietnamski|vatu wanuackie|tala samoańskie|frank CFA BEAC|dolar wschodniokaraibski|gulden karaibski|specjalne prawa ciągnienia|frank CFA|frank CFP|XSU|\
    rial jemeński|rand południowoafrykański|kwacha zambijska|złoto Zimbabwe|dolar Zimbabwe (2009)");

#[rustfmt::skip]
static PL_NAMES_LANGUAGE_DIALECTS: LocaleNames = Names::new("bułgarski (Bułgaria)|kataloński (Hiszpania)|czeski (Czechy)|duński (Dania)|niemiecki austriacki|wysokoniemiecki szwajcarski|niemiecki (Niemcy)|grecki (Grecja)|angielski brytyjski|angielski amerykański|europejski hiszpański|meksykański hiszpański|hiszpański (Stany Zjednoczone)|estoński (Estonia)|fiński (Finlandia)|francuski (Belgia)|\
    francuski kanadyjski|francuski szwajcarski|francuski (Francja)|irlandzki (Irlandia)|chorwacki (Chorwacja)|węgierski (Węgry)|islandzki (Islandia)|włoski (Szwajcaria)|włoski (Włochy)|japoński (Japonia)|litewski (Litwa)|łotewski (Łotwa)|maltański (Malta)|norweski (bokmål) (Norwegia)|flamandzki|niderlandzki (Holandia)|polski (Polska)|\
    brazylijski portugalski|europejski portugalski|rumuński (Rumunia)|rosyjski (Rosja)|słowacki (Słowacja)|słoweński (Słowenia)|serbski (cyrylica, Serbia)|serbski (łacińskie)|szwedzki (Szwecja)|turecki (Turcja)|ukraiński (Ukraina)|chiński (SRA Hongkong [Chiny])|chiński uproszczony|chiński (uproszczone, Chiny)|chiński tradycyjny|\
    chiński (tradycyjne, SRA Hongkong [Chiny])|chiński (tradycyjne, SRA Makau [Chiny])|chiński (tradycyjne, Tajwan)|chiński (SRA Makau [Chiny])|chiński (Tajwan)");

#[rustfmt::skip]
static PL_NAMES_ZONES: ZoneNames = Names::new("czas uniwersalny|czas uniwersalny|czas wschodnioafrykański|czas środkowoeuropejski standardowy|czas wschodnioafrykański|czas uniwersalny|czas zachodnioafrykański|czas uniwersalny|czas uniwersalny|czas środkowoafrykański|czas zachodnioafrykański|czas środkowoafrykański|czas wschodnioeuropejski|czas: Maroko|czas środkowoeuropejski|\
    czas uniwersalny|czas uniwersalny|czas wschodnioafrykański|czas wschodnioafrykański|czas zachodnioafrykański|czas: Sahara Zachodnia|czas uniwersalny|czas środkowoafrykański|czas środkowoafrykański|czas południowoafrykański|czas środkowoafrykański|czas wschodnioafrykański|czas środkowoafrykański|czas środkowoafrykański|\
    czas zachodnioafrykański|czas zachodnioafrykański|czas zachodnioafrykański|czas uniwersalny|czas zachodnioafrykański|czas środkowoafrykański|czas środkowoafrykański|czas zachodnioafrykański|czas środkowoafrykański|czas południowoafrykański|czas południowoafrykański|czas wschodnioafrykański|czas uniwersalny|czas wschodnioafrykański|\
    czas zachodnioafrykański|czas zachodnioafrykański|czas uniwersalny|czas uniwersalny|czas zachodnioafrykański|czas uniwersalny|czas wschodnioeuropejski standardowy|czas środkowoeuropejski standardowy|czas środkowoafrykański|czas Hawaje-Aleuty|czas Alaska|czas atlantycki standardowy|czas atlantycki standardowy|Brasília (czas standardowy)|\
    Argentyna (czas standardowy)|Argentyna (czas standardowy)|Argentyna (czas standardowy)|Argentyna (czas standardowy)|Argentyna (czas standardowy)|Argentyna (czas standardowy)|Argentyna (czas standardowy)|czas atlantycki standardowy|czas Paragwaj|Brasília (czas standardowy)|czas środkowoamerykański standardowy|czas atlantycki standardowy|\
    Brasília (czas standardowy)|czas środkowoamerykański standardowy|czas atlantycki standardowy|czas amazoński standardowy|Kolumbia (czas standardowy)|czas górski|Argentyna (czas standardowy)|czas górski|czas amazoński standardowy|czas wschodnioamerykański standardowy|czas Wenezuela|Argentyna (czas standardowy)|czas Gujana Francuska|\
    czas wschodnioamerykański standardowy|czas środkowoamerykański|czas środkowoamerykański standardowy|czas górski|czas wschodnioamerykański standardowy|Argentyna (czas standardowy)|czas środkowoamerykański standardowy|czas Chile|czas górski standardowy|czas amazoński standardowy|czas atlantycki standardowy|czas uniwersalny|czas Jukon|\
    czas górski standardowy|czas górski|czas wschodnioamerykański|czas atlantycki standardowy|czas górski|czas: Eirunepé|czas środkowoamerykański standardowy|czas górski standardowy|Brasília (czas standardowy)|czas atlantycki|czas Grenlandia Zachodnia|czas atlantycki|czas wschodnioamerykański|czas atlantycki standardowy|\
    czas atlantycki standardowy|czas środkowoamerykański standardowy|czas Ekwador|czas Gujana|czas atlantycki|czas Kuba|Meksyk (czas pacyficzny standardowy)|czas środkowoamerykański|czas wschodnioamerykański|czas wschodnioamerykański|czas środkowoamerykański|czas wschodnioamerykański|czas wschodnioamerykański|czas wschodnioamerykański|\
    czas wschodnioamerykański|czas górski|czas wschodnioamerykański|czas wschodnioamerykański standardowy|Argentyna (czas standardowy)|czas Alaska|czas wschodnioamerykański|czas atlantycki standardowy|czas Boliwia|Peru (czas standardowy)|czas pacyficzny|czas wschodnioamerykański|czas atlantycki standardowy|Brasília (czas standardowy)|\
    czas środkowoamerykański standardowy|czas amazoński standardowy|czas atlantycki standardowy|czas atlantycki standardowy|czas środkowoamerykański|Meksyk (czas pacyficzny standardowy)|Argentyna (czas standardowy)|czas środkowoamerykański|czas środkowoamerykański standardowy|czas Alaska|czas środkowoamerykański standardowy|\
    czas Saint-Pierre i Miquelon|czas atlantycki|czas środkowoamerykański standardowy|Urugwaj (czas standardowy)|czas atlantycki standardowy|czas wschodnioamerykański|czas wschodnioamerykański|czas Alaska|Fernando de Noronha (czas standardowy)|czas środkowoamerykański|czas środkowoamerykański|czas środkowoamerykański|czas środkowoamerykański|\
    czas wschodnioamerykański standardowy|czas Surinam|czas górski standardowy|czas wschodnioamerykański|czas atlantycki standardowy|czas amazoński standardowy|czas atlantycki standardowy|czas: Punta Arenas|czas środkowoamerykański|Brasília (czas standardowy)|czas środkowoamerykański standardowy|czas środkowoamerykański|czas: Rio Branco|\
    Brasília (czas standardowy)|czas Chile|czas atlantycki standardowy|Brasília (czas standardowy)|czas Grenlandia Wschodnia|czas Alaska|czas atlantycki standardowy|czas Nowa Fundlandia|czas atlantycki standardowy|czas atlantycki standardowy|czas atlantycki standardowy|czas atlantycki standardowy|czas środkowoamerykański standardowy|\
    czas środkowoamerykański standardowy|czas atlantycki|czas pacyficzny|czas wschodnioamerykański|czas atlantycki standardowy|czas pacyficzny|czas Jukon|czas środkowoamerykański|czas Alaska|czas zachodnioaustralijski standardowy|czas Davis|czas Dumont-d’Urville|czas wschodnioaustralijski|czas Mawson|czas Nowa Zelandia|czas: Palmer|\
    czas Rothera|czas Syowa|czas: Troll|czas Wostok|czas środkowoeuropejski|Półwysep Arabski (czas standardowy)|czas Kazachstan Wschodni|czas: Jordania|czas standardowy Pietropawłowsk Kamczacki|czas Kazachstan Zachodni|czas Kazachstan Zachodni|Turkmenistan (czas standardowy)|czas Kazachstan Zachodni|Półwysep Arabski (czas standardowy)|\
    Półwysep Arabski (czas standardowy)|Azerbejdżan (czas standardowy)|czas indochiński|Krasnojarsk (czas standardowy)|czas wschodnioeuropejski|czas Kirgistan|czas Brunei|czas indyjski standardowy|Jakuck (czas standardowy)|czas indyjski standardowy|czas: Syria|Bangladesz (czas standardowy)|czas Timor Wschodni|czas Zatoka Perska|\
    czas Tadżykistan|czas wschodnioeuropejski|czas wschodnioeuropejski|czas wschodnioeuropejski|Hongkong (czas standardowy)|Kobdo (czas standardowy)|Irkuck (czas standardowy)|czas Indonezja Zachodnia|czas Indonezja Wschodnia|czas Izrael|czas Afganistan|czas standardowy Pietropawłowsk Kamczacki|Pakistan (czas standardowy)|czas Nepal|\
    Jakuck (czas standardowy)|Krasnojarsk (czas standardowy)|czas Malezja|czas Malezja|Półwysep Arabski (czas standardowy)|Chiny (czas standardowy)|Magadan (czas standardowy)|czas Indonezja Środkowa|Filipiny (czas standardowy)|czas Zatoka Perska|czas wschodnioeuropejski|Krasnojarsk (czas standardowy)|Krasnojarsk (czas standardowy)|\
    Omsk (czas standardowy)|czas Kazachstan Zachodni|czas indochiński|czas Indonezja Zachodnia|Korea (czas standardowy)|Półwysep Arabski (czas standardowy)|czas Kazachstan Wschodni|czas Kazachstan Zachodni|czas Mjanma|Półwysep Arabski (czas standardowy)|czas indochiński|Magadan (czas standardowy)|Uzbekistan (czas standardowy)|\
    Korea (czas standardowy)|Chiny (czas standardowy)|czas Singapur|Magadan (czas standardowy)|Tajpej (czas standardowy)|Uzbekistan (czas standardowy)|Gruzja (czas standardowy)|Iran (czas standardowy)|czas Bhutan|Japonia (czas standardowy)|Krasnojarsk (czas standardowy)|Ułan Bator (czas standardowy)|czas: Urumczi|\
    Władywostok (czas standardowy)|czas indochiński|Władywostok (czas standardowy)|Jakuck (czas standardowy)|Jekaterynburg (czas standardowy)|Armenia (czas standardowy)|czas Azory|czas atlantycki|czas zachodnioeuropejski|Wyspy Zielonego Przylądka (czas standardowy)|czas zachodnioeuropejski|czas zachodnioeuropejski|czas uniwersalny|\
    czas Georgia Południowa|czas uniwersalny|Falklandy (czas standardowy)|czas środkowoaustralijski|czas wschodnioaustralijski standardowy|czas środkowoaustralijski|czas środkowoaustralijski standardowy|czas środkowo-zachodnioaustralijski standardowy|czas wschodnioaustralijski|czas wschodnioaustralijski standardowy|czas Lord Howe|\
    czas wschodnioaustralijski|czas zachodnioaustralijski standardowy|czas wschodnioaustralijski|czas środkowoeuropejski|czas środkowoeuropejski|czas standardowy Samara|czas wschodnioeuropejski|czas środkowoeuropejski|czas środkowoeuropejski|czas środkowoeuropejski|czas środkowoeuropejski|czas wschodnioeuropejski|czas środkowoeuropejski|\
    czas środkowoeuropejski|czas wschodnioeuropejski|czas środkowoeuropejski|czas: Irlandia|czas środkowoeuropejski|czas: Guernsey|czas wschodnioeuropejski|czas: Wyspa Man|czas: Turcja|czas: Jersey|czas wschodnioeuropejski standardowy|czas wschodnioeuropejski|Moskwa (czas standardowy)|czas zachodnioeuropejski|czas środkowoeuropejski|\
    czas: Wielka Brytania|czas środkowoeuropejski|czas środkowoeuropejski|czas środkowoeuropejski|czas wschodnioeuropejski|Moskwa (czas standardowy)|czas środkowoeuropejski|Moskwa (czas standardowy)|czas środkowoeuropejski|czas środkowoeuropejski|czas środkowoeuropejski|czas środkowoeuropejski|czas wschodnioeuropejski|czas środkowoeuropejski|\
    czas standardowy Samara|czas środkowoeuropejski|czas środkowoeuropejski|czas standardowy Samara|Moskwa (czas standardowy)|czas środkowoeuropejski|czas wschodnioeuropejski|czas środkowoeuropejski|czas wschodnioeuropejski|czas środkowoeuropejski|czas standardowy Samara|czas środkowoeuropejski|czas środkowoeuropejski|czas środkowoeuropejski|\
    czas wschodnioeuropejski|Moskwa (czas standardowy)|czas środkowoeuropejski|czas środkowoeuropejski|czas środkowoeuropejski|czas wschodnioafrykański|czas Ocean Indyjski|czas Wyspa Bożego Narodzenia|czas Wyspy Kokosowe|czas wschodnioafrykański|czas Francuskie Terytoria Południowe i Antarktyczne|czas Seszele|czas Malediwy|\
    Mauritius (czas standardowy)|czas wschodnioafrykański|czas Reunion|Apia (czas standardowy)|czas Nowa Zelandia|czas: Wyspa Bougainville’a|czas Chatham|czas Wyspa Wielkanocna|Vanuatu (czas standardowy)|czas Feniks|czas Tokelau|Fidżi (czas standardowy)|czas Tuvalu|czas Galapagos|czas Wyspy Gambiera|czas Wyspy Salomona|czas Czamorro|\
    Hawaje-Aleuty (czas standardowy)|czas Line Islands|czas Kosrae|czas Wyspy Marshalla|czas Wyspy Marshalla|czas Markizy|Samoa (czas standardowy)|czas Nauru|czas Niue|czas Norfolk|Nowa Kaledonia (czas standardowy)|Samoa (czas standardowy)|czas Palau|czas Pitcairn|czas Pohnpei|czas Papua-Nowa Gwinea|Wyspy Cooka (czas standardowy)|\
    czas Czamorro|czas Tahiti|czas Wyspy Gilberta|Tonga (czas standardowy)|czas Chuuk|czas Wake|czas Wallis i Futuna");

#[rustfmt::skip]
const PL_NAMES: NamesData = NamesData {
    regions: &PL_NAMES_REGIONS,
    languages: &PL_NAMES_LANGUAGES,
    currencies: &PL_NAMES_CURRENCIES,
    language_dialects: &PL_NAMES_LANGUAGE_DIALECTS,
    locale_pattern: "{0} ({1})",
    utc_name: "uniwersalny czas koordynowany",
    gmt_positive: "GMT+{hour}:{minute}",
    gmt_negative: "GMT-{hour}:{minute}",
    zones: &PL_NAMES_ZONES,
    gmt_zero: "GMT+00:00",
};

#[rustfmt::skip]
const PL_BASE: LocaleData = LocaleData { number: PL_NUMBER, date: PL_DATE, names: PL_NAMES };

#[rustfmt::skip]
pub(super) static PL: LocaleData = PL_BASE;
