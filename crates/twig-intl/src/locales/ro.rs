// Generated from ICU 78.3 (CLDR 48.0); do not edit.

use super::{
    CurrencyNames, CurrencySymbols, DateData, LanguageNames, LocaleData, LocaleNames, MonthNames, Names,
    NamesData, NumberData, RegionNames, WeekdayNames, ZoneNames,
};

#[rustfmt::skip]
static RO_NUMBER_CURRENCY_SYMBOLS: CurrencySymbols = CurrencySymbols::new(&[
    (150u16, "FCFA"), (152u16, "Cg."), (154u16, "F CFA"), (155u16, "CFPF"),
]);

#[rustfmt::skip]
const RO_NUMBER: NumberData = NumberData {
    decimal: ',',
    grouping: '.',
    minus: "-",
    infinity: "∞",
    nan: "NaN",
    percent_sign: "%",
    min_grouping_digits: 1u8,
    currency_decimal: ',',
    currency_grouping: '.',
    percent_positive: "{number} {percent}",
    percent_negative: "{minus}{number} {percent}",
    currency_positive: "{number} {currency}",
    currency_negative: "{minus}{number} {currency}",
    currency_symbols: &RO_NUMBER_CURRENCY_SYMBOLS,
};

#[rustfmt::skip]
const RO_DATE_MONTHS_FORMAT_WIDE: MonthNames = MonthNames::new([
    "ianuarie", "februarie", "martie", "aprilie",
    "mai", "iunie", "iulie", "august",
    "septembrie", "octombrie", "noiembrie", "decembrie",
]);

#[rustfmt::skip]
const RO_DATE_MONTHS_FORMAT_ABBREVIATED: MonthNames = MonthNames::new([
    "ian.", "feb.", "mar.", "apr.",
    "mai", "iun.", "iul.", "aug.",
    "sept.", "oct.", "nov.", "dec.",
]);

#[rustfmt::skip]
const RO_DATE_WEEKDAYS_WIDE: WeekdayNames = WeekdayNames::new([
    "duminică", "luni", "marți", "miercuri",
    "joi", "vineri", "sâmbătă",
]);

#[rustfmt::skip]
const RO_DATE_WEEKDAYS_ABBREVIATED: WeekdayNames = WeekdayNames::new([
    "dum.", "lun.", "mar.", "mie.",
    "joi", "vin.", "sâm.",
]);

#[rustfmt::skip]
const RO_DATE_DATE_PATTERNS: [&str; 4] = ["dd'.'MM'.'yyyy", "d' 'MMM' 'yyyy", "d' 'MMMM' 'yyyy", "EEEE', 'd' 'MMMM' 'yyyy"];

#[rustfmt::skip]
const RO_DATE_TIME_PATTERNS: [&str; 4] = ["HH':'mm", "HH':'mm':'ss", "HH':'mm':'ss' 'z", "HH':'mm':'ss' 'zzzz"];

#[rustfmt::skip]
const RO_DATE_DATETIME_PATTERNS: [&str; 4] = ["{date}, {time}", "{date}, {time}", "{date} la {time}", "{date} la {time}"];

#[rustfmt::skip]
const RO_DATE: DateData = DateData {
    months_format_wide: RO_DATE_MONTHS_FORMAT_WIDE,
    months_format_abbreviated: RO_DATE_MONTHS_FORMAT_ABBREVIATED,
    months_standalone_wide: RO_DATE_MONTHS_FORMAT_WIDE,
    months_standalone_abbreviated: RO_DATE_MONTHS_FORMAT_ABBREVIATED,
    weekdays_wide: RO_DATE_WEEKDAYS_WIDE,
    weekdays_abbreviated: RO_DATE_WEEKDAYS_ABBREVIATED,
    first_weekday: 1u8,
    am: "a.m.",
    pm: "p.m.",
    date_patterns: RO_DATE_DATE_PATTERNS,
    flexible_am: "a.m.",
    flexible_pm: "p.m.",
    time_patterns: RO_DATE_TIME_PATTERNS,
    datetime_patterns: RO_DATE_DATETIME_PATTERNS,
};

