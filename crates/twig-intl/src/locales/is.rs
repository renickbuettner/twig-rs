// Generated from ICU 78.3 (CLDR 48.0); do not edit.

use super::{
    CurrencyNames, CurrencySymbols, DateData, LanguageNames, LocaleData, LocaleNames, MonthNames, Names,
    NamesData, NumberData, RegionNames, WeekdayNames, ZoneNames,
};

#[rustfmt::skip]
static IS_NUMBER_CURRENCY_SYMBOLS: CurrencySymbols = CurrencySymbols::new(&[
    (29u16, "CN¥"), (54u16, "HK$"), (60u16, "₪"), (64u16, "kr."),
    (67u16, "JP¥"), (150u16, "FCFA"), (151u16, "EC$"), (154u16, "F CFA"),
    (155u16, "CFPF"),
]);

#[rustfmt::skip]
const IS_NUMBER: NumberData = NumberData {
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
    currency_symbols: &IS_NUMBER_CURRENCY_SYMBOLS,
};

#[rustfmt::skip]
const IS_DATE_MONTHS_FORMAT_WIDE: MonthNames = MonthNames::new([
    "janúar", "febrúar", "mars", "apríl",
    "maí", "júní", "júlí", "ágúst",
    "september", "október", "nóvember", "desember",
]);

#[rustfmt::skip]
const IS_DATE_MONTHS_FORMAT_ABBREVIATED: MonthNames = MonthNames::new([
    "jan.", "feb.", "mar.", "apr.",
    "maí", "jún.", "júl.", "ágú.",
    "sep.", "okt.", "nóv.", "des.",
]);

#[rustfmt::skip]
const IS_DATE_WEEKDAYS_WIDE: WeekdayNames = WeekdayNames::new([
    "sunnudagur", "mánudagur", "þriðjudagur", "miðvikudagur",
    "fimmtudagur", "föstudagur", "laugardagur",
]);

#[rustfmt::skip]
const IS_DATE_WEEKDAYS_ABBREVIATED: WeekdayNames = WeekdayNames::new([
    "sun.", "mán.", "þri.", "mið.",
    "fim.", "fös.", "lau.",
]);

#[rustfmt::skip]
const IS_DATE_DATE_PATTERNS: [&str; 4] = ["d'.'M'.'yyyy", "d'. 'MMM' 'yyyy", "d'. 'MMMM' 'yyyy", "EEEE', 'd'. 'MMMM' 'yyyy"];

#[rustfmt::skip]
const IS_DATE_TIME_PATTERNS: [&str; 4] = ["HH':'mm", "HH':'mm':'ss", "HH':'mm':'ss' 'z", "HH':'mm':'ss' 'zzzz"];

#[rustfmt::skip]
const IS_DATE_DATETIME_PATTERNS: [&str; 4] = ["{date}, {time}", "{date}, {time}", "{date} kl. {time}", "{date} kl. {time}"];

#[rustfmt::skip]
const IS_DATE: DateData = DateData {
    months_format_wide: IS_DATE_MONTHS_FORMAT_WIDE,
    months_format_abbreviated: IS_DATE_MONTHS_FORMAT_ABBREVIATED,
    months_standalone_wide: IS_DATE_MONTHS_FORMAT_WIDE,
    months_standalone_abbreviated: IS_DATE_MONTHS_FORMAT_ABBREVIATED,
    weekdays_wide: IS_DATE_WEEKDAYS_WIDE,
    weekdays_abbreviated: IS_DATE_WEEKDAYS_ABBREVIATED,
    first_weekday: 0u8,
    am: "f.h.",
    pm: "e.h.",
    date_patterns: IS_DATE_DATE_PATTERNS,
    flexible_am: "f.h.",
    flexible_pm: "e.h.",
    time_patterns: IS_DATE_TIME_PATTERNS,
    datetime_patterns: IS_DATE_DATETIME_PATTERNS,
};

