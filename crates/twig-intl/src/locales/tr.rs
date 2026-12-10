// Generated from ICU 78.3 (CLDR 48.0); do not edit.

use super::{
    CurrencyNames, CurrencySymbols, DateData, LanguageNames, LocaleData, LocaleNames, MonthNames, Names,
    NamesData, NumberData, RegionNames, WeekdayNames, ZoneNames,
};

#[rustfmt::skip]
static TR_NUMBER_CURRENCY_SYMBOLS: CurrencySymbols = CurrencySymbols::new(&[
    (7u16, "AU$"), (19u16, "R$"), (25u16, "CA$"), (29u16, "CN¥"),
    (43u16, "€"), (46u16, "£"), (54u16, "HK$"), (60u16, "₪"),
    (61u16, "₹"), (67u16, "¥"), (73u16, "₩"), (94u16, "MX$"),
    (102u16, "NZ$"), (132u16, "฿"), (137u16, "₺"), (139u16, "NT$"),
    (143u16, "$"), (147u16, "₫"), (150u16, "FCFA"), (151u16, "EC$"),
    (152u16, "Cg."), (154u16, "F CFA"), (155u16, "CFPF"),
]);

#[rustfmt::skip]
const TR_NUMBER: NumberData = NumberData {
    decimal: ',',
    grouping: '.',
    minus: "-",
    infinity: "∞",
    nan: "NaN",
    percent_sign: "%",
    min_grouping_digits: 1u8,
    currency_decimal: ',',
    currency_grouping: '.',
    percent_positive: "{percent}{number}",
    percent_negative: "{minus}{percent}{number}",
    currency_positive: "{currency}{number}",
    currency_negative: "{minus}{currency}{number}",
    currency_symbols: &TR_NUMBER_CURRENCY_SYMBOLS,
};

#[rustfmt::skip]
const TR_DATE_MONTHS_FORMAT_WIDE: MonthNames = MonthNames::new([
    "Ocak", "Şubat", "Mart", "Nisan",
    "Mayıs", "Haziran", "Temmuz", "Ağustos",
    "Eylül", "Ekim", "Kasım", "Aralık",
]);

#[rustfmt::skip]
const TR_DATE_MONTHS_FORMAT_ABBREVIATED: MonthNames = MonthNames::new([
    "Oca", "Şub", "Mar", "Nis",
    "May", "Haz", "Tem", "Ağu",
    "Eyl", "Eki", "Kas", "Ara",
]);

#[rustfmt::skip]
const TR_DATE_WEEKDAYS_WIDE: WeekdayNames = WeekdayNames::new([
    "Pazar", "Pazartesi", "Salı", "Çarşamba",
    "Perşembe", "Cuma", "Cumartesi",
]);

#[rustfmt::skip]
const TR_DATE_WEEKDAYS_ABBREVIATED: WeekdayNames = WeekdayNames::new([
    "Paz", "Pzt", "Sal", "Çar",
    "Per", "Cum", "Cmt",
]);

#[rustfmt::skip]
const TR_DATE_DATE_PATTERNS: [&str; 4] = ["d'.'MM'.'yyyy", "d' 'MMM' 'yyyy", "d' 'MMMM' 'yyyy", "d' 'MMMM' 'yyyy' 'EEEE"];

#[rustfmt::skip]
const TR_DATE_TIME_PATTERNS: [&str; 4] = ["HH':'mm", "HH':'mm':'ss", "HH':'mm':'ss' 'z", "HH':'mm':'ss' 'zzzz"];

#[rustfmt::skip]
const TR_DATE_DATETIME_PATTERNS: [&str; 4] = ["{date} {time}", "{date} {time}", "{date} {time}", "{date} {time}"];

