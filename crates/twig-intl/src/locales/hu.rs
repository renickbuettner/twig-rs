// Generated from ICU 78.3 (CLDR 48.0); do not edit.

use super::{
    CurrencyNames, CurrencySymbols, DateData, LanguageNames, LocaleData, LocaleNames, MonthNames, Names,
    NamesData, NumberData, RegionNames, WeekdayNames, ZoneNames,
};

#[rustfmt::skip]
static HU_NUMBER_CURRENCY_SYMBOLS: CurrencySymbols = CurrencySymbols::new(&[
    (58u16, "Ft"), (67u16, "¥"), (150u16, "FCFA"), (152u16, "Cg."),
    (154u16, "F CFA"), (155u16, "CFPF"),
]);

#[rustfmt::skip]
const HU_NUMBER: NumberData = NumberData {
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
    currency_symbols: &HU_NUMBER_CURRENCY_SYMBOLS,
};

#[rustfmt::skip]
const HU_DATE_MONTHS_FORMAT_WIDE: MonthNames = MonthNames::new([
    "január", "február", "március", "április",
    "május", "június", "július", "augusztus",
    "szeptember", "október", "november", "december",
]);

#[rustfmt::skip]
const HU_DATE_MONTHS_FORMAT_ABBREVIATED: MonthNames = MonthNames::new([
    "jan.", "febr.", "márc.", "ápr.",
    "máj.", "jún.", "júl.", "aug.",
    "szept.", "okt.", "nov.", "dec.",
]);

#[rustfmt::skip]
const HU_DATE_WEEKDAYS_WIDE: WeekdayNames = WeekdayNames::new([
    "vasárnap", "hétfő", "kedd", "szerda",
    "csütörtök", "péntek", "szombat",
]);

#[rustfmt::skip]
const HU_DATE_WEEKDAYS_ABBREVIATED: WeekdayNames = WeekdayNames::new([
    "V", "H", "K", "Sze",
    "Cs", "P", "Szo",
]);

#[rustfmt::skip]
const HU_DATE_DATE_PATTERNS: [&str; 4] = ["yyyy'. 'MM'. 'dd'.'", "yyyy'. 'MMM' 'd'.'", "yyyy'. 'MMMM' 'd'.'", "yyyy'. 'MMMM' 'd'., 'EEEE"];

#[rustfmt::skip]
const HU_DATE_TIME_PATTERNS: [&str; 4] = ["H':'mm", "H':'mm':'ss", "H':'mm':'ss' 'z", "H':'mm':'ss' 'zzzz"];

#[rustfmt::skip]
const HU_DATE_DATETIME_PATTERNS: [&str; 4] = ["{date} {time}", "{date} {time}", "{date} {time}", "{date} {time}"];

#[rustfmt::skip]
const HU_DATE: DateData = DateData {
    months_format_wide: HU_DATE_MONTHS_FORMAT_WIDE,
    months_format_abbreviated: HU_DATE_MONTHS_FORMAT_ABBREVIATED,
    months_standalone_wide: HU_DATE_MONTHS_FORMAT_WIDE,
    months_standalone_abbreviated: HU_DATE_MONTHS_FORMAT_ABBREVIATED,
    weekdays_wide: HU_DATE_WEEKDAYS_WIDE,
    weekdays_abbreviated: HU_DATE_WEEKDAYS_ABBREVIATED,
    first_weekday: 1u8,
    am: "de.",
    pm: "du.",
    date_patterns: HU_DATE_DATE_PATTERNS,
    flexible_am: "de.",
    flexible_pm: "du.",
    time_patterns: HU_DATE_TIME_PATTERNS,
    datetime_patterns: HU_DATE_DATETIME_PATTERNS,
};