#[rustfmt::skip]
static RO_NAMES_REGIONS: RegionNames = Names::new("Andorra|Emiratele Arabe Unite|Afganistan|Antigua și Barbuda|Anguilla|Albania|Armenia|Angola|Antarctica|Argentina|Samoa Americană|Austria|Australia|Aruba|Insulele Åland|Azerbaidjan|Bosnia și Herțegovina|Barbados|Bangladesh|Belgia|Burkina Faso|Bulgaria|Bahrain|Burundi|Benin|Saint-Barthélemy|Bermuda|Brunei|Bolivia|Insulele Caraibe Olandeze|\
    Brazilia|Bahamas|Bhutan|Insula Bouvet|Botswana|Belarus|Belize|Canada|Insulele Cocos (Keeling)|Congo - Kinshasa|Republica Centrafricană|Congo - Brazzaville|Elveția|Côte d’Ivoire|Insulele Cook|Chile|Camerun|China|Columbia|Costa Rica|Cuba|Capul Verde|Curaçao|Insula Christmas|Cipru|Cehia|Germania|Djibouti|Danemarca|Dominica|\
    Republica Dominicană|Algeria|Ecuador|Estonia|Egipt|Sahara Occidentală|Eritreea|Spania|Etiopia|Finlanda|Fiji|Insulele Falkland|Micronezia|Insulele Feroe|Franța|Gabon|Regatul Unit|Grenada|Georgia|Guyana Franceză|Guernsey|Ghana|Gibraltar|Groenlanda|Gambia|Guineea|Guadelupa|Guineea Ecuatorială|Grecia|\
    Georgia de Sud și Insulele Sandwich de Sud|Guatemala|Guam|Guineea-Bissau|Guyana|R.A.S. Hong Kong, China|Insula Heard și Insulele McDonald|Honduras|Croația|Haiti|Ungaria|Indonezia|Irlanda|Israel|Insula Man|India|Teritoriul Britanic din Oceanul Indian|Irak|Iran|Islanda|Italia|Jersey|Jamaica|Iordania|Japonia|Kenya|Kârgâzstan|Cambodgia|\
    Kiribati|Comore|Saint Kitts și Nevis|Coreea de Nord|Coreea de Sud|Kuweit|Insulele Cayman|Kazahstan|Laos|Liban|Sfânta Lucia|Liechtenstein|Sri Lanka|Liberia|Lesotho|Lituania|Luxemburg|Letonia|Libia|Maroc|Monaco|Republica Moldova|Muntenegru|Sfântul Martin|Madagascar|Insulele Marshall|Macedonia de Nord|Mali|Myanmar (Birmania)|Mongolia|\
    R.A.S. Macao, China|Insulele Mariane de Nord|Martinica|Mauritania|Montserrat|Malta|Mauritius|Maldive|Malawi|Mexic|Malaysia|Mozambic|Namibia|Noua Caledonie|Niger|Insula Norfolk|Nigeria|Nicaragua|Țările de Jos|Norvegia|Nepal|Nauru|Niue|Noua Zeelandă|Oman|Panama|Peru|Polinezia Franceză|Papua-Noua Guinee|Filipine|Pakistan|Polonia|\
    Saint-Pierre și Miquelon|Insulele Pitcairn|Puerto Rico|Teritoriile Palestiniene|Portugalia|Palau|Paraguay|Qatar|Réunion|România|Serbia|Rusia|Rwanda|Arabia Saudită|Insulele Solomon|Seychelles|Sudan|Suedia|Singapore|Sfânta Elena|Slovenia|Svalbard și Jan Mayen|Slovacia|Sierra Leone|San Marino|Senegal|Somalia|Suriname|Sudanul de Sud|\
    São Tomé și Príncipe|El Salvador|Sint-Maarten|Siria|Eswatini|Insulele Turks și Caicos|Ciad|Teritoriile Australe și Antarctice Franceze|Togo|Thailanda|Tadjikistan|Tokelau|Timor-Leste|Turkmenistan|Tunisia|Tonga|Turcia|Trinidad și Tobago|Tuvalu|Taiwan|Tanzania|Ucraina|Uganda|Insulele Îndepărtate ale S.U.A.|Statele Unite ale Americii|Uruguay|\
    Uzbekistan|Statul Cetății Vaticanului|Saint Vincent și Grenadinele|Venezuela|Insulele Virgine Britanice|Insulele Virgine Americane|Vietnam|Vanuatu|Wallis și Futuna|Samoa|Yemen|Mayotte|Africa de Sud|Zambia|Zimbabwe");