#[rustfmt::skip]
static IS_NAMES_REGIONS: RegionNames = Names::new("Andorra|Sameinuðu arabísku furstadæmin|Afganistan|Antígva og Barbúda|Angvilla|Albanía|Armenía|Angóla|Suðurskautslandið|Argentína|Bandaríska Samóa|Austurríki|Ástralía|Arúba|Álandseyjar|Aserbaídsjan|Bosnía og Hersegóvína|Barbados|Bangladess|Belgía|Búrkína Fasó|Búlgaría|Barein|Búrúndí|Benín|Sankti Bartólómeusareyjar|Bermúdaeyjar|Brúnei|\
    Bólivía|Karíbahafshluti Hollands|Brasilía|Bahamaeyjar|Bútan|Bouveteyja|Botsvana|Hvíta-Rússland|Belís|Kanada|Kókoseyjar (Keeling)|Kongó-Kinshasa|Mið-Afríkulýðveldið|Kongó-Brazzaville|Sviss|Fílabeinsströndin|Cooks-eyjar|Síle|Kamerún|Kína|Kólumbía|Kostaríka|Kúba|Grænhöfðaeyjar|Curacao|Jólaey|Kýpur|Tékkland|Þýskaland|Djíbútí|Danmörk|Dóminíka|\
    Dóminíska lýðveldið|Alsír|Ekvador|Eistland|Egyptaland|Vestur-Sahara|Erítrea|Spánn|Eþíópía|Finnland|Fídjíeyjar|Falklandseyjar|Míkrónesía|Færeyjar|Frakkland|Gabon|Bretland|Grenada|Georgía|Franska Gvæjana|Guernsey|Gana|Gíbraltar|Grænland|Gambía|Gínea|Gvadelúpeyjar|Miðbaugs-Gínea|Grikkland|Suður-Georgía og Suður-Sandvíkureyjar|Gvatemala|Gvam|\
    Gínea-Bissá|Gvæjana|sérstjórnarsvæðið Hong Kong|Heard og McDonaldseyjar|Hondúras|Króatía|Haítí|Ungverjaland|Indónesía|Írland|Ísrael|Mön|Indland|Bresku Indlandshafseyjar|Írak|Íran|Ísland|Ítalía|Jersey|Jamaíka|Jórdanía|Japan|Kenía|Kirgistan|Kambódía|Kíribatí|Kómoreyjar|Sankti Kitts og Nevis|Norður-Kórea|Suður-Kórea|Kúveit|Caymaneyjar|\
    Kasakstan|Laos|Líbanon|Sankti Lúsía|Liechtenstein|Srí Lanka|Líbería|Lesótó|Litháen|Lúxemborg|Lettland|Líbía|Marokkó|Mónakó|Moldóva|Svartfjallaland|Saint-Martin|Madagaskar|Marshalleyjar|Norður-Makedónía|Malí|Mjanmar (Búrma)|Mongólía|sérstjórnarsvæðið Makaó|Norður-Maríanaeyjar|Martiník|Máritanía|Montserrat|Malta|Máritíus|Maldíveyjar|Malaví|\
    Mexíkó|Malasía|Mósambík|Namibía|Nýja-Kaledónía|Níger|Norfolkeyja|Nígería|Níkaragva|Holland|Noregur|Nepal|Nárú|Niue|Nýja-Sjáland|Óman|Panama|Perú|Franska Pólýnesía|Papúa Nýja-Gínea|Filippseyjar|Pakistan|Pólland|Sankti Pierre og Miquelon|Pitcairn-eyjar|Púertó Ríkó|Heimastjórnarsvæði Palestínumanna|Portúgal|Palá|Paragvæ|Katar|Réunion|\
    Rúmenía|Serbía|Rússland|Rúanda|Sádi-Arabía|Salómonseyjar|Seychelles-eyjar|Súdan|Svíþjóð|Singapúr|Sankti Helena|Slóvenía|Svalbarði og Jan Mayen|Slóvakía|Síerra Leóne|San Marínó|Senegal|Sómalía|Súrínam|Suður-Súdan|Saó Tóme og Prinsípe|El Salvador|Sint Maarten|Sýrland|Esvatíní|Turks- og Caicoseyjar|Tsjad|Frönsku suðlægu landsvæðin|Tógó|\
    Taíland|Tadsíkistan|Tókelá|Tímor-Leste|Túrkmenistan|Túnis|Tonga|Tyrkland|Trínidad og Tóbagó|Túvalú|Taívan|Tansanía|Úkraína|Úganda|Smáeyjar Bandaríkjanna|Bandaríkin|Úrúgvæ|Úsbekistan|Vatíkanið|Sankti Vinsent og Grenadíneyjar|Venesúela|Bresku Jómfrúaeyjar|Bandarísku Jómfrúaeyjar|Víetnam|Vanúatú|Wallis- og Fútúnaeyjar|Samóa|Jemen|Mayotte|\
    Suður-Afríka|Sambía|Simbabve");