#[rustfmt::skip]
static HU_NAMES_REGIONS: RegionNames = Names::new("Andorra|Egyesült Arab Emírségek|Afganisztán|Antigua és Barbuda|Anguilla|Albánia|Örményország|Angola|Antarktisz|Argentína|Amerikai Szamoa|Ausztria|Ausztrália|Aruba|Åland-szigetek|Azerbajdzsán|Bosznia-Hercegovina|Barbados|Banglades|Belgium|Burkina Faso|Bulgária|Bahrein|Burundi|Benin|Saint-Barthélemy|Bermuda|Brunei|Bolívia|\
    Holland Karib-térség|Brazília|Bahama-szigetek|Bhután|Bouvet-sziget|Botswana|Belarusz|Belize|Kanada|Kókusz (Keeling)-szigetek|Kongó – Kinshasa|Közép-afrikai Köztársaság|Kongó – Brazzaville|Svájc|Elefántcsontpart|Cook-szigetek|Chile|Kamerun|Kína|Kolumbia|Costa Rica|Kuba|Zöld-foki Köztársaság|Curaçao|Karácsony-sziget|Ciprus|Csehország|\
    Németország|Dzsibuti|Dánia|Dominika|Dominikai Köztársaság|Algéria|Ecuador|Észtország|Egyiptom|Nyugat-Szahara|Eritrea|Spanyolország|Etiópia|Finnország|Fidzsi|Falkland-szigetek|Mikronézia|Feröer szigetek|Franciaország|Gabon|Egyesült Királyság|Grenada|Grúzia|Francia Guyana|Guernsey|Ghána|Gibraltár|Grönland|Gambia|Guinea|Guadeloupe|\
    Egyenlítői-Guinea|Görögország|Déli-Georgia és Déli-Sandwich-szigetek|Guatemala|Guam|Bissau-Guinea|Guyana|Hongkong KKT|Heard-sziget és McDonald-szigetek|Honduras|Horvátország|Haiti|Magyarország|Indonézia|Írország|Izrael|Man-sziget|India|Brit Indiai-óceáni Terület|Irak|Irán|Izland|Olaszország|Jersey|Jamaica|Jordánia|Japán|Kenya|\
    Kirgizisztán|Kambodzsa|Kiribati|Comore-szigetek|Saint Kitts és Nevis|Észak-Korea|Dél-Korea|Kuvait|Kajmán-szigetek|Kazahsztán|Laosz|Libanon|Saint Lucia|Liechtenstein|Srí Lanka|Libéria|Lesotho|Litvánia|Luxemburg|Lettország|Líbia|Marokkó|Monaco|Moldova|Montenegró|Saint Martin|Madagaszkár|Marshall-szigetek|Észak-Macedónia|Mali|Mianmar|\
    Mongólia|Makaó KKT|Északi Mariana-szigetek|Martinique|Mauritánia|Montserrat|Málta|Mauritius|Maldív-szigetek|Malawi|Mexikó|Malajzia|Mozambik|Namíbia|Új-Kaledónia|Niger|Norfolk-sziget|Nigéria|Nicaragua|Hollandia|Norvégia|Nepál|Nauru|Niue|Új-Zéland|Omán|Panama|Peru|Francia Polinézia|Pápua Új-Guinea|Fülöp-szigetek|Pakisztán|Lengyelország|\
    Saint-Pierre és Miquelon|Pitcairn-szigetek|Puerto Rico|Palesztin Autonómia|Portugália|Palau|Paraguay|Katar|Réunion|Románia|Szerbia|Oroszország|Ruanda|Szaúd-Arábia|Salamon-szigetek|Seychelle-szigetek|Szudán|Svédország|Szingapúr|Szent Ilona|Szlovénia|Svalbard és Jan Mayen|Szlovákia|Sierra Leone|San Marino|Szenegál|Szomália|Suriname|\
    Dél-Szudán|São Tomé és Príncipe|Salvador|Sint Maarten|Szíria|Szváziföld|Turks- és Caicos-szigetek|Csád|Francia Déli Területek|Togo|Thaiföld|Tádzsikisztán|Tokelau|Kelet-Timor|Türkmenisztán|Tunézia|Tonga|Törökország|Trinidad és Tobago|Tuvalu|Tajvan|Tanzánia|Ukrajna|Uganda|Az USA lakatlan külbirtokai|Egyesült Államok|Uruguay|Üzbegisztán|\
    Vatikán|Saint Vincent és a Grenadine-szigetek|Venezuela|Brit Virgin-szigetek|Amerikai Virgin-szigetek|Vietnám|Vanuatu|Wallis és Futuna|Szamoa|Jemen|Mayotte|Dél-afrikai Köztársaság|Zambia|Zimbabwe");