#[rustfmt::skip]
static RO_NAMES_LANGUAGES: LanguageNames = Names::new("afar|abhază|avestană|afrikaans|akan|amharică|aragoneză|arabă|asameză|avară|aymara|azeră|bașkiră|belarusă|bulgară|bhojpuri|bislama|bambara|bengaleză|tibetană|bretonă|bosniacă|catalană|cecenă|chamorro|corsicană|cree|cehă|slavonă|ciuvașă|galeză|daneză|germană|divehi|dzongkha|ewe|greacă|engleză|esperanto|spaniolă|estonă|bască|persană|fulah|\
    finlandeză|fijiană|feroeză|franceză|frizonă occidentală|irlandeză|gaelică scoțiană|galiciană|guarani|gujarati|manx|hausa|ebraică|hindi|hiri motu|croată|haitiană|maghiară|armeană|herero|interlingua|indoneziană|interlingue|igbo|yi din Sichuan|inupiak|indoneziană|ido|islandeză|italiană|inuktitut|ebraică|japoneză|idiș|javaneză|javaneză|\
    georgiană|congoleză|kikuyu|kuanyama|kazahă|kalaallisut|khmeră|kannada|coreeană|kanuri|cașmiră|kurdă|komi|cornică|kârgâză|latină|luxemburgheză|ganda|limburgheză|lingala|laoțiană|lituaniană|luba-katanga|letonă|malgașă|marshalleză|maori|macedoneană|malayalam|mongolă|română|marathi|malaeză|malteză|birmană|nauru|norvegiană bokmål|\
    ndebele de nord|nepaleză|ndonga|neerlandeză|norvegiană nynorsk|norvegiană|ndebele de sud|navajo|nyanja|occitană|ojibwa|oromo|odia|osetă|punjabi|pali|poloneză|paștună|portugheză|quechua|romanșă|kirundi|română|rusă|kinyarwanda|sanscrită|sardiniană|sindhi|sami de nord|sango|sârbă (latină)|singhaleză|slovacă|slovenă|samoană|shona|somaleză|\
    albaneză|sârbă|swati|sesotho|sundaneză|suedeză|swahili|tamilă|telugu|tadjică|thailandeză|tigrină|turkmenă|filipineză|setswana|tongană|turcă|tsonga|tătară|akan|tahitiană|uigură|ucraineană|urdu|uzbecă|venda|vietnameză|volapuk|valonă|wolof|xhosa|idiș|yoruba|zhuang|chineză|zulu");

#[rustfmt::skip]
static RO_NAMES_CURRENCIES: CurrencyNames = Names::new("dirham din Emiratele Arabe Unite|afgani afgan|lek|dram armenesc|gulden neerlandez antilez|kwanza angoleză|peso argentinian|dolar australian|florin aruban|manat azer|marcă convertibilă|dolar din Barbados|taka din Bangladesh|leva|dinar din Bahrain|franc burundez|dolar din Bermuda|dolar din Brunei|boliviano|real|dolar din Bahamas|\
    ngultrum din Bhutan|pula Botswana|rublă belarusă|dolar din Belize|dolar canadian|franc congolez|franc elvețian|peso chilian|yuan chinezesc|peso columbian|colón costarican|peso cubanez convertibil|peso cubanez|escudo caboverdian|coroană cehă|franc djiboutian|coroană daneză|peso dominican|dinar algerian|liră egipteană|nakfa eritreeană|\
    birr etiopian|euro|dolar fijian|liră din Insulele Falkland|liră sterlină|lari georgian|cedi ghanez|liră din Gibraltar|dalasi din Gambia|franc guineean|quetzal guatemalez|dolar guyanez|dolar din Hong Kong|lempira honduriană|kuna|gourde din Haiti|forint|rupie indoneziană|shekel israelian nou|rupie indiană|dinar irakian|rial iranian|\
    coroană islandeză|dolar jamaican|dinar iordanian|yen japonez|șiling kenyan|som kârgâz|riel cambodgian|franc comorian|won nord-coreean|won sud-coreean|dinar kuweitian|dolar din Insulele Cayman|tenge kazahă|kip laoțian|liră libaneză|rupie srilankeză|dolar liberian|loti lesothian|dinar libian|dirham marocan|leu moldovenesc|ariary malgaș|\
    denar|kyat din Myanmar|tugrik mongol|pataca din Macao|ouguiya mauritană|rupie mauritiană|rufiyaa maldiviană|kwacha malawiană|peso mexican|ringgit malaiezian|metical mozambican|dolar namibian|naira nigeriană|córdoba oro|coroană norvegiană|rupie nepaleză|dolar neozeelandez|rial omanez|balboa panameză|sol|kina din Papua-Noua Guinee|\
    peso filipinez|rupie pakistaneză|zlot|guarani|rial qatarian|leu românesc|dinar sârbesc|rublă rusească|franc rwandez|rial saudit|dolar din Insulele Solomon|rupie seychelleză|liră sudaneză|coroană suedeză|dolar singaporez|liră din Sfânta Elena (Sfânta Elena și Ascension)|leone din Sierra Leone|leone din Sierra Leone (1964—2022)|\
    șiling somalez|dolar surinamez|liră din Sudanul de Sud|dobra din São Tomé și Príncipe|colon El Salvador|liră siriană|lilangeni din Swaziland|baht thailandez|somoni tadjic|manat turkmen|dinar tunisian|pa’anga tongană|liră turcească|dolar din Trinidad și Tobago|dolar nou din Taiwan|șiling tanzanian|grivnă|șiling ugandez|dolar american|\
    peso uruguayan|sum Uzbekistan|bolívar soberano|dong vietnamez|vatu din Vanuatu|tala samoană|franc CFA BEAC|dolar est-caraib|gulden caraib|drepturi speciale de tragere|franc CFA BCEAO|franc CFP|XSU|rial yemenit|rand sud-african|kwacha zambian|Zimbabwe Gold|dolar Zimbabwe (2009)");