#[rustfmt::skip]
static IS_NAMES_LANGUAGES: LanguageNames = Names::new("afár|abkasíska|avestíska|afríkanska|akan|amharíska|aragonska|arabíska|assamska|avaríska|aímara|aserska|baskír|hvítrússneska|búlgarska|bojpúrí|bíslama|bambara|bengalska|tíbeska|bretónska|bosníska|katalónska|tsjetsjenska|kamorró|korsíska|krí|tékkneska|kirkjuslavneska|sjúvas|velska|danska|þýska|dívehí|dsongka|ewe|gríska|enska|esperantó|\
    spænska|eistneska|baskneska|persneska|fúla|finnska|fídjeyska|færeyska|franska|vesturfrísneska|írska|skosk gelíska|galisíska|gvaraní|gújaratí|manska|hása|hebreska|hindí|hírímótú|króatíska|haítíska|ungverska|armenska|hereró|interlingua|indónesíska|interlingve|ígbó|sísúanjí|ínúpíak|indónesíska|ídó|íslenska|ítalska|inúktitút|hebreska|\
    japanska|jiddíska|javanska|javanska|georgíska|kongóska|kíkújú|kúanjama|kasakska|grænlenska|kmer|kannada|kóreska|kanúrí|kasmírska|kúrdíska|komíska|kornbreska|kirgiska|latína|lúxemborgíska|ganda|limbúrgíska|lingala|laó|litháíska|lúbakatanga|lettneska|malagasíska|marshallska|maorí|makedónska|malajalam|mongólska|rúmenska|maratí|malaíska|\
    maltneska|búrmneska|nárúska|norskt bókmál|norður-ndebele|nepalska|ndonga|hollenska|nýnorska|norska|suðurndebele|navahó|nýanja|oksítaníska|ojibva|oromo|óría|ossetíska|púnjabí|palí|pólska|pastú|portúgalska|kvesjúa|rómanska|rúndí|rúmenska|rússneska|kínjarvanda|sanskrít|sardínska|sindí|norðursamíska|sangó|serbneska (latneskt)|singalíska|\
    slóvakíska|slóvenska|samóska|shona|sómalska|albanska|serbneska|svatí|suðursótó|súndanska|sænska|svahílí|tamílska|telúgú|tadsjikska|taílenska|tígrinja|túrkmenska|filippseyska|tsúana|tongverska|tyrkneska|tsonga|tatarska|akan|tahítíska|úígúr|úkraínska|úrdú|úsbekska|venda|víetnamska|volapyk|vallónska|volof|sósa|jiddíska|jórúba|súang|\
    kínverska|súlú");