#[rustfmt::skip]
static HU_NAMES_LANGUAGES: LanguageNames = Names::new("afar|abház|avesztán|afrikaans|akan|amhara|aragonéz|arab|asszámi|avar|ajmara|azerbajdzsáni|baskír|belarusz|bolgár|bodzspuri|bislama|bambara|bangla|tibeti|breton|bosnyák|katalán|csecsen|csamoró|korzikai|krí|cseh|egyházi szláv|csuvas|walesi|dán|német|divehi|dzsonga|eve|görög|angol|eszperantó|spanyol|észt|baszk|perzsa|fulani|finn|fidzsi|\
    feröeri|francia|nyugati fríz|ír|skóciai kelta|gallego|guarani|gudzsaráti|man-szigeti|hausza|héber|hindi|hiri motu|horvát|haiti kreol|magyar|örmény|herero|interlingva|indonéz|interlingue|igbó|szecsuán ji|inupiak|indonéz|idó|izlandi|olasz|inuktitut|héber|japán|jiddis|jávai|jávai|grúz|kongo|kikuju|kuanyama|kazah|grönlandi|khmer|kannada|\
    koreai|kanuri|kasmíri|kurd|komi|korni|kirgiz|latin|luxemburgi|ganda|limburgi|lingala|lao|litván|luba-katanga|lett|malgas|marshalli|maori|macedón|malajálam|mongol|román|maráthi|maláj|máltai|burmai|naurui|norvég (bokmål)|északi ndebele|nepáli|ndonga|holland|norvég (nynorsk)|norvég|déli ndebele|navahó|nyandzsa|okszitán|ojibva|oromo|odia|\
    oszét|pandzsábi|pali|lengyel|pastu|portugál|kecsua|rétoromán|kirundi|román|orosz|kinyarvanda|szanszkrit|szardíniai|szindhi|északi számi|szangó|szerb (Latin)|szingaléz|szlovák|szlovén|szamoai|sona|szomáli|albán|szerb|sziszuati|déli szeszotó|szundanéz|svéd|szuahéli|tamil|telugu|tadzsik|thai|tigrinya|türkmén|filippínó|szecsuáni|tongai|török|\
    conga|tatár|akan|tahiti|ujgur|ukrán|urdu|üzbég|venda|vietnámi|volapük|vallon|volof|xhosza|jiddis|joruba|zsuang|kínai|zulu");