#[rustfmt::skip]
static RO_NAMES_LANGUAGE_DIALECTS: LocaleNames = Names::new("bulgară (Bulgaria)|catalană (Spania)|cehă (Cehia)|daneză (Danemarca)|germană (Austria)|germană standard (Elveția)|germană (Germania)|greacă (Grecia)|engleză (Regatul Unit)|engleză (Statele Unite ale Americii)|spaniolă (Europa)|spaniolă (Mexic)|spaniolă (Statele Unite ale Americii)|estonă (Estonia)|finlandeză (Finlanda)|franceză (Belgia)|\
    franceză (Canada)|franceză (Elveția)|franceză (Franța)|irlandeză (Irlanda)|croată (Croația)|maghiară (Ungaria)|islandeză (Islanda)|italiană (Elveția)|italiană (Italia)|japoneză (Japonia)|lituaniană (Lituania)|letonă (Letonia)|malteză (Malta)|norvegiană bokmål (Norvegia)|flamandă|neerlandeză (Țările de Jos)|poloneză (Polonia)|\
    portugheză (Brazilia)|portugheză (Europa)|română (România)|rusă (Rusia)|slovacă (Slovacia)|slovenă (Slovenia)|sârbă (chirilică, Serbia)|sârbă (latină)|suedeză (Suedia)|turcă (Turcia)|ucraineană (Ucraina)|chineză (R.A.S. Hong Kong, China)|chineză simplificată|chineză (simplificată, China)|chineză tradițională|\
    chineză (tradițională, R.A.S. Hong Kong, China)|chineză (tradițională, R.A.S. Macao, China)|chineză (tradițională, Taiwan)|chineză (R.A.S. Macao, China)|chineză (Taiwan)");