#[rustfmt::skip]
static IS_NAMES_CURRENCIES: CurrencyNames = Names::new("arabískt dírham|afgani|albanskt lek|armenskt dramm|hollenskt Antillugyllini|angólsk kvansa|argentínskur pesi|ástralskur dalur|arúbönsk flórína|aserskt manat|skiptanlegt Bosníu og Hersegóvínu-mark|barbadoskur dalur|bangladessk taka|búlgarskt lef|bareinskur denari|búrúndískur franki|Bermúdadalur|brúneiskur dalur|bólivíani|brasilískt ríal|\
    Bahamadalur|bútanskt núltrum|botsvönsk púla|hvítrússnesk rúbla|belískur dalur|Kanadadalur|kongóskur franki|svissneskur franki|síleskur pesi|kínverskt júan|kólumbískur pesi|kostarískt kólon|kúbverskur skiptanlegur pesi|kúbverskur pesi|grænhöfðeyskur skúti|tékknesk króna|djíbútískur franki|dönsk króna|dóminískur pesi|alsírskur denari|\
    egypskt pund|erítresk nakfa|eþíópískt birr|evra|fídjískur dalur|falklenskt pund|sterlingspund|georgískur lari|ganverskur sedi|Gíbraltarspund|gambískur dalasi|Gíneufranki|gvatemalskt kvesal|gvæjanskur dalur|Hong Kong-dalur|hondúrsk lempíra|króatísk kúna|haítískur gúrdi|ungversk fórinta|indónesísk rúpía|nýr ísraelskur sikill|indversk rúpía|\
    írakskur denari|íranskt ríal|íslensk króna|jamaískur dalur|jórdanskur denari|japanskt jen|kenískur skildingur|kirgiskt som|kambódískt ríal|kómoreyskur franki|norðurkóreskt vonn|suðurkóreskt vonn|kúveiskur denari|caymaneyskur dalur|kasakst tengi|laoskt kip|líbanskt pund|srílönsk rúpía|líberískur dalur|lesótóskur lóti|líbískur denari|\
    marokkóskt dírham|moldavískt lei|Madagaskararjari|makedónskur denari|mjanmarskt kjat|mongólskur túríkur|makaósk pataka|márítönsk úgía|máritísk rúpía|maldíveysk rúpía|malavísk kvaka|mexíkóskur pesi|malasískt ringit|mósambískt metikal|namibískur dalur|nígerísk næra|níkarögsk kordóva|norsk króna|nepölsk rúpía|nýsjálenskur dalur|ómanskt ríal|\
    balbói|perúskt sól|papúsk kína|filippseyskur pesi|pakistönsk rúpía|pólskt slot|paragvæskt gvaraní|katarskt ríal|rúmenskt lei|serbneskur denari|rússnesk rúbla|rúandskur franki|sádíarabískt ríal|salómonseyskur dalur|Seychellesrúpía|súdanskt pund|sænsk króna|singapúrskur dalur|helenskt pund|síerraleónsk ljóna|síerraleónsk ljóna (1964—2022)|\
    sómalískur skildingur|Súrínamdalur|suðursúdanskt pund|Saó Tóme og Prinsípe-dóbra|El Salvador Colon|sýrlenskt pund|svasílenskur lílangeni|taílenskt bat|tadsjikskur sómóni|túrkmenskt manat|túniskur denari|Tongapanga|tyrknesk líra|Trínidad og Tóbagó-dalur|taívanskur dalur|tansanískur skildingur|úkraínsk hrinja|úgandskur skildingur|\
    Bandaríkjadalur|úrúgvæskur pesi|úsbekskt súm|venesúelskur bólívari|víetnamskt dong|vanúatúskt vatú|Samóatala|miðafrískur franki|austurkarabískur dalur|Karíbahafsgyllini|Sérstök dráttarréttindi|vesturafrískur franki|pólinesískur franki|XSU|jemenskt ríal|suðurafrískt rand|sambísk kvaka|simbabveskt gold|ZWL");

#[rustfmt::skip]
static IS_NAMES_LANGUAGE_DIALECTS: LocaleNames = Names::new("búlgarska (Búlgaría)|katalónska (Spánn)|tékkneska (Tékkland)|danska (Danmörk)|austurrísk þýska|svissnesk háþýska|þýska (Þýskaland)|gríska (Grikkland)|bresk enska|bandarísk enska|evrópsk spænska|mexíkósk spænska|spænska (Bandaríkin)|eistneska (Eistland)|finnska (Finnland)|franska (Belgía)|kanadísk franska|svissnesk franska|\
    franska (Frakkland)|írska (Írland)|króatíska (Króatía)|ungverska (Ungverjaland)|íslenska (Ísland)|ítalska (Sviss)|ítalska (Ítalía)|japanska (Japan)|litháíska (Litháen)|lettneska (Lettland)|maltneska (Malta)|norskt bókmál (Noregur)|flæmska|hollenska (Holland)|pólska (Pólland)|brasílísk portúgalska|evrópsk portúgalska|rúmenska (Rúmenía)|\
    rússneska (Rússland)|slóvakíska (Slóvakía)|slóvenska (Slóvenía)|serbneska (kyrillískt, Serbía)|serbneska (latneskt)|sænska (Svíþjóð)|tyrkneska (Tyrkland)|úkraínska (Úkraína)|kínverska (sérstjórnarsvæðið Hong Kong)|kínverska (einfölduð)|kínverska (einfaldað, Kína)|kínverska (hefðbundin)|kínverska (hefðbundið, sérstjórnarsvæðið Hong Kong)|\
    kínverska (hefðbundið, sérstjórnarsvæðið Makaó)|kínverska (hefðbundið, Taívan)|kínverska (sérstjórnarsvæðið Makaó)|kínverska (Taívan)");