#[rustfmt::skip]
static HU_NAMES_CURRENCIES: CurrencyNames = Names::new("EAE-dirham|afgán afghani|albán lek|örmény dram|holland antilláki forint|angolai kwanza|argentin peso|ausztrál dollár|arubai florin|azerbajdzsáni manat|bosznia-hercegovinai konvertibilis márka|barbadosi dollár|bangladesi taka|bolgár új leva|bahreini dinár|burundi frank|bermudai dollár|brunei dollár|bolíviai boliviano|brazil real|\
    bahamai dollár|bhutáni ngultrum|botswanai pula|belarusz rubel|belize-i dollár|kanadai dollár|kongói frank|svájci frank|chilei peso|kínai jüan|kolumbiai peso|Costa Rica-i colon|kubai konvertibilis peso|kubai peso|Zöld-foki escudo|cseh korona|dzsibuti frank|dán korona|dominikai peso|algériai dínár|egyiptomi font|eritreai nakfa|\
    etiópiai birr|euró|fidzsi dollár|falkland-szigeteki font|angol font|grúz lari|ghánai cedi|gibraltári font|gambiai dalasi|guineai frank|guatemalai quetzal|guyanai dollár|hongkongi dollár|hondurasi lempira|horvát kuna|haiti gourde|magyar forint|indonéz rúpia|izraeli új sékel|indiai rúpia|iraki dínár|iráni riál|izlandi korona|\
    jamaicai dollár|jordániai dínár|japán jen|kenyai shilling|kirgizisztáni szom|kambodzsai riel|comorei frank|észak-koreai won|dél-koreai won|kuvaiti dínár|kajmán-szigeteki dollár|kazahsztáni tenge|laoszi kip|libanoni font|Srí Lanka-i rúpia|libériai dollár|lesothoi loti|líbiai dínár|marokkói dirham|moldován lei|madagaszkári ariary|\
    macedón dénár|mianmari kyat|mongóliai tugrik|makaói pataca|mauritániai ouguiya|mauritiusi rúpia|maldív-szigeteki rufiyaa|malawi kwacha|mexikói peso|malajziai ringgit|mozambiki metikális|namíbiai dollár|nigériai naira|nicaraguai córdoba|norvég korona|nepáli rúpia|új-zélandi dollár|ománi riál|panamai balboa|perui sol|pápua új-guineai kina|\
    fülöp-szigeteki peso|pakisztáni rúpia|lengyel zloty|paraguayi guarani|katari riál|román lej|szerb dinár|orosz rubel|ruandai frank|szaúdi riál|salamon-szigeteki dollár|seychelle-szigeteki rúpia|szudáni font|svéd korona|szingapúri dollár|Szent Ilona-i font|Sierra Leone-i leone|Sierra Leone-i leone (1964–2022)|szomáli shilling|\
    suriname-i dollár|dél-szudáni font|São Tomé és Príncipe-i dobra|Salvadori colón|szíriai font|szvázi lilangeni|thai baht|tádzsikisztáni somoni|türkmenisztáni manat|tunéziai dínár|tongai paanga|török líra|Trinidad és Tobago-i dollár|tajvani új dollár|tanzániai shilling|ukrán hrivnya|ugandai shilling|USA-dollár|uruguayi peso|\
    üzbegisztáni szom|venezuelai bolivar|vietnámi dong|vanuatui vatu|nyugat-szamoai tala|CFA frank BEAC|kelet-karibi dollár|karibi forint|Special Drawing Rights|CFA frank BCEAO|csendes-óceáni valutaközösségi frank|XSU|jemeni riál|dél-afrikai rand|zambiai kwacha|zimbabwei arany|Zimbabwei dollár (2009)");

#[rustfmt::skip]
static HU_NAMES_LANGUAGE_DIALECTS: LocaleNames = Names::new("bolgár (Bulgária)|katalán (Spanyolország)|cseh (Csehország)|dán (Dánia)|osztrák német|svájci felnémet|német (Németország)|görög (Görögország)|brit angol|amerikai angol|európai spanyol|spanyol (mexikói)|spanyol (Egyesült Államok)|észt (Észtország)|finn (Finnország)|francia (Belgium)|kanadai francia|svájci francia|francia (Franciaország)|\
    ír (Írország)|horvát (Horvátország)|magyar (Magyarország)|izlandi (Izland)|olasz (Svájc)|olasz (Olaszország)|japán (Japán)|litván (Litvánia)|lett (Lettország)|máltai (Málta)|norvég (bokmål) (Norvégia)|flamand|holland (Hollandia)|lengyel (Lengyelország)|brazíliai portugál|európai portugál|román (Románia)|orosz (Oroszország)|\
    szlovák (Szlovákia)|szlovén (Szlovénia)|szerb (Cirill, Szerbia)|szerb (Latin)|svéd (Svédország)|török (Törökország)|ukrán (Ukrajna)|kínai (Hongkong KKT)|egyszerűsített kínai|kínai (Egyszerűsített, Kína)|hagyományos kínai|kínai (Hagyományos, Hongkong KKT)|kínai (Hagyományos, Makaó KKT)|kínai (Hagyományos, Tajvan)|kínai (Makaó KKT)|\
    kínai (Tajvan)");