#[rustfmt::skip]
const TR_DATE: DateData = DateData {
    months_format_wide: TR_DATE_MONTHS_FORMAT_WIDE,
    months_format_abbreviated: TR_DATE_MONTHS_FORMAT_ABBREVIATED,
    months_standalone_wide: TR_DATE_MONTHS_FORMAT_WIDE,
    months_standalone_abbreviated: TR_DATE_MONTHS_FORMAT_ABBREVIATED,
    weekdays_wide: TR_DATE_WEEKDAYS_WIDE,
    weekdays_abbreviated: TR_DATE_WEEKDAYS_ABBREVIATED,
    first_weekday: 1u8,
    am: "ÖÖ",
    pm: "ÖS",
    date_patterns: TR_DATE_DATE_PATTERNS,
    flexible_am: "ÖÖ",
    flexible_pm: "ÖS",
    time_patterns: TR_DATE_TIME_PATTERNS,
    datetime_patterns: TR_DATE_DATETIME_PATTERNS,
};

#[rustfmt::skip]
static TR_NAMES_REGIONS: RegionNames = Names::new("Andorra|Birleşik Arap Emirlikleri|Afganistan|Antigua ve Barbuda|Anguilla|Arnavutluk|Ermenistan|Angola|Antarktika|Arjantin|Amerikan Samoası|Avusturya|Avustralya|Aruba|Åland Adaları|Azerbaycan|Bosna-Hersek|Barbados|Bangladeş|Belçika|Burkina Faso|Bulgaristan|Bahreyn|Burundi|Benin|Saint Barthelemy|Bermuda|Brunei|Bolivya|Karayip Hollandası|\
    Brezilya|Bahamalar|Butan|Bouvet Adası|Botsvana|Belarus|Belize|Kanada|Cocos (Keeling) Adaları|Kongo - Kinşasa|Orta Afrika Cumhuriyeti|Kongo - Brazavil|İsviçre|Côte d’Ivoire|Cook Adaları|Şili|Kamerun|Çin|Kolombiya|Kosta Rika|Küba|Cabo Verde|Curaçao|Christmas Adası|Kıbrıs|Çekya|Almanya|Cibuti|Danimarka|Dominika|Dominik Cumhuriyeti|Cezayir|\
    Ekvador|Estonya|Mısır|Batı Sahra|Eritre|İspanya|Etiyopya|Finlandiya|Fiji|Falkland Adaları|Mikronezya|Faroe Adaları|Fransa|Gabon|Birleşik Krallık|Grenada|Gürcistan|Fransız Guyanası|Guernsey|Gana|Cebelitarık|Grönland|Gambiya|Gine|Guadeloupe|Ekvator Ginesi|Yunanistan|Güney Georgia ve Güney Sandwich Adaları|Guatemala|Guam|Gine-Bissau|Guyana|\
    Çin Hong Kong ÖİB|Heard Adası ve McDonald Adaları|Honduras|Hırvatistan|Haiti|Macaristan|Endonezya|İrlanda|İsrail|Man Adası|Hindistan|Britanya Hint Okyanusu Toprakları|Irak|İran|İzlanda|İtalya|Jersey|Jamaika|Ürdün|Japonya|Kenya|Kırgızistan|Kamboçya|Kiribati|Komorlar|Saint Kitts ve Nevis|Kuzey Kore|Güney Kore|Kuveyt|Cayman Adaları|\
    Kazakistan|Laos|Lübnan|Saint Lucia|Liechtenstein|Sri Lanka|Liberya|Lesotho|Litvanya|Lüksemburg|Letonya|Libya|Fas|Monako|Moldova|Karadağ|Saint Martin|Madagaskar|Marshall Adaları|Kuzey Makedonya|Mali|Myanmar (Burma)|Moğolistan|Çin Makao ÖİB|Kuzey Mariana Adaları|Martinik|Moritanya|Montserrat|Malta|Mauritius|Maldivler|Malavi|Meksika|Malezya|\
    Mozambik|Namibya|Yeni Kaledonya|Nijer|Norfolk Adası|Nijerya|Nikaragua|Hollanda|Norveç|Nepal|Nauru|Niue|Yeni Zelanda|Umman|Panama|Peru|Fransız Polinezyası|Papua Yeni Gine|Filipinler|Pakistan|Polonya|Saint Pierre ve Miquelon|Pitcairn Adaları|Porto Riko|Filistin Bölgeleri|Portekiz|Palau|Paraguay|Katar|Reunion|Romanya|Sırbistan|Rusya|Ruanda|\
    Suudi Arabistan|Solomon Adaları|Seyşeller|Sudan|İsveç|Singapur|Saint Helena|Slovenya|Svalbard ve Jan Mayen|Slovakya|Sierra Leone|San Marino|Senegal|Somali|Surinam|Güney Sudan|Sao Tome ve Principe|El Salvador|Sint Maarten|Suriye|Esvatini|Turks ve Caicos Adaları|Çad|Fransız Güney Toprakları|Togo|Tayland|Tacikistan|Tokelau|Timor-Leste|\
    Türkmenistan|Tunus|Tonga|Türkiye|Trinidad ve Tobago|Tuvalu|Tayvan|Tanzanya|Ukrayna|Uganda|ABD Küçük Harici Adaları|Amerika Birleşik Devletleri|Uruguay|Özbekistan|Vatikan|Saint Vincent ve Grenadinler|Venezuela|Britanya Virjin Adaları|ABD Virjin Adaları|Vietnam|Vanuatu|Wallis ve Futuna|Samoa|Yemen|Mayotte|Güney Afrika|Zambiya|Zimbabve");