#[rustfmt::skip]
static RO_NAMES_ZONES: ZoneNames = Names::new("Ora de Greenwich|Ora de Greenwich|Ora Africii Orientale|Ora standard a Europei Centrale|Ora Africii Orientale|Ora de Greenwich|Ora Africii Occidentale|Ora de Greenwich|Ora de Greenwich|Ora Africii Centrale|Ora Africii Occidentale|Ora Africii Centrale|Ora Europei de Est|Ora din Maroc|Ora Europei Centrale|Ora de Greenwich|Ora de Greenwich|\
    Ora Africii Orientale|Ora Africii Orientale|Ora Africii Occidentale|Ora din Sahara Occidentală|Ora de Greenwich|Ora Africii Centrale|Ora Africii Centrale|Ora Africii Meridionale|Ora Africii Centrale|Ora Africii Orientale|Ora Africii Centrale|Ora Africii Centrale|Ora Africii Occidentale|Ora Africii Occidentale|Ora Africii Occidentale|\
    Ora de Greenwich|Ora Africii Occidentale|Ora Africii Centrale|Ora Africii Centrale|Ora Africii Occidentale|Ora Africii Centrale|Ora Africii Meridionale|Ora Africii Meridionale|Ora Africii Orientale|Ora de Greenwich|Ora Africii Orientale|Ora Africii Occidentale|Ora Africii Occidentale|Ora de Greenwich|Ora de Greenwich|\
    Ora Africii Occidentale|Ora de Greenwich|Ora standard a Europei de Est|Ora standard a Europei Centrale|Ora Africii Centrale|Ora din Hawaii-Aleutine|Ora din Alaska|Ora standard în zona Atlantic nord-americană|Ora standard în zona Atlantic nord-americană|Ora standard a Brasiliei|Ora standard a Argentinei|Ora standard a Argentinei|\
    Ora standard a Argentinei|Ora standard a Argentinei|Ora standard a Argentinei|Ora standard a Argentinei|Ora standard a Argentinei|Ora standard în zona Atlantic nord-americană|Ora din Paraguay|Ora standard a Brasiliei|Ora standard centrală nord-americană|Ora standard în zona Atlantic nord-americană|Ora standard a Brasiliei|\
    Ora standard centrală nord-americană|Ora standard în zona Atlantic nord-americană|Ora standard a Amazonului|Ora standard a Columbiei|Ora zonei montane nord-americane|Ora standard a Argentinei|Ora zonei montane nord-americane|Ora standard a Amazonului|Ora standard orientală nord-americană|Ora Venezuelei|Ora standard a Argentinei|\
    Ora din Guyana Franceză|Ora standard orientală nord-americană|Ora centrală nord-americană|Ora standard centrală nord-americană|Ora zonei montane nord-americane|Ora standard orientală nord-americană|Ora standard a Argentinei|Ora standard centrală nord-americană|Ora din Chile|Ora standard în zona montană nord-americană|\
    Ora standard a Amazonului|Ora standard în zona Atlantic nord-americană|Ora de Greenwich|Ora din Yukon|Ora standard în zona montană nord-americană|Ora zonei montane nord-americane|Ora orientală nord-americană|Ora standard în zona Atlantic nord-americană|Ora zonei montane nord-americane|Ora standard Acre|\
    Ora standard centrală nord-americană|Ora standard în zona montană nord-americană|Ora standard a Brasiliei|Ora zonei Atlantic nord-americane|Ora Groenlandei occidentale|Ora zonei Atlantic nord-americane|Ora orientală nord-americană|Ora standard în zona Atlantic nord-americană|Ora standard în zona Atlantic nord-americană|\
    Ora standard centrală nord-americană|Ora Ecuadorului|Ora din Guyana|Ora zonei Atlantic nord-americane|Ora Cubei|Ora standard a zonei Pacific mexicane|Ora centrală nord-americană|Ora orientală nord-americană|Ora orientală nord-americană|Ora centrală nord-americană|Ora orientală nord-americană|Ora orientală nord-americană|\
    Ora orientală nord-americană|Ora orientală nord-americană|Ora zonei montane nord-americane|Ora orientală nord-americană|Ora standard orientală nord-americană|Ora standard a Argentinei|Ora din Alaska|Ora orientală nord-americană|Ora standard în zona Atlantic nord-americană|Ora Boliviei|Ora standard din Peru|\
    Ora zonei Pacific nord-americane|Ora orientală nord-americană|Ora standard în zona Atlantic nord-americană|Ora standard a Brasiliei|Ora standard centrală nord-americană|Ora standard a Amazonului|Ora standard în zona Atlantic nord-americană|Ora standard în zona Atlantic nord-americană|Ora centrală nord-americană|\
    Ora standard a zonei Pacific mexicane|Ora standard a Argentinei|Ora centrală nord-americană|Ora standard centrală nord-americană|Ora din Alaska|Ora standard centrală nord-americană|Ora din Saint-Pierre și Miquelon|Ora zonei Atlantic nord-americane|Ora standard centrală nord-americană|Ora standard a Uruguayului|\
    Ora standard în zona Atlantic nord-americană|Ora orientală nord-americană|Ora orientală nord-americană|Ora din Alaska|Ora standard din Fernando de Noronha|Ora centrală nord-americană|Ora centrală nord-americană|Ora centrală nord-americană|Ora centrală nord-americană|Ora standard orientală nord-americană|Ora Surinamului|\
    Ora standard în zona montană nord-americană|Ora orientală nord-americană|Ora standard în zona Atlantic nord-americană|Ora standard a Amazonului|Ora standard în zona Atlantic nord-americană|Ora din Punta Arenas|Ora centrală nord-americană|Ora standard a Brasiliei|Ora standard centrală nord-americană|Ora centrală nord-americană|\
    Ora standard Acre|Ora standard a Brasiliei|Ora din Chile|Ora standard în zona Atlantic nord-americană|Ora standard a Brasiliei|Ora Groenlandei orientale|Ora din Alaska|Ora standard în zona Atlantic nord-americană|Ora din Newfoundland|Ora standard în zona Atlantic nord-americană|Ora standard în zona Atlantic nord-americană|\
    Ora standard în zona Atlantic nord-americană|Ora standard în zona Atlantic nord-americană|Ora standard centrală nord-americană|Ora standard centrală nord-americană|Ora zonei Atlantic nord-americane|Ora zonei Pacific nord-americane|Ora orientală nord-americană|Ora standard în zona Atlantic nord-americană|Ora zonei Pacific nord-americane|\
    Ora din Yukon|Ora centrală nord-americană|Ora din Alaska|Ora standard a Australiei Occidentale|Ora din Davis|Ora din Dumont-d’Urville|Ora Australiei Orientale|Ora din Mawson|Ora Noii Zeelande|Ora din Palmer|Ora din Rothera|Ora din Syowa|Ora din Troll|Ora din Vostok|Ora Europei Centrale|Ora standard arabă|Ora din Kazahstanul de Est|\
    Ora din Iordania|Ora standard din Petropavlovsk-Kamciațki|Ora din Kazahstanul de Vest|Ora din Kazahstanul de Vest|Ora standard din Turkmenistan|Ora din Kazahstanul de Vest|Ora standard arabă|Ora standard arabă|Ora standard a Azerbaidjanului|Ora Indochinei|Ora standard din Krasnoiarsk|Ora Europei de Est|Ora din Kârgâzstan|\
    Ora din Brunei Darussalam|Ora Indiei|Ora standard din Iakuțk|Ora Indiei|Ora din Siria|Ora standard din Bangladesh|Ora Timorului de Est|Ora standard a Golfului|Ora din Tadjikistan|Ora Europei de Est|Ora Europei de Est|Ora Europei de Est|Ora standard din Hong Kong|Ora standard din Hovd|Ora standard din Irkuțk|Ora Indoneziei de Vest|\
    Ora Indoneziei de Est|Ora Israelului|Ora Afganistanului|Ora standard din Petropavlovsk-Kamciațki|Ora standard a Pakistanului|Ora Nepalului|Ora standard din Iakuțk|Ora standard din Krasnoiarsk|Ora din Malaysia|Ora din Malaysia|Ora standard arabă|Ora standard a Chinei|Ora standard din Magadan|Ora Indoneziei Centrale|\
    Ora standard din Filipine|Ora standard a Golfului|Ora Europei de Est|Ora standard din Krasnoiarsk|Ora standard din Krasnoiarsk|Ora standard din Omsk|Ora din Kazahstanul de Vest|Ora Indochinei|Ora Indoneziei de Vest|Ora standard a Coreei|Ora standard arabă|Ora din Kazahstanul de Est|Ora din Kazahstanul de Vest|Ora Myanmarului|\
    Ora standard arabă|Ora Indochinei|Ora standard din Magadan|Ora standard din Uzbekistan|Ora standard a Coreei|Ora standard a Chinei|Ora din Singapore|Ora standard din Magadan|Ora standard din Taipei|Ora standard din Uzbekistan|Ora standard a Georgiei|Ora standard a Iranului|Ora Bhutanului|Ora standard a Japoniei|\
    Ora standard din Krasnoiarsk|Ora standard din Ulan Bator|Ora din Ürümqi|Ora standard din Vladivostok|Ora Indochinei|Ora standard din Vladivostok|Ora standard din Iakuțk|Ora standard din Ekaterinburg|Ora standard a Armeniei|Ora din Azore|Ora zonei Atlantic nord-americane|Ora Europei de Vest|Ora standard din Capul Verde|Ora Europei de Vest|\
    Ora Europei de Vest|Ora de Greenwich|Ora Georgiei de Sud|Ora de Greenwich|Ora standard din Insulele Falkland|Ora Australiei Centrale|Ora standard a Australiei Orientale|Ora Australiei Centrale|Ora standard a Australiei Centrale|Ora standard a Australiei Central Occidentale|Ora Australiei Orientale|Ora standard a Australiei Orientale|\
    Ora din Lord Howe|Ora Australiei Orientale|Ora standard a Australiei Occidentale|Ora Australiei Orientale|Ora Europei Centrale|Ora Europei Centrale|Ora standard din Samara|Ora Europei de Est|Ora Europei Centrale|Ora Europei Centrale|Ora Europei Centrale|Ora Europei Centrale|Ora Europei de Est|Ora Europei Centrale|Ora Europei Centrale|\
    Ora Europei de Est|Ora Europei Centrale|Ora din Irlanda|Ora Europei Centrale|Ora din Guernsey|Ora Europei de Est|Ora din Insula Man|Ora din Turcia|Ora din Jersey|Ora standard a Europei de Est|Ora Europei de Est|Ora standard a Moscovei|Ora Europei de Vest|Ora Europei Centrale|Ora din Regatul Unit|Ora Europei Centrale|Ora Europei Centrale|\
    Ora Europei Centrale|Ora Europei de Est|Ora standard a Moscovei|Ora Europei Centrale|Ora standard a Moscovei|Ora Europei Centrale|Ora Europei Centrale|Ora Europei Centrale|Ora Europei Centrale|Ora Europei de Est|Ora Europei Centrale|Ora standard din Samara|Ora Europei Centrale|Ora Europei Centrale|Ora standard din Samara|\
    Ora standard a Moscovei|Ora Europei Centrale|Ora Europei de Est|Ora Europei Centrale|Ora Europei de Est|Ora Europei Centrale|Ora standard din Samara|Ora Europei Centrale|Ora Europei Centrale|Ora Europei Centrale|Ora Europei de Est|Ora standard a Moscovei|Ora Europei Centrale|Ora Europei Centrale|Ora Europei Centrale|Ora Africii Orientale|\
    Ora Oceanului Indian|Ora din Insula Christmas|Ora Insulelor Cocos|Ora Africii Orientale|Ora din Teritoriile Australe și Antarctice Franceze|Ora din Seychelles|Ora din Maldive|Ora standard din Mauritius|Ora Africii Orientale|Ora din Reunion|Ora standard din Samoa|Ora Noii Zeelande|Ora din Bougainville|Ora din Chatham|\
    Ora din Insula Paștelui|Ora standard din Vanuatu|Ora Insulelor Phoenix|Ora din Tokelau|Ora standard din Fiji|Ora din Tuvalu|Ora din Galapagos|Ora din Gambier|Ora Insulelor Solomon|Ora din Chamorro|Ora standard din Hawaii-Aleutine|Ora din Insulele Line|Ora din Kosrae|Ora Insulelor Marshall|Ora Insulelor Marshall|Ora Insulelor Marchize|\
    Ora standard din Samoa|Ora din Nauru|Ora din Niue|Ora Insulei Norfolk|Ora standard a Noii Caledonii|Ora standard din Samoa|Ora din Palau|Ora din Pitcairn|Ora din Ponape|Ora din Papua Noua Guinee|Ora standard a Insulelor Cook|Ora din Chamorro|Ora din Tahiti|Ora Insulelor Gilbert|Ora standard din Tonga|Ora din Chuuk|Ora Insulei Wake|\
    Ora din Wallis și Futuna");

#[rustfmt::skip]
const RO_NAMES: NamesData = NamesData {
    regions: &RO_NAMES_REGIONS,
    languages: &RO_NAMES_LANGUAGES,
    currencies: &RO_NAMES_CURRENCIES,
    language_dialects: &RO_NAMES_LANGUAGE_DIALECTS,
    locale_pattern: "{0} ({1})",
    utc_name: "Timpul universal coordonat",
    gmt_positive: "GMT+{hour}:{minute}",
    gmt_negative: "GMT-{hour}:{minute}",
    zones: &RO_NAMES_ZONES,
    gmt_zero: "GMT+00:00",
};

#[rustfmt::skip]
const RO_BASE: LocaleData = LocaleData { number: RO_NUMBER, date: RO_DATE, names: RO_NAMES };

#[rustfmt::skip]
pub(super) static RO: LocaleData = RO_BASE;