#[rustfmt::skip]
static HU_NAMES_ZONES: ZoneNames = Names::new("greenwichi középidő, téli idő|greenwichi középidő, téli idő|kelet-afrikai téli idő|közép-európai téli idő|kelet-afrikai téli idő|greenwichi középidő, téli idő|nyugat-afrikai időzóna|greenwichi középidő, téli idő|greenwichi középidő, téli idő|közép-afrikai téli idő|nyugat-afrikai időzóna|közép-afrikai téli idő|kelet-európai időzóna|\
    Marokkó idő|közép-európai idő|greenwichi középidő, téli idő|greenwichi középidő, téli idő|kelet-afrikai téli idő|kelet-afrikai téli idő|nyugat-afrikai időzóna|Nyugat-Szahara idő|greenwichi középidő, téli idő|közép-afrikai téli idő|közép-afrikai téli idő|dél-afrikai téli idő|közép-afrikai téli idő|kelet-afrikai téli idő|\
    közép-afrikai téli idő|közép-afrikai téli idő|nyugat-afrikai időzóna|nyugat-afrikai időzóna|nyugat-afrikai időzóna|greenwichi középidő, téli idő|nyugat-afrikai időzóna|közép-afrikai téli idő|közép-afrikai téli idő|nyugat-afrikai időzóna|közép-afrikai téli idő|dél-afrikai téli idő|dél-afrikai téli idő|kelet-afrikai téli idő|\
    greenwichi középidő, téli idő|kelet-afrikai téli idő|nyugat-afrikai időzóna|nyugat-afrikai időzóna|greenwichi középidő, téli idő|greenwichi középidő, téli idő|nyugat-afrikai időzóna|greenwichi középidő, téli idő|kelet-európai téli idő|közép-európai téli idő|közép-afrikai téli idő|hawaii-aleuti időzóna|alaszkai idő|atlanti-óceáni zónaidő|\
    atlanti-óceáni zónaidő|brazíliai téli idő|argentínai téli idő|argentínai téli idő|argentínai téli idő|argentínai téli idő|argentínai téli idő|argentínai téli idő|argentínai téli idő|atlanti-óceáni zónaidő|paraguayi idő|brazíliai téli idő|középső államokbeli zónaidő|atlanti-óceáni zónaidő|brazíliai téli idő|középső államokbeli zónaidő|\
    atlanti-óceáni zónaidő|amazóniai téli idő|kolumbiai téli idő|hegyvidéki idő|argentínai téli idő|hegyvidéki idő|amazóniai téli idő|keleti államokbeli zónaidő|venezuelai idő|argentínai téli idő|francia-guyanai idő|keleti államokbeli zónaidő|középső államokbeli idő|középső államokbeli zónaidő|hegyvidéki idő|keleti államokbeli zónaidő|\
    argentínai téli idő|középső államokbeli zónaidő|chilei időzóna|hegyvidéki zónaidő|amazóniai téli idő|atlanti-óceáni zónaidő|greenwichi középidő, téli idő|yukoni idő|hegyvidéki zónaidő|hegyvidéki idő|keleti államokbeli idő|atlanti-óceáni zónaidő|hegyvidéki idő|Acre zónaidő|középső államokbeli zónaidő|hegyvidéki zónaidő|brazíliai téli idő|\
    atlanti-óceáni idő|nyugat-grönlandi időzóna|atlanti-óceáni idő|keleti államokbeli idő|atlanti-óceáni zónaidő|atlanti-óceáni zónaidő|középső államokbeli zónaidő|ecuadori téli idő|guyanai téli idő|atlanti-óceáni idő|kubai időzóna|mexikói csendes-óceáni zónaidő|középső államokbeli idő|keleti államokbeli idő|keleti államokbeli idő|\
    középső államokbeli idő|keleti államokbeli idő|keleti államokbeli idő|keleti államokbeli idő|keleti államokbeli idő|hegyvidéki idő|keleti államokbeli idő|keleti államokbeli zónaidő|argentínai téli idő|alaszkai idő|keleti államokbeli idő|atlanti-óceáni zónaidő|bolíviai téli idő|perui téli idő|csendes-óceáni idő|keleti államokbeli idő|\
    atlanti-óceáni zónaidő|brazíliai téli idő|középső államokbeli zónaidő|amazóniai téli idő|atlanti-óceáni zónaidő|atlanti-óceáni zónaidő|középső államokbeli idő|mexikói csendes-óceáni zónaidő|argentínai téli idő|középső államokbeli idő|középső államokbeli zónaidő|alaszkai idő|középső államokbeli zónaidő|Saint-Pierre és Miquelon-i idő|\
    atlanti-óceáni idő|középső államokbeli zónaidő|uruguayi téli idő|atlanti-óceáni zónaidő|keleti államokbeli idő|keleti államokbeli idő|alaszkai idő|Fernando de Noronha-i téli idő|középső államokbeli idő|középső államokbeli idő|középső államokbeli idő|középső államokbeli idő|keleti államokbeli zónaidő|szurinámi idő|hegyvidéki zónaidő|\
    keleti államokbeli idő|atlanti-óceáni zónaidő|amazóniai téli idő|atlanti-óceáni zónaidő|Punta Arenas idő|középső államokbeli idő|brazíliai téli idő|középső államokbeli zónaidő|középső államokbeli idő|Acre zónaidő|brazíliai téli idő|chilei időzóna|atlanti-óceáni zónaidő|brazíliai téli idő|kelet-grönlandi időzóna|alaszkai idő|\
    atlanti-óceáni zónaidő|új-fundlandi idő|atlanti-óceáni zónaidő|atlanti-óceáni zónaidő|atlanti-óceáni zónaidő|atlanti-óceáni zónaidő|középső államokbeli zónaidő|középső államokbeli zónaidő|atlanti-óceáni idő|csendes-óceáni idő|keleti államokbeli idő|atlanti-óceáni zónaidő|csendes-óceáni idő|yukoni idő|középső államokbeli idő|alaszkai idő|\
    nyugat-ausztráliai téli idő|davisi idő|dumont-d’Urville-i idő|kelet-ausztráliai idő|mawsoni idő|új-zélandi idő|Palmer idő|rotherai idő|syowai idő|Troll idő|vosztoki idő|közép-európai idő|arab téli idő|kelet-kazahsztáni idő|Jordánia idő|Petropavlovszk-kamcsatkai zónaidő|nyugat-kazahsztáni idő|nyugat-kazahsztáni idő|türkmenisztáni téli idő|\
    nyugat-kazahsztáni idő|arab téli idő|arab téli idő|azerbajdzsáni téli idő|indokínai idő|krasznojarszki téli idő|kelet-európai időzóna|kirgizisztáni idő|Brunei Darussalam-i idő|indiai téli idő|jakutszki téli idő|indiai téli idő|Szíria idő|bangladesi téli idő|kelet-timori téli idő|öbölbeli téli idő|tádzsikisztáni idő|kelet-európai időzóna|\
    kelet-európai időzóna|kelet-európai időzóna|hongkongi téli idő|hovdi téli idő|irkutszki téli idő|nyugat-indonéziai téli idő|kelet-indonéziai idő|izraeli idő|afganisztáni idő|Petropavlovszk-kamcsatkai zónaidő|pakisztáni téli idő|nepáli idő|jakutszki téli idő|krasznojarszki téli idő|malajziai idő|malajziai idő|arab téli idő|kínai téli idő|\
    magadani téli idő|közép-indonéziai idő|fülöp-szigeteki téli idő|öbölbeli téli idő|kelet-európai időzóna|krasznojarszki téli idő|krasznojarszki téli idő|omszki téli idő|nyugat-kazahsztáni idő|indokínai idő|nyugat-indonéziai téli idő|koreai téli idő|arab téli idő|kelet-kazahsztáni idő|nyugat-kazahsztáni idő|mianmari idő|arab téli idő|\
    indokínai idő|magadani téli idő|üzbegisztáni téli idő|koreai téli idő|kínai téli idő|szingapúri téli idő|magadani téli idő|taipei téli idő|üzbegisztáni téli idő|grúziai téli idő|iráni téli idő|butáni idő|japán téli idő|krasznojarszki téli idő|ulánbátori téli idő|Ürümcsi idő|vlagyivosztoki téli idő|indokínai idő|vlagyivosztoki téli idő|\
    jakutszki téli idő|jekatyerinburgi téli idő|örményországi téli idő|azori időzóna|atlanti-óceáni idő|nyugat-európai időzóna|zöld-foki-szigeteki téli idő|nyugat-európai időzóna|nyugat-európai időzóna|greenwichi középidő, téli idő|déli-georgiai idő|greenwichi középidő, téli idő|falkland-szigeteki téli idő|közép-ausztráliai idő|\
    kelet-ausztráliai téli idő|közép-ausztráliai idő|közép-ausztráliai téli idő|közép-nyugat-ausztráliai téli idő|kelet-ausztráliai idő|kelet-ausztráliai téli idő|Lord Howe-szigeti idő|kelet-ausztráliai idő|nyugat-ausztráliai téli idő|kelet-ausztráliai idő|közép-európai idő|közép-európai idő|Szamarai zónaidő|kelet-európai időzóna|\
    közép-európai idő|közép-európai idő|közép-európai idő|közép-európai idő|kelet-európai időzóna|közép-európai idő|közép-európai idő|kelet-európai időzóna|közép-európai idő|Írország idő|közép-európai idő|Guernsey idő|kelet-európai időzóna|Man-sziget idő|Törökországi zónaidő|Jersey idő|kelet-európai téli idő|kelet-európai időzóna|\
    moszkvai téli idő|nyugat-európai időzóna|közép-európai idő|Egyesült Királyság idő|közép-európai idő|közép-európai idő|közép-európai idő|kelet-európai időzóna|moszkvai téli idő|közép-európai idő|moszkvai téli idő|közép-európai idő|közép-európai idő|közép-európai idő|közép-európai idő|kelet-európai időzóna|közép-európai idő|\
    Szamarai zónaidő|közép-európai idő|közép-európai idő|Szamarai zónaidő|moszkvai téli idő|közép-európai idő|kelet-európai időzóna|közép-európai idő|kelet-európai időzóna|közép-európai idő|Szamarai zónaidő|közép-európai idő|közép-európai idő|közép-európai idő|kelet-európai időzóna|moszkvai téli idő|közép-európai idő|közép-európai idő|\
    közép-európai idő|kelet-afrikai téli idő|indiai-óceáni idő|karácsony-szigeti idő|kókusz-szigeteki téli idő|kelet-afrikai téli idő|francia déli és antarktiszi idő|seychelle-szigeteki idő|maldív-szigeteki idő|mauritiusi téli idő|kelet-afrikai téli idő|réunioni idő|apiai téli idő|új-zélandi idő|Bougainville idő|chathami idő|\
    húsvét-szigeti időzóna|vanuatui téli idő|phoenix-szigeteki téli idő|tokelaui idő|fidzsi téli idő|tuvalui idő|galápagosi téli idő|gambieri idő|salamon-szigeteki idő|chamorrói téli idő|hawaii-aleuti téli idő|sor-szigeteki idő|kosraei idő|marshall-szigeteki idő|marshall-szigeteki idő|marquises-szigeteki idő|szamoai téli idő|naurui idő|\
    niuei idő|norfolk-szigeteki idő|új-kaledóniai téli idő|szamoai téli idő|palaui idő|pitcairn-szigeteki idő|ponape-szigeti idő|pápua új-guineai idő|cook-szigeteki téli idő|chamorrói téli idő|tahiti idő|gilbert-szigeteki idő|tongai téli idő|truki idő|wake-szigeti idő|Wallis és Futuna-i idő");

#[rustfmt::skip]
const HU_NAMES: NamesData = NamesData {
    regions: &HU_NAMES_REGIONS,
    languages: &HU_NAMES_LANGUAGES,
    currencies: &HU_NAMES_CURRENCIES,
    language_dialects: &HU_NAMES_LANGUAGE_DIALECTS,
    locale_pattern: "{0} ({1})",
    utc_name: "koordinált világidő",
    gmt_positive: "GMT+{hour}:{minute}",
    gmt_negative: "GMT-{hour}:{minute}",
    zones: &HU_NAMES_ZONES,
    gmt_zero: "GMT+00:00",
};

#[rustfmt::skip]
const HU_BASE: LocaleData = LocaleData { number: HU_NUMBER, date: HU_DATE, names: HU_NAMES };

#[rustfmt::skip]
pub(super) static HU: LocaleData = HU_BASE;