#[rustfmt::skip]
static TR_NAMES_LANGUAGES: LanguageNames = Names::new("Afar|Abhazca|Avestçe|Afrikaanca|Akan|Amharca|Aragonca|Arapça|Assamca|Avar dili|Aymara|Azerbaycan dili|Başkırtça|Belarusça|Bulgarca|Arayanice|Bislama|Bambara|Bengalce|Tibetçe|Bretonca|Boşnakça|Katalanca|Çeçence|Çamorro dili|Korsikaca|Krice|Çekçe|Kilise Slavcası|Çuvaşça|Galce|Danca|Almanca|Divehi dili|Dzongkha|Ewe|Yunanca|İngilizce|\
    Esperanto|İspanyolca|Estonca|Baskça|Farsça|Fula dili|Fince|Fiji dili|Faroe dili|Fransızca|Batı Frizcesi|İrlandaca|İskoç Gaelcesi|Galiçyaca|Guarani dili|Güceratça|Man dili|Hausa dili|İbranice|Hintçe|Hiri Motu|Hırvatça|Haiti Kreyolu|Macarca|Ermenice|Herero dili|İnterlingua|Endonezce|Interlingue|İbo dili|Sichuan Yi|İnyupikçe|Endonezce|Ido|\
    İzlandaca|İtalyanca|İnuktitut dili|İbranice|Japonca|Yidiş|Cava dili|Cava dili|Gürcüce|Kongo dili|Kikuyu|Kuanyama|Kazakça|Grönland dili|Khmer dili|Kannada dili|Korece|Kanuri dili|Keşmir dili|Kürtçe|Komi|Kernevekçe|Kırgızca|Latince|Lüksemburgca|Ganda|Limburgca|Lingala|Lao dili|Litvanca|Luba-Katanga|Letonca|Malgaşça|Marshall Adaları dili|\
    Maori dili|Makedonca|Malayalam dili|Moğolca|Rumence|Marathi dili|Malayca|Maltaca|Birman dili|Nauru dili|Norveççe Bokmål|Kuzey Ndebele|Nepalce|Ndonga|Felemenkçe|Norveççe Nynorsk|Norveççe|Güney Ndebele|Navaho dili|Nyanja|Oksitan dili|Ojibva dili|Oromo dili|Oriya dili|Osetçe|Pencapça|Pali|Lehçe|Peştuca|Portekizce|Keçuva dili|Romanşça|\
    Kirundi|Rumence|Rusça|Kinyarwanda|Sanskrit|Sardunya dili|Sindhi dili|Kuzey Laponcası|Sango|Sırpça (Latin)|Sinhali dili|Slovakça|Slovence|Samoa dili|Şona dili|Somalice|Arnavutça|Sırpça|Sisvati|Güney Sotho dili|Sunda dili|İsveççe|Svahili dili|Tamilce|Telugu dili|Tacikçe|Tayca|Tigrinya dili|Türkmence|Filipince|Setsvana|Tonga dili|Türkçe|\
    Tsonga|Tatarca|Akan|Tahiti dili|Uygurca|Ukraynaca|Urduca|Özbekçe|Venda dili|Vietnamca|Volapük|Valonca|Volofça|Zosa dili|Yidiş|Yorubaca|Zhuangca|Çince|Zuluca");