#[rustfmt::skip]
static IS_NAMES_ZONES: ZoneNames = Names::new("Greenwich-staðaltími|Greenwich-staðaltími|Austur-Afríkutími|Staðaltími í Mið-Evrópu|Austur-Afríkutími|Greenwich-staðaltími|Vestur-Afríkutími|Greenwich-staðaltími|Greenwich-staðaltími|Mið-Afríkutími|Vestur-Afríkutími|Mið-Afríkutími|Austur-Evróputími|Marokkó|Mið-Evróputími|Greenwich-staðaltími|Greenwich-staðaltími|Austur-Afríkutími|\
    Austur-Afríkutími|Vestur-Afríkutími|Vestur-Sahara|Greenwich-staðaltími|Mið-Afríkutími|Mið-Afríkutími|Suður-Afríkutími|Mið-Afríkutími|Austur-Afríkutími|Mið-Afríkutími|Mið-Afríkutími|Vestur-Afríkutími|Vestur-Afríkutími|Vestur-Afríkutími|Greenwich-staðaltími|Vestur-Afríkutími|Mið-Afríkutími|Mið-Afríkutími|Vestur-Afríkutími|Mið-Afríkutími|\
    Suður-Afríkutími|Suður-Afríkutími|Austur-Afríkutími|Greenwich-staðaltími|Austur-Afríkutími|Vestur-Afríkutími|Vestur-Afríkutími|Greenwich-staðaltími|Greenwich-staðaltími|Vestur-Afríkutími|Greenwich-staðaltími|Staðaltími í Austur-Evrópu|Staðaltími í Mið-Evrópu|Mið-Afríkutími|Tími á Havaí og Aleúta|Tími í Alaska|\
    Staðaltími á Atlantshafssvæðinu|Staðaltími á Atlantshafssvæðinu|Staðaltími í Brasilíu|Staðaltími í Argentínu|Staðaltími í Argentínu|Staðaltími í Argentínu|Staðaltími í Argentínu|Staðaltími í Argentínu|Staðaltími í Argentínu|Staðaltími í Argentínu|Staðaltími á Atlantshafssvæðinu|Paragvætími|Staðaltími í Brasilíu|\
    Staðaltími í miðhluta Bandaríkjanna og Kanada|Staðaltími á Atlantshafssvæðinu|Staðaltími í Brasilíu|Staðaltími í miðhluta Bandaríkjanna og Kanada|Staðaltími á Atlantshafssvæðinu|Staðaltími á Amasónsvæðinu|Staðaltími í Kólumbíu|Tími í Klettafjöllum|Staðaltími í Argentínu|Tími í Klettafjöllum|Staðaltími á Amasónsvæðinu|\
    Staðaltími í austurhluta Bandaríkjanna og Kanada|Venesúelatími|Staðaltími í Argentínu|Tími í Frönsku Gvæjana|Staðaltími í austurhluta Bandaríkjanna og Kanada|Tími í miðhluta Bandaríkjanna og Kanada|Staðaltími í miðhluta Bandaríkjanna og Kanada|Tími í Klettafjöllum|Staðaltími í austurhluta Bandaríkjanna og Kanada|Staðaltími í Argentínu|\
    Staðaltími í miðhluta Bandaríkjanna og Kanada|Síletími|Staðaltími í Klettafjöllum|Staðaltími á Amasónsvæðinu|Staðaltími á Atlantshafssvæðinu|Greenwich-staðaltími|Tími í Júkon|Staðaltími í Klettafjöllum|Tími í Klettafjöllum|Tími í austurhluta Bandaríkjanna og Kanada|Staðaltími á Atlantshafssvæðinu|Tími í Klettafjöllum|Eirunepé|\
    Staðaltími í miðhluta Bandaríkjanna og Kanada|Staðaltími í Klettafjöllum|Staðaltími í Brasilíu|Tími á Atlantshafssvæðinu|Vestur-Grænlandstími|Tími á Atlantshafssvæðinu|Tími í austurhluta Bandaríkjanna og Kanada|Staðaltími á Atlantshafssvæðinu|Staðaltími á Atlantshafssvæðinu|Staðaltími í miðhluta Bandaríkjanna og Kanada|Ekvadortími|\
    Gvæjanatími|Tími á Atlantshafssvæðinu|Kúbutími|Staðaltími í Mexíkó á Kyrrahafssvæðinu|Tími í miðhluta Bandaríkjanna og Kanada|Tími í austurhluta Bandaríkjanna og Kanada|Tími í austurhluta Bandaríkjanna og Kanada|Tími í miðhluta Bandaríkjanna og Kanada|Tími í austurhluta Bandaríkjanna og Kanada|Tími í austurhluta Bandaríkjanna og Kanada|\
    Tími í austurhluta Bandaríkjanna og Kanada|Tími í austurhluta Bandaríkjanna og Kanada|Tími í Klettafjöllum|Tími í austurhluta Bandaríkjanna og Kanada|Staðaltími í austurhluta Bandaríkjanna og Kanada|Staðaltími í Argentínu|Tími í Alaska|Tími í austurhluta Bandaríkjanna og Kanada|Staðaltími á Atlantshafssvæðinu|Bólivíutími|\
    Staðaltími í Perú|Tími á Kyrrahafssvæðinu|Tími í austurhluta Bandaríkjanna og Kanada|Staðaltími á Atlantshafssvæðinu|Staðaltími í Brasilíu|Staðaltími í miðhluta Bandaríkjanna og Kanada|Staðaltími á Amasónsvæðinu|Staðaltími á Atlantshafssvæðinu|Staðaltími á Atlantshafssvæðinu|Tími í miðhluta Bandaríkjanna og Kanada|\
    Staðaltími í Mexíkó á Kyrrahafssvæðinu|Staðaltími í Argentínu|Tími í miðhluta Bandaríkjanna og Kanada|Staðaltími í miðhluta Bandaríkjanna og Kanada|Tími í Alaska|Staðaltími í miðhluta Bandaríkjanna og Kanada|Tími á Sankti Pierre og Miquelon|Tími á Atlantshafssvæðinu|Staðaltími í miðhluta Bandaríkjanna og Kanada|Staðaltími í Úrúgvæ|\
    Staðaltími á Atlantshafssvæðinu|Tími í austurhluta Bandaríkjanna og Kanada|Tími í austurhluta Bandaríkjanna og Kanada|Tími í Alaska|Staðaltími í Fernando de Noronha|Tími í miðhluta Bandaríkjanna og Kanada|Tími í miðhluta Bandaríkjanna og Kanada|Tími í miðhluta Bandaríkjanna og Kanada|Tími í miðhluta Bandaríkjanna og Kanada|\
    Staðaltími í austurhluta Bandaríkjanna og Kanada|Súrinamtími|Staðaltími í Klettafjöllum|Tími í austurhluta Bandaríkjanna og Kanada|Staðaltími á Atlantshafssvæðinu|Staðaltími á Amasónsvæðinu|Staðaltími á Atlantshafssvæðinu|Punta Arenas|Tími í miðhluta Bandaríkjanna og Kanada|Staðaltími í Brasilíu|\
    Staðaltími í miðhluta Bandaríkjanna og Kanada|Tími í miðhluta Bandaríkjanna og Kanada|Rio Branco|Staðaltími í Brasilíu|Síletími|Staðaltími á Atlantshafssvæðinu|Staðaltími í Brasilíu|Austur-Grænlandstími|Tími í Alaska|Staðaltími á Atlantshafssvæðinu|Tími á Nýfundnalandi|Staðaltími á Atlantshafssvæðinu|Staðaltími á Atlantshafssvæðinu|\
    Staðaltími á Atlantshafssvæðinu|Staðaltími á Atlantshafssvæðinu|Staðaltími í miðhluta Bandaríkjanna og Kanada|Staðaltími í miðhluta Bandaríkjanna og Kanada|Tími á Atlantshafssvæðinu|Tími á Kyrrahafssvæðinu|Tími í austurhluta Bandaríkjanna og Kanada|Staðaltími á Atlantshafssvæðinu|Tími á Kyrrahafssvæðinu|Tími í Júkon|\
    Tími í miðhluta Bandaríkjanna og Kanada|Tími í Alaska|Staðaltími í Vestur-Ástralíu|Davis-tími|Tími á Dumont-d’Urville|Tími í Austur-Ástralíu|Mawson-tími|Tími á Nýja-Sjálandi|Palmer|Rothera-tími|Syowa-tími|Troll|Vostok-tími|Mið-Evróputími|Staðaltími í Arabíu|Tími í Austur-Kasakstan|Jórdanía|Staðaltími í Petropavlovsk-Kamchatski|\
    Tími í Vestur-Kasakstan|Tími í Vestur-Kasakstan|Staðaltími í Túrkmenistan|Tími í Vestur-Kasakstan|Staðaltími í Arabíu|Staðaltími í Arabíu|Staðaltími í Aserbaídsjan|Indókínatími|Staðaltími í Krasnoyarsk|Austur-Evróputími|Kirgistan-tími|Brúneitími|Indlandstími|Staðaltími í Yakutsk|Indlandstími|Sýrland|Staðaltími í Bangladess|\
    Tími á Tímor-Leste|Staðaltími við Persaflóa|Tadsjíkistan-tími|Austur-Evróputími|Austur-Evróputími|Austur-Evróputími|Staðaltími í Hong Kong|Staðaltími í Hovd|Staðaltími í Irkutsk|Vestur-Indónesíutími|Austur-Indónesíutími|Ísraelstími|Afganistantími|Staðaltími í Petropavlovsk-Kamchatski|Staðaltími í Pakistan|Nepaltími|Staðaltími í Yakutsk|\
    Staðaltími í Krasnoyarsk|Malasíutími|Malasíutími|Staðaltími í Arabíu|Staðaltími í Kína|Staðaltími í Magadan|Mið-Indónesíutími|Staðaltími á Filippseyjum|Staðaltími við Persaflóa|Austur-Evróputími|Staðaltími í Krasnoyarsk|Staðaltími í Krasnoyarsk|Staðaltími í Omsk|Tími í Vestur-Kasakstan|Indókínatími|Vestur-Indónesíutími|Staðaltími í Kóreu|\
    Staðaltími í Arabíu|Tími í Austur-Kasakstan|Tími í Vestur-Kasakstan|Mjanmar-tími|Staðaltími í Arabíu|Indókínatími|Staðaltími í Magadan|Staðaltími í Úsbekistan|Staðaltími í Kóreu|Staðaltími í Kína|Singapúrtími|Staðaltími í Magadan|Staðaltími í Taipei|Staðaltími í Úsbekistan|Staðaltími í Georgíu|Staðaltími í Íran|Bútantími|\
    Staðaltími í Japan|Staðaltími í Krasnoyarsk|Staðaltími í Úlan Bator|Ürümqi|Staðaltími í Vladivostok|Indókínatími|Staðaltími í Vladivostok|Staðaltími í Yakutsk|Staðaltími í Yekaterinborg|Staðaltími í Armeníu|Asóreyjatími|Tími á Atlantshafssvæðinu|Vestur-Evróputími|Staðaltími á Grænhöfðaeyjum|Vestur-Evróputími|Vestur-Evróputími|\
    Greenwich-staðaltími|Suður-Georgíutími|Greenwich-staðaltími|Staðaltími á Falklandseyjum|Tími í Mið-Ástralíu|Staðaltími í Austur-Ástralíu|Tími í Mið-Ástralíu|Staðaltími í Mið-Ástralíu|Staðaltími í miðvesturhluta Ástralíu|Tími í Austur-Ástralíu|Staðaltími í Austur-Ástralíu|Tími á Lord Howe-eyju|Tími í Austur-Ástralíu|\
    Staðaltími í Vestur-Ástralíu|Tími í Austur-Ástralíu|Mið-Evróputími|Mið-Evróputími|Staðaltími í Samara|Austur-Evróputími|Mið-Evróputími|Mið-Evróputími|Mið-Evróputími|Mið-Evróputími|Austur-Evróputími|Mið-Evróputími|Mið-Evróputími|Austur-Evróputími|Mið-Evróputími|Írland|Mið-Evróputími|Guernsey|Austur-Evróputími|Mön|Tyrkland|Jersey|\
    Staðaltími í Austur-Evrópu|Austur-Evróputími|Staðaltími í Moskvu|Vestur-Evróputími|Mið-Evróputími|Bretland|Mið-Evróputími|Mið-Evróputími|Mið-Evróputími|Austur-Evróputími|Staðaltími í Moskvu|Mið-Evróputími|Staðaltími í Moskvu|Mið-Evróputími|Mið-Evróputími|Mið-Evróputími|Mið-Evróputími|Austur-Evróputími|Mið-Evróputími|Staðaltími í Samara|\
    Mið-Evróputími|Mið-Evróputími|Staðaltími í Samara|Staðaltími í Moskvu|Mið-Evróputími|Austur-Evróputími|Mið-Evróputími|Austur-Evróputími|Mið-Evróputími|Staðaltími í Samara|Mið-Evróputími|Mið-Evróputími|Mið-Evróputími|Austur-Evróputími|Staðaltími í Moskvu|Mið-Evróputími|Mið-Evróputími|Mið-Evróputími|Austur-Afríkutími|Indlandshafstími|\
    Jólaeyjartími|Kókoseyjatími|Austur-Afríkutími|Tími á frönsku suðurhafssvæðum og Suðurskautslandssvæði|Seychelles-eyjatími|Maldíveyja-tími|Staðaltími á Máritíus|Austur-Afríkutími|Réunion-tími|Staðaltími í Apía|Tími á Nýja-Sjálandi|Bougainville|Chatham-tími|Páskaeyjutími|Staðaltími á Vanúatú|Fönixeyjatími|Tókelá-tími|\
    Staðaltími á Fídjíeyjum|Túvalútími|Galapagos-tími|Gambier-tími|Salómonseyjatími|Chamorro-staðaltími|Staðaltími á Havaí og Aleúta|Línueyja-tími|Kosrae-tími|Tími á Marshall-eyjum|Tími á Marshall-eyjum|Tími á Markgreifafrúreyjum|Staðaltími á Samóa|Nárú-tími|Niue-tími|Tími á Norfolk-eyju|Staðaltími í Nýju-Kaledóníu|Staðaltími á Samóa|\
    Palátími|Pitcairn-tími|Ponape-tími|Tími á Papúa Nýju-Gíneu|Staðaltími á Cooks-eyjum|Chamorro-staðaltími|Tahítí-tími|Tími á Gilbert-eyjum|Staðaltími á Tonga|Chuuk-tími|Tími á Wake-eyju|Tími á Wallis- og Fútúnaeyjum");

#[rustfmt::skip]
const IS_NAMES: NamesData = NamesData {
    regions: &IS_NAMES_REGIONS,
    languages: &IS_NAMES_LANGUAGES,
    currencies: &IS_NAMES_CURRENCIES,
    language_dialects: &IS_NAMES_LANGUAGE_DIALECTS,
    locale_pattern: "{0} ({1})",
    utc_name: "Samræmdur alþjóðlegur tími",
    gmt_positive: "GMT+{hour}:{minute}",
    gmt_negative: "GMT-{hour}:{minute}",
    zones: &IS_NAMES_ZONES,
    gmt_zero: "GMT+00:00",
};

#[rustfmt::skip]
const IS_BASE: LocaleData = LocaleData { number: IS_NUMBER, date: IS_DATE, names: IS_NAMES };

#[rustfmt::skip]
pub(super) static IS: LocaleData = IS_BASE;