#[rustfmt::skip]
static TR_NAMES_CURRENCIES: CurrencyNames = Names::new("Birleşik Arap Emirlikleri dirhemi|Afganistan afganisi|Arnavutluk leki|Ermenistan dramı|Hollanda Antilleri guldeni|Angola kvanzası|Arjantin pesosu|Avustralya doları|Aruba florini|Azerbaycan manatı|Konvertibl Bosna Hersek markı|Barbados doları|Bangladeş takası|Bulgar levası|Bahreyn dinarı|Burundi frangı|Bermuda doları|Brunei doları|\
    Bolivya bolivyanosu|Brezilya reali|Bahama doları|Butan ngultrumu|Botsvana pulası|Belarus rublesi|Belize doları|Kanada doları|Kongo frangı|İsviçre frangı|Şili pesosu|Çin yuanı|Kolombiya pesosu|Kosta Rika kolonu|Konvertibl Küba pesosu|Küba pesosu|Cape Verde esküdosu|Çek korunası|Cibuti frangı|Danimarka kronu|Dominik pesosu|Cezayir dinarı|\
    Mısır lirası|Eritre nakfası|Etiyopya birri|Euro|Fiji doları|Falkland Adaları lirası|İngiliz sterlini|Gürcistan larisi|Gana sedisi|Cebelitarık lirası|Gambiya dalasisi|Gine frangı|Guatemala quetzalı|Guyana doları|Hong Kong doları|Honduras lempirası|Hırvatistan kunası|Haiti gurdu|Macar forinti|Endonezya rupisi|Yeni İsrail şekeli|\
    Hindistan rupisi|Irak dinarı|İran riyali|İzlanda kronu|Jamaika doları|Ürdün dinarı|Japon yeni|Kenya şilini|Kırgızistan somu|Kamboçya rieli|Komorlar frangı|Kuzey Kore wonu|Güney Kore wonu|Kuveyt dinarı|Cayman Adaları doları|Kazakistan tengesi|Laos kipi|Lübnan lirası|Sri Lanka rupisi|Liberya doları|Lesotho lotisi|Libya dinarı|Fas dirhemi|\
    Moldova leyi|Madagaskar ariarisi|Makedonya dinarı|Myanmar kyatı|Moğolistan tugriki|Makao patakası|Moritanya ugiyası|Mauritius rupisi|Maldiv rufiyaası|Malavi kvaçası|Meksika pesosu|Malezya ringgiti|Mozambik metikali|Namibya doları|Nijerya nairası|Nikaragua kordobası|Norveç kronu|Nepal rupisi|Yeni Zelanda doları|Umman riyali|\
    Panama balboası|Peru solü|Papua Yeni Gine kinası|Filipinler pesosu|Pakistan rupisi|Polonya zlotisi|Paraguay guaranisi|Katar riyali|Romen leyi|Sırp dinarı|Rus rublesi|Ruanda frangı|Suudi Arabistan riyali|Solomon Adaları doları|Seyşeller rupisi|Sudan lirası|İsveç kronu|Singapur doları|Saint Helena lirası|Sierra Leone leonesi|\
    Sierra Leone leonesi (1964–2022)|Somali şilini|Surinam doları|Güney Sudan lirası|Sao Tome ve Principe dobrası|El Salvador Kolonu|Suriye lirası|Svaziland lilangenisi|Tayland bahtı|Tacikistan somonisi|Türkmenistan manatı|Tunus dinarı|Tonga paʻangası|Türk lirası|Trinidad ve Tobago doları|Yeni Tayvan doları|Tanzanya şilini|Ukrayna grivnası|\
    Uganda şilini|ABD doları|Uruguay pesosu|Özbekistan somu|Venezuela bolivarı|Vietnam dongu|Vanuatu vatusu|Samoa talası|Orta Afrika CFA frangı|Doğu Karayip doları|Karayip guldeni|Özel Çekme Hakkı (SDR)|Batı Afrika CFA frangı|CFP frangı|Sucre|Yemen riyali|Güney Afrika randı|Zambiya kvaçası|Zimbabve altını|Zimbabve Doları (2009)");

#[rustfmt::skip]
static TR_NAMES_LANGUAGE_DIALECTS: LocaleNames = Names::new("Bulgarca (Bulgaristan)|Katalanca (İspanya)|Çekçe (Çekya)|Danca (Danimarka)|Avusturya Almancası|İsviçre Yüksek Almancası|Almanca (Almanya)|Yunanca (Yunanistan)|İngiliz İngilizcesi|Amerikan İngilizcesi|Avrupa İspanyolcası|Meksika İspanyolcası|İspanyolca (Amerika Birleşik Devletleri)|Estonca (Estonya)|Fince (Finlandiya)|Fransızca (Belçika)|\
    Kanada Fransızcası|İsviçre Fransızcası|Fransızca (Fransa)|İrlandaca (İrlanda)|Hırvatça (Hırvatistan)|Macarca (Macaristan)|İzlandaca (İzlanda)|İtalyanca (İsviçre)|İtalyanca (İtalya)|Japonca (Japonya)|Litvanca (Litvanya)|Letonca (Letonya)|Maltaca (Malta)|Norveççe Bokmål (Norveç)|Flamanca|Felemenkçe (Hollanda)|Lehçe (Polonya)|\
    Brezilya Portekizcesi|Avrupa Portekizcesi|Rumence (Romanya)|Rusça (Rusya)|Slovakça (Slovakya)|Slovence (Slovenya)|Sırpça (Kiril, Sırbistan)|Sırpça (Latin)|İsveççe (İsveç)|Türkçe (Türkiye)|Ukraynaca (Ukrayna)|Çince (Çin Hong Kong ÖİB)|Basitleştirilmiş Çince|Çince (Basitleştirilmiş, Çin)|Geleneksel Çince|\
    Çince (Geleneksel, Çin Hong Kong ÖİB)|Çince (Geleneksel, Çin Makao ÖİB)|Çince (Geleneksel, Tayvan)|Çince (Çin Makao ÖİB)|Çince (Tayvan)");

#[rustfmt::skip]
static TR_NAMES_ZONES: ZoneNames = Names::new("Greenwich Ortalama Saati|Greenwich Ortalama Saati|Doğu Afrika Saati|Orta Avrupa Standart Saati|Doğu Afrika Saati|Greenwich Ortalama Saati|Batı Afrika Saati|Greenwich Ortalama Saati|Greenwich Ortalama Saati|Orta Afrika Saati|Batı Afrika Saati|Orta Afrika Saati|Doğu Avrupa Saati|Fas Saati|Orta Avrupa Saati|Greenwich Ortalama Saati|\
    Greenwich Ortalama Saati|Doğu Afrika Saati|Doğu Afrika Saati|Batı Afrika Saati|Batı Sahra Saati|Greenwich Ortalama Saati|Orta Afrika Saati|Orta Afrika Saati|Güney Afrika Standart Saati|Orta Afrika Saati|Doğu Afrika Saati|Orta Afrika Saati|Orta Afrika Saati|Batı Afrika Saati|Batı Afrika Saati|Batı Afrika Saati|Greenwich Ortalama Saati|\
    Batı Afrika Saati|Orta Afrika Saati|Orta Afrika Saati|Batı Afrika Saati|Orta Afrika Saati|Güney Afrika Standart Saati|Güney Afrika Standart Saati|Doğu Afrika Saati|Greenwich Ortalama Saati|Doğu Afrika Saati|Batı Afrika Saati|Batı Afrika Saati|Greenwich Ortalama Saati|Greenwich Ortalama Saati|Batı Afrika Saati|Greenwich Ortalama Saati|\
    Doğu Avrupa Standart Saati|Orta Avrupa Standart Saati|Orta Afrika Saati|Hawaii-Aleut Saati|Alaska Saati|Atlantik Standart Saati|Atlantik Standart Saati|Brasilia Standart Saati|Arjantin Standart Saati|Arjantin Standart Saati|Arjantin Standart Saati|Arjantin Standart Saati|Arjantin Standart Saati|Arjantin Standart Saati|\
    Arjantin Standart Saati|Atlantik Standart Saati|Paraguay Saati|Brasilia Standart Saati|Kuzey Amerika Merkezi Standart Saati|Atlantik Standart Saati|Brasilia Standart Saati|Kuzey Amerika Merkezi Standart Saati|Atlantik Standart Saati|Amazon Standart Saati|Kolombiya Standart Saati|Kuzey Amerika Dağ Saati|Arjantin Standart Saati|\
    Kuzey Amerika Dağ Saati|Amazon Standart Saati|Kuzey Amerika Doğu Standart Saati|Venezuela Saati|Arjantin Standart Saati|Fransız Guyanası Saati|Kuzey Amerika Doğu Standart Saati|Kuzey Amerika Merkezi Saati|Kuzey Amerika Merkezi Standart Saati|Kuzey Amerika Dağ Saati|Kuzey Amerika Doğu Standart Saati|Arjantin Standart Saati|\
    Kuzey Amerika Merkezi Standart Saati|Şili Saati|Kuzey Amerika Dağ Standart Saati|Amazon Standart Saati|Atlantik Standart Saati|Greenwich Ortalama Saati|Yukon Saati|Kuzey Amerika Dağ Standart Saati|Kuzey Amerika Dağ Saati|Kuzey Amerika Doğu Saati|Atlantik Standart Saati|Kuzey Amerika Dağ Saati|Acre Standart Saati|\
    Kuzey Amerika Merkezi Standart Saati|Kuzey Amerika Dağ Standart Saati|Brasilia Standart Saati|Atlantik Saati|Batı Grönland Saati|Atlantik Saati|Kuzey Amerika Doğu Saati|Atlantik Standart Saati|Atlantik Standart Saati|Kuzey Amerika Merkezi Standart Saati|Ekvador Saati|Guyana Saati|Atlantik Saati|Küba Saati|\
    Meksika Pasifik Kıyısı Standart Saati|Kuzey Amerika Merkezi Saati|Kuzey Amerika Doğu Saati|Kuzey Amerika Doğu Saati|Kuzey Amerika Merkezi Saati|Kuzey Amerika Doğu Saati|Kuzey Amerika Doğu Saati|Kuzey Amerika Doğu Saati|Kuzey Amerika Doğu Saati|Kuzey Amerika Dağ Saati|Kuzey Amerika Doğu Saati|Kuzey Amerika Doğu Standart Saati|\
    Arjantin Standart Saati|Alaska Saati|Kuzey Amerika Doğu Saati|Atlantik Standart Saati|Bolivya Saati|Peru Standart Saati|Kuzey Amerika Pasifik Saati|Kuzey Amerika Doğu Saati|Atlantik Standart Saati|Brasilia Standart Saati|Kuzey Amerika Merkezi Standart Saati|Amazon Standart Saati|Atlantik Standart Saati|Atlantik Standart Saati|\
    Kuzey Amerika Merkezi Saati|Meksika Pasifik Kıyısı Standart Saati|Arjantin Standart Saati|Kuzey Amerika Merkezi Saati|Kuzey Amerika Merkezi Standart Saati|Alaska Saati|Kuzey Amerika Merkezi Standart Saati|Saint Pierre ve Miquelon Saati|Atlantik Saati|Kuzey Amerika Merkezi Standart Saati|Uruguay Standart Saati|Atlantik Standart Saati|\
    Kuzey Amerika Doğu Saati|Kuzey Amerika Doğu Saati|Alaska Saati|Fernando de Noronha Standart Saati|Kuzey Amerika Merkezi Saati|Kuzey Amerika Merkezi Saati|Kuzey Amerika Merkezi Saati|Kuzey Amerika Merkezi Saati|Kuzey Amerika Doğu Standart Saati|Surinam Saati|Kuzey Amerika Dağ Standart Saati|Kuzey Amerika Doğu Saati|Atlantik Standart Saati|\
    Amazon Standart Saati|Atlantik Standart Saati|Punta Arenas Saati|Kuzey Amerika Merkezi Saati|Brasilia Standart Saati|Kuzey Amerika Merkezi Standart Saati|Kuzey Amerika Merkezi Saati|Acre Standart Saati|Brasilia Standart Saati|Şili Saati|Atlantik Standart Saati|Brasilia Standart Saati|Doğu Grönland Saati|Alaska Saati|\
    Atlantik Standart Saati|Newfoundland Saati|Atlantik Standart Saati|Atlantik Standart Saati|Atlantik Standart Saati|Atlantik Standart Saati|Kuzey Amerika Merkezi Standart Saati|Kuzey Amerika Merkezi Standart Saati|Atlantik Saati|Kuzey Amerika Pasifik Saati|Kuzey Amerika Doğu Saati|Atlantik Standart Saati|Kuzey Amerika Pasifik Saati|\
    Yukon Saati|Kuzey Amerika Merkezi Saati|Alaska Saati|Batı Avustralya Standart Saati|Davis Saati|Dumont-d’Urville Saati|Doğu Avustralya Saati|Mawson Saati|Yeni Zelanda Saati|Palmer Saati|Rothera Saati|Showa Saati|Troll Saati|Vostok Saati|Orta Avrupa Saati|Arabistan Standart Saati|Doğu Kazakistan Saati|Ürdün Saati|\
    Petropavlovsk-Kamçatski Standart Saati|Batı Kazakistan Saati|Batı Kazakistan Saati|Türkmenistan Standart Saati|Batı Kazakistan Saati|Arabistan Standart Saati|Arabistan Standart Saati|Azerbaycan Standart Saati|Hindiçin Saati|Krasnoyarsk Standart Saati|Doğu Avrupa Saati|Kırgızistan Saati|Brunei Darü’s-Selam Saati|Hindistan Standart Saati|\
    Yakutsk Standart Saati|Hindistan Standart Saati|Suriye Saati|Bangladeş Standart Saati|Doğu Timor Saati|Körfez Saati|Tacikistan Saati|Doğu Avrupa Saati|Doğu Avrupa Saati|Doğu Avrupa Saati|Hong Kong Standart Saati|Hovd Standart Saati|İrkutsk Standart Saati|Batı Endonezya Saati|Doğu Endonezya Saati|İsrail Saati|Afganistan Saati|\
    Petropavlovsk-Kamçatski Standart Saati|Pakistan Standart Saati|Nepal Saati|Yakutsk Standart Saati|Krasnoyarsk Standart Saati|Malezya Saati|Malezya Saati|Arabistan Standart Saati|Çin Standart Saati|Magadan Standart Saati|Orta Endonezya Saati|Filipinler Standart Saati|Körfez Saati|Doğu Avrupa Saati|Krasnoyarsk Standart Saati|\
    Krasnoyarsk Standart Saati|Omsk Standart Saati|Batı Kazakistan Saati|Hindiçin Saati|Batı Endonezya Saati|Kore Standart Saati|Arabistan Standart Saati|Doğu Kazakistan Saati|Batı Kazakistan Saati|Myanmar Saati|Arabistan Standart Saati|Hindiçin Saati|Magadan Standart Saati|Özbekistan Standart Saati|Kore Standart Saati|Çin Standart Saati|\
    Singapur Standart Saati|Magadan Standart Saati|Taipei Standart Saati|Özbekistan Standart Saati|Gürcistan Standart Saati|İran Standart Saati|Butan Saati|Japonya Standart Saati|Krasnoyarsk Standart Saati|Ulan Batur Standart Saati|Urumçi Saati|Vladivostok Standart Saati|Hindiçin Saati|Vladivostok Standart Saati|Yakutsk Standart Saati|\
    Yekaterinburg Standart Saati|Ermenistan Standart Saati|Azorlar Saati|Atlantik Saati|Batı Avrupa Saati|Cape Verde Standart Saati|Batı Avrupa Saati|Batı Avrupa Saati|Greenwich Ortalama Saati|Güney Georgia Saati|Greenwich Ortalama Saati|Falkland Adaları Standart Saati|Orta Avustralya Saati|Doğu Avustralya Standart Saati|\
    Orta Avustralya Saati|Orta Avustralya Standart Saati|İç Batı Avustralya Standart Saati|Doğu Avustralya Saati|Doğu Avustralya Standart Saati|Lord Howe Saati|Doğu Avustralya Saati|Batı Avustralya Standart Saati|Doğu Avustralya Saati|Orta Avrupa Saati|Orta Avrupa Saati|Samara Standart Saati|Doğu Avrupa Saati|Orta Avrupa Saati|\
    Orta Avrupa Saati|Orta Avrupa Saati|Orta Avrupa Saati|Doğu Avrupa Saati|Orta Avrupa Saati|Orta Avrupa Saati|Doğu Avrupa Saati|Orta Avrupa Saati|İrlanda Saati|Orta Avrupa Saati|Guernsey Saati|Doğu Avrupa Saati|Man Adası Saati|Türkiye Standart Saati|Jersey Saati|Doğu Avrupa Standart Saati|Doğu Avrupa Saati|Moskova Standart Saati|\
    Batı Avrupa Saati|Orta Avrupa Saati|Birleşik Krallık Saati|Orta Avrupa Saati|Orta Avrupa Saati|Orta Avrupa Saati|Doğu Avrupa Saati|Moskova Standart Saati|Orta Avrupa Saati|Moskova Standart Saati|Orta Avrupa Saati|Orta Avrupa Saati|Orta Avrupa Saati|Orta Avrupa Saati|Doğu Avrupa Saati|Orta Avrupa Saati|Samara Standart Saati|\
    Orta Avrupa Saati|Orta Avrupa Saati|Samara Standart Saati|Moskova Standart Saati|Orta Avrupa Saati|Doğu Avrupa Saati|Orta Avrupa Saati|Doğu Avrupa Saati|Orta Avrupa Saati|Samara Standart Saati|Orta Avrupa Saati|Orta Avrupa Saati|Orta Avrupa Saati|Doğu Avrupa Saati|Moskova Standart Saati|Orta Avrupa Saati|Orta Avrupa Saati|\
    Orta Avrupa Saati|Doğu Afrika Saati|Hint Okyanusu Saati|Christmas Adası Saati|Cocos Adaları Saati|Doğu Afrika Saati|Fransız Güney ve Antarktika Saati|Seyşeller Saati|Maldivler Saati|Mauritius Standart Saati|Doğu Afrika Saati|Reunion Saati|Apia Standart Saati|Yeni Zelanda Saati|Bougainville Saati|Chatham Saati|Paskalya Adası Saati|\
    Vanuatu Standart Saati|Phoenix Adaları Saati|Tokelau Saati|Fiji Standart Saati|Tuvalu Saati|Galapagos Saati|Gambier Saati|Solomon Adaları Saati|Chamorro Saati|Hawaii-Aleut Standart Saati|Line Adaları Saati|Kosrae Saati|Marshall Adaları Saati|Marshall Adaları Saati|Markiz Adaları Saati|Samoa Standart Saati|Nauru Saati|Niue Saati|\
    Norfolk Adası Saati|Yeni Kaledonya Standart Saati|Samoa Standart Saati|Palau Saati|Pitcairn Saati|Ponape Saati|Papua Yeni Gine Saati|Cook Adaları Standart Saati|Chamorro Saati|Tahiti Saati|Gilbert Adaları Saati|Tonga Standart Saati|Chuuk Saati|Wake Adası Saati|Wallis ve Futuna Saati");

#[rustfmt::skip]
const TR_NAMES: NamesData = NamesData {
    regions: &TR_NAMES_REGIONS,
    languages: &TR_NAMES_LANGUAGES,
    currencies: &TR_NAMES_CURRENCIES,
    language_dialects: &TR_NAMES_LANGUAGE_DIALECTS,
    locale_pattern: "{0} ({1})",
    utc_name: "Eş Güdümlü Evrensel Zaman",
    gmt_positive: "GMT+{hour}:{minute}",
    gmt_negative: "GMT-{hour}:{minute}",
    zones: &TR_NAMES_ZONES,
    gmt_zero: "GMT+00:00",
};

#[rustfmt::skip]
const TR_BASE: LocaleData = LocaleData { number: TR_NUMBER, date: TR_DATE, names: TR_NAMES };

#[rustfmt::skip]
pub(super) static TR: LocaleData = TR_BASE;
