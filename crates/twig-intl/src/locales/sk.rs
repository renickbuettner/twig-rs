// Generated from ICU 78.3 (CLDR 48.0); do not edit.

use super::{
    CurrencyNames, CurrencySymbols, DateData, LanguageNames, LocaleData, LocaleNames, MonthNames, Names,
    NamesData, NumberData, RegionNames, WeekdayNames, ZoneNames,
};

#[rustfmt::skip]
static SK_NUMBER_CURRENCY_SYMBOLS: CurrencySymbols = CurrencySymbols::new(&[
    (43u16, "€"), (60u16, "NIS"), (94u16, "MX$"), (150u16, "FCFA"),
    (151u16, "EC$"), (152u16, "Cg"), (154u16, "F CFA"), (155u16, "CFPF"),
]);

#[rustfmt::skip]
const SK_NUMBER: NumberData = NumberData {
    decimal: ',',
    grouping: ' ',
    minus: "-",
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
    currency_symbols: &SK_NUMBER_CURRENCY_SYMBOLS,
};

#[rustfmt::skip]
const SK_DATE_MONTHS_FORMAT_WIDE: MonthNames = MonthNames::new([
    "januára", "februára", "marca", "apríla",
    "mája", "júna", "júla", "augusta",
    "septembra", "októbra", "novembra", "decembra",
]);

#[rustfmt::skip]
const SK_DATE_MONTHS_FORMAT_ABBREVIATED: MonthNames = MonthNames::new([
    "1", "2", "3", "4",
    "5", "6", "7", "8",
    "9", "10", "11", "12",
]);

#[rustfmt::skip]
const SK_DATE_MONTHS_STANDALONE_WIDE: MonthNames = MonthNames::new([
    "január", "február", "marec", "apríl",
    "máj", "jún", "júl", "august",
    "september", "október", "november", "december",
]);

#[rustfmt::skip]
const SK_DATE_MONTHS_STANDALONE_ABBREVIATED: MonthNames = MonthNames::new([
    "jan", "feb", "mar", "apr",
    "máj", "jún", "júl", "aug",
    "sep", "okt", "nov", "dec",
]);

#[rustfmt::skip]
const SK_DATE_WEEKDAYS_WIDE: WeekdayNames = WeekdayNames::new([
    "nedeľa", "pondelok", "utorok", "streda",
    "štvrtok", "piatok", "sobota",
]);

#[rustfmt::skip]
const SK_DATE_WEEKDAYS_ABBREVIATED: WeekdayNames = WeekdayNames::new([
    "ne", "po", "ut", "st",
    "št", "pi", "so",
]);

#[rustfmt::skip]
const SK_DATE_DATE_PATTERNS: [&str; 4] = ["d'. 'M'. 'yyyy", "d'. 'M'. 'yyyy", "d'. 'MMMM' 'yyyy", "EEEE' 'd'. 'MMMM' 'yyyy"];

#[rustfmt::skip]
const SK_DATE_TIME_PATTERNS: [&str; 4] = ["H':'mm", "H':'mm':'ss", "H':'mm':'ss' 'z", "H':'mm':'ss' 'zzzz"];

#[rustfmt::skip]
const SK_DATE_DATETIME_PATTERNS: [&str; 4] = ["{date} {time}", "{date}, {time}", "{date} o {time}", "{date} o {time}"];

#[rustfmt::skip]
const SK_DATE: DateData = DateData {
    months_format_wide: SK_DATE_MONTHS_FORMAT_WIDE,
    months_format_abbreviated: SK_DATE_MONTHS_FORMAT_ABBREVIATED,
    months_standalone_wide: SK_DATE_MONTHS_STANDALONE_WIDE,
    months_standalone_abbreviated: SK_DATE_MONTHS_STANDALONE_ABBREVIATED,
    weekdays_wide: SK_DATE_WEEKDAYS_WIDE,
    weekdays_abbreviated: SK_DATE_WEEKDAYS_ABBREVIATED,
    first_weekday: 1u8,
    am: "AM",
    pm: "PM",
    date_patterns: SK_DATE_DATE_PATTERNS,
    flexible_am: "AM",
    flexible_pm: "PM",
    time_patterns: SK_DATE_TIME_PATTERNS,
    datetime_patterns: SK_DATE_DATETIME_PATTERNS,
};

#[rustfmt::skip]
static SK_NAMES_REGIONS: RegionNames = Names::new("Andorra|Spojené arabské emiráty|Afganistan|Antigua a Barbuda|Anguilla|Albánsko|Arménsko|Angola|Antarktída|Argentína|Americká Samoa|Rakúsko|Austrália|Aruba|Alandy|Azerbajdžan|Bosna a Hercegovina|Barbados|Bangladéš|Belgicko|Burkina Faso|Bulharsko|Bahrajn|Burundi|Benin|Svätý Bartolomej|Bermudy|Brunej|Bolívia|Karibské Holandsko|Brazília|\
    Bahamy|Bhután|Bouvetov ostrov|Botswana|Bielorusko|Belize|Kanada|Kokosové ostrovy|Konžská demokratická republika|Stredoafrická republika|Konžská republika|Švajčiarsko|Pobrežie Slonoviny|Cookove ostrovy|Čile|Kamerun|Čína|Kolumbia|Kostarika|Kuba|Kapverdy|Curaçao|Vianočný ostrov|Cyprus|Česko|Nemecko|Džibutsko|Dánsko|Dominika|\
    Dominikánska republika|Alžírsko|Ekvádor|Estónsko|Egypt|Západná Sahara|Eritrea|Španielsko|Etiópia|Fínsko|Fidži|Falklandy|Mikronézia|Faerské ostrovy|Francúzsko|Gabon|Spojené kráľovstvo|Grenada|Gruzínsko|Francúzska Guyana|Guernsey|Ghana|Gibraltár|Grónsko|Gambia|Guinea|Guadeloupe|Rovníková Guinea|Grécko|\
    Južná Georgia a Južné Sandwichove ostrovy|Guatemala|Guam|Guinea-Bissau|Guyana|Hongkong – OAO Číny|Heardov ostrov a Macdonaldove ostrovy|Honduras|Chorvátsko|Haiti|Maďarsko|Indonézia|Írsko|Izrael|Ostrov Man|India|Britské indickooceánske územie|Irak|Irán|Island|Taliansko|Jersey|Jamajka|Jordánsko|Japonsko|Keňa|Kirgizsko|Kambodža|Kiribati|\
    Komory|Svätý Krištof a Nevis|Severná Kórea|Južná Kórea|Kuvajt|Kajmanie ostrovy|Kazachstan|Laos|Libanon|Svätá Lucia|Lichtenštajnsko|Srí Lanka|Libéria|Lesotho|Litva|Luxembursko|Lotyšsko|Líbya|Maroko|Monako|Moldavsko|Čierna Hora|Svätý Martin (fr.)|Madagaskar|Marshallove ostrovy|Severné Macedónsko|Mali|Mjanmarsko|Mongolsko|Macao – OAO Číny|\
    Severné Mariány|Martinik|Mauritánia|Montserrat|Malta|Maurícius|Maldivy|Malawi|Mexiko|Malajzia|Mozambik|Namíbia|Nová Kaledónia|Niger|Norfolk|Nigéria|Nikaragua|Holandsko|Nórsko|Nepál|Nauru|Niue|Nový Zéland|Omán|Panama|Peru|Francúzska Polynézia|Papua-Nová Guinea|Filipíny|Pakistan|Poľsko|Saint Pierre a Miquelon|Pitcairnove ostrovy|Portoriko|\
    Palestínske územia|Portugalsko|Palau|Paraguaj|Katar|Réunion|Rumunsko|Srbsko|Rusko|Rwanda|Saudská Arábia|Šalamúnove ostrovy|Seychely|Sudán|Švédsko|Singapur|Svätá Helena|Slovinsko|Svalbard a Jan Mayen|Slovensko|Sierra Leone|San Maríno|Senegal|Somálsko|Surinam|Južný Sudán|Svätý Tomáš a Princov ostrov|Salvádor|Svätý Martin (hol.)|Sýria|\
    Eswatini|Turks a Caicos|Čad|Francúzske južné a antarktické územia|Togo|Thajsko|Tadžikistan|Tokelau|Východný Timor|Turkménsko|Tunisko|Tonga|Turecko|Trinidad a Tobago|Tuvalu|Taiwan|Tanzánia|Ukrajina|Uganda|Menšie odľahlé ostrovy USA|Spojené štáty|Uruguaj|Uzbekistan|Vatikán|Svätý Vincent a Grenadíny|Venezuela|Britské Panenské ostrovy|\
    Americké Panenské ostrovy|Vietnam|Vanuatu|Wallis a Futuna|Samoa|Jemen|Mayotte|Južná Afrika|Zambia|Zimbabwe");

#[rustfmt::skip]
static SK_NAMES_LANGUAGES: LanguageNames = Names::new("afarčina|abcházčina|avestčina|afrikánčina|akančina|amharčina|aragónčina|arabčina|ásamčina|avarčina|aymarčina|azerbajdžančina|baškirčina|bieloruština|bulharčina|bhódžpurčina|bislama|bambarčina|bengálčina|tibetčina|bretónčina|bosniačtina|katalánčina|čečenčina|čamorčina|korzičtina|krí|čeština|cirkevná slovančina|čuvaština|waleština|dánčina|\
    nemčina|maldivčina|dzongkha|eweština|gréčtina|angličtina|esperanto|španielčina|estónčina|baskičtina|perzština|fulbčina|fínčina|fidžijčina|faerčina|francúzština|západná frízština|írčina|škótska gaelčina|galícijčina|guaraníjčina|gudžarátčina|mančina|hauština|hebrejčina|hindčina|hiri motu|chorvátčina|haitská kreolčina|maďarčina|arménčina|\
    herero|interlingua|indonézština|interlingue|igboština|s’čchuanská iovčina|inupik|indonézština|ido|islandčina|taliančina|inuktitut|hebrejčina|japončina|jidiš|jávčina|jávčina|gruzínčina|kongčina|kikujčina|kuaňama|kazaština|grónčina|khmérčina|kannadčina|kórejčina|kanurijčina|kašmírčina|kurdčina|komijčina|kornčina|kirgizština|latinčina|\
    luxemburčina|gandčina|limburčina|lingalčina|laoština|litovčina|lubčina (katanžská)|lotyština|malgaština|marshallčina|maorijčina|macedónčina|malajálamčina|mongolčina|rumunčina|maráthčina|malajčina|maltčina|barmčina|nauruština|nórčina (bokmal)|ndebelčina (severná)|nepálčina|ndonga|holandčina|nórčina (nynorsk)|nórčina|ndebelčina (južná)|\
    navaho|ňandža|okcitánčina|odžibva|oromčina|uríjčina|osetčina|pandžábčina|pálí|poľština|paštčina|portugalčina|kečuánčina|rétorománčina|rundčina|rumunčina|ruština|rwandčina|sanskrit|sardínčina|sindhčina|saamčina (severná)|sango|srbčina (latinka)|sinhalčina|slovenčina|slovinčina|samojčina|šončina|somálčina|albánčina|srbčina|svazijčina|\
    sothčina (južná)|sundčina|švédčina|swahilčina|tamilčina|telugčina|tadžičtina|thajčina|tigriňa|turkménčina|filipínčina|tswančina|tongčina|turečtina|tsongčina|tatárčina|akančina|tahitčina|ujgurčina|ukrajinčina|urdčina|uzbečtina|vendčina|vietnamčina|volapük|valónčina|wolofčina|xhoština|jidiš|jorubčina|čuangčina|čínština|zuluština");

#[rustfmt::skip]
static SK_NAMES_CURRENCIES: CurrencyNames = Names::new("SAE dirham|afganský afgání|albánsky lek|arménsky dram|antilský gulden|angolská kwanza|argentínske peso|austrálsky dolár|arubský gulden|azerbajdžanský manat|bosniansko-hercegovinská konvertibilná marka|barbadoský dolár|bangladéšska taka|bulharský lev|bahrajnský dinár|burundský frank|bermudský dolár|brunejský dolár|bolívijské boliviano|\
    brazílsky real|bahamský dolár|bhutánsky ngultrum|botswanská pula|bieloruský rubeľ|belizský dolár|kanadský dolár|konžský frank|švajčiarsky frank|čilské peso|čínsky jüan|kolumbijské peso|kostarický colón|kubánske konvertibilné peso|kubánske peso|kapverdské escudo|česká koruna|džibutský frank|dánska koruna|dominikánske peso|alžírsky dinár|\
    egyptská libra|eritrejská nakfa|etiópsky birr|euro|fidžijský dolár|falklandská libra|britská libra|gruzínske lari|ghanské cedi|gibraltárska libra|gambijské dalasi|guinejský frank|guatemalský quetzal|guyanský dolár|hongkonský dolár|honduraská lempira|chorvátska kuna|haitské gourde|maďarský forint|indonézska rupia|izraelský šekel|\
    indická rupia|iracký dinár|iránsky rial|islandská koruna|jamajský dolár|jordánsky dinár|japonský jen|kenský šiling|kirgizský som|kambodžský riel|komorský frank|severokórejský won|juhokórejský won|kuvajtský dinár|kajmanský dolár|kazašské tenge|laoský kip|libanonská libra|srílanská rupia|libérijský dolár|lesothský loti|líbyjský dinár|\
    marocký dirham|moldavský lei|malgašský ariary|macedónsky denár|mjanmarský kyat|mongolský tugrik|macajská pataca|mauritánska ouguiya|maurícijská rupia|maldivská rupia|malawijská kwacha|mexické peso|malajzijský ringgit|mozambický metical|namíbijský dolár|nigérijská naira|nikaragujská córdoba|nórska koruna|nepálska rupia|novozélandský dolár|\
    ománsky rial|panamská balboa|peruánsky sol|papuánska kina|filipínske peso|pakistanská rupia|poľský zlotý|paraguajské guaraní|katarský rial|rumunský lei|srbský dinár|ruský rubeľ|rwandský frank|saudskoarabský rial|šalamúnsky dolár|seychelská rupia|sudánska libra|švédska koruna|singapurský dolár|svätohelenská libra|sierraleonský leone|\
    sierraleonský leone (1964 – 2022)|somálsky šiling|surinamský dolár|juhosudánska libra|svätotomášska dobra|salvádorský colón|sýrska libra|svazijský lilangeni|thajský baht|tadžické somoni|turkménsky manat|tuniský dinár|tongská paʻanga|turecká líra|trinidadsko-tobažský dolár|nový taiwanský dolár|tanzánsky šiling|ukrajinská hrivna|\
    ugandský šiling|americký dolár|uruguajské peso|uzbecký sum|venezuelský bolívar|vietnamský dong|vanuatské vatu|samojská tala|stredoafrický frank|východokaribský dolár|karibský gulden|SDR|západoafrický frank|CFP frank|sucre|jemenský rial|juhoafrický rand|zambijská kwacha|zimbabwiansky zlatý|zimbabwiansky dolár (2009)");

#[rustfmt::skip]
static SK_NAMES_LANGUAGE_DIALECTS: LocaleNames = Names::new("bulharčina (Bulharsko)|katalánčina (Španielsko)|čeština (Česko)|dánčina (Dánsko)|nemčina (rakúska)|nemčina (švajčiarska spisovná)|nemčina (Nemecko)|gréčtina (Grécko)|angličtina (britská)|angličtina (americká)|španielčina (európska)|španielčina (mexická)|španielčina (Spojené štáty)|estónčina (Estónsko)|fínčina (Fínsko)|\
    francúzština (Belgicko)|francúzština (kanadská)|francúzština (švajčiarska)|francúzština (Francúzsko)|írčina (Írsko)|chorvátčina (Chorvátsko)|maďarčina (Maďarsko)|islandčina (Island)|taliančina (Švajčiarsko)|taliančina (Taliansko)|japončina (Japonsko)|litovčina (Litva)|lotyština (Lotyšsko)|maltčina (Malta)|nórčina (bokmal) (Nórsko)|\
    flámčina|holandčina (Holandsko)|poľština (Poľsko)|portugalčina (brazílska)|portugalčina (európska)|rumunčina (Rumunsko)|ruština (Rusko)|slovenčina (Slovensko)|slovinčina (Slovinsko)|srbčina (cyrilika, Srbsko)|srbčina (latinka)|švédčina (Švédsko)|turečtina (Turecko)|ukrajinčina (Ukrajina)|čínština (Hongkong – OAO Číny)|\
    čínština (zjednodušená)|čínština (zjednodušené, Čína)|čínština (tradičná)|čínština (tradičné, Hongkong – OAO Číny)|čínština (tradičné, Macao – OAO Číny)|čínština (tradičné, Taiwan)|čínština (Macao – OAO Číny)|čínština (Taiwan)");

#[rustfmt::skip]
static SK_NAMES_ZONES: ZoneNames = Names::new("greenwichský čas|greenwichský čas|východoafrický čas|stredoeurópsky štandardný čas|východoafrický čas|greenwichský čas|západoafrický čas|greenwichský čas|greenwichský čas|stredoafrický čas|západoafrický čas|stredoafrický čas|východoeurópsky čas|časové pásmo Maroko|stredoeurópsky čas|greenwichský čas|greenwichský čas|východoafrický čas|\
    východoafrický čas|západoafrický čas|časové pásmo Západná Sahara|greenwichský čas|stredoafrický čas|stredoafrický čas|juhoafrický čas|stredoafrický čas|východoafrický čas|stredoafrický čas|stredoafrický čas|západoafrický čas|západoafrický čas|západoafrický čas|greenwichský čas|západoafrický čas|stredoafrický čas|stredoafrický čas|\
    západoafrický čas|stredoafrický čas|juhoafrický čas|juhoafrický čas|východoafrický čas|greenwichský čas|východoafrický čas|západoafrický čas|západoafrický čas|greenwichský čas|greenwichský čas|západoafrický čas|greenwichský čas|východoeurópsky štandardný čas|stredoeurópsky štandardný čas|stredoafrický čas|havajsko-aleutský čas|\
    aljašský čas|atlantický štandardný čas|atlantický štandardný čas|brazílsky štandardný čas|argentínsky štandardný čas|argentínsky štandardný čas|argentínsky štandardný čas|argentínsky štandardný čas|argentínsky štandardný čas|argentínsky štandardný čas|argentínsky štandardný čas|atlantický štandardný čas|paraguajský čas|\
    brazílsky štandardný čas|severoamerický centrálny štandardný čas|atlantický štandardný čas|brazílsky štandardný čas|severoamerický centrálny štandardný čas|atlantický štandardný čas|amazonský štandardný čas|kolumbijský štandardný čas|severoamerický horský čas|argentínsky štandardný čas|severoamerický horský čas|amazonský štandardný čas|\
    severoamerický východný štandardný čas|venezuelský čas|argentínsky štandardný čas|francúzskoguyanský čas|severoamerický východný štandardný čas|severoamerický centrálny čas|severoamerický centrálny štandardný čas|severoamerický horský čas|severoamerický východný štandardný čas|argentínsky štandardný čas|\
    severoamerický centrálny štandardný čas|čilský čas|severoamerický horský štandardný čas|amazonský štandardný čas|atlantický štandardný čas|greenwichský čas|yukonský čas|severoamerický horský štandardný čas|severoamerický horský čas|severoamerický východný čas|atlantický štandardný čas|severoamerický horský čas|acrejský štandardný čas|\
    severoamerický centrálny štandardný čas|severoamerický horský štandardný čas|brazílsky štandardný čas|atlantický čas|západogrónsky čas|atlantický čas|severoamerický východný čas|atlantický štandardný čas|atlantický štandardný čas|severoamerický centrálny štandardný čas|ekvádorský čas|guyanský čas|atlantický čas|kubánsky čas|\
    mexický tichomorský štandardný čas|severoamerický centrálny čas|severoamerický východný čas|severoamerický východný čas|severoamerický centrálny čas|severoamerický východný čas|severoamerický východný čas|severoamerický východný čas|severoamerický východný čas|severoamerický horský čas|severoamerický východný čas|\
    severoamerický východný štandardný čas|argentínsky štandardný čas|aljašský čas|severoamerický východný čas|atlantický štandardný čas|bolívijský čas|peruánsky štandardný čas|severoamerický tichomorský čas|severoamerický východný čas|atlantický štandardný čas|brazílsky štandardný čas|severoamerický centrálny štandardný čas|\
    amazonský štandardný čas|atlantický štandardný čas|atlantický štandardný čas|severoamerický centrálny čas|mexický tichomorský štandardný čas|argentínsky štandardný čas|severoamerický centrálny čas|severoamerický centrálny štandardný čas|aljašský čas|severoamerický centrálny štandardný čas|pierre-miquelonský čas|atlantický čas|\
    severoamerický centrálny štandardný čas|uruguajský štandardný čas|atlantický štandardný čas|severoamerický východný čas|severoamerický východný čas|aljašský čas|štandardný čas súostrovia Fernando de Noronha|severoamerický centrálny čas|severoamerický centrálny čas|severoamerický centrálny čas|severoamerický centrálny čas|\
    severoamerický východný štandardný čas|surinamský čas|severoamerický horský štandardný čas|severoamerický východný čas|atlantický štandardný čas|amazonský štandardný čas|atlantický štandardný čas|časové pásmo Punta Arenas|severoamerický centrálny čas|brazílsky štandardný čas|severoamerický centrálny štandardný čas|\
    severoamerický centrálny čas|acrejský štandardný čas|brazílsky štandardný čas|čilský čas|atlantický štandardný čas|brazílsky štandardný čas|východogrónsky čas|aljašský čas|atlantický štandardný čas|newfoundlandský čas|atlantický štandardný čas|atlantický štandardný čas|atlantický štandardný čas|atlantický štandardný čas|\
    severoamerický centrálny štandardný čas|severoamerický centrálny štandardný čas|atlantický čas|severoamerický tichomorský čas|severoamerický východný čas|atlantický štandardný čas|severoamerický tichomorský čas|yukonský čas|severoamerický centrálny čas|aljašský čas|západoaustrálsky štandardný čas|čas Davisovej stanice|\
    čas stanice Dumonta d’Urvillea|východoaustrálsky čas|čas Mawsonovej stanice|novozélandský čas|časové pásmo Palmer|čas Rotherovej stanice|čas stanice Šówa|časové pásmo Troll|čas stanice Vostok|stredoeurópsky čas|arabský štandardný čas|východokazachstanský čas|časové pásmo Jordánsko|Petropavlovsk-Kamčatský štandardný čas|\
    západokazachstanský čas|západokazachstanský čas|turkménsky štandardný čas|západokazachstanský čas|arabský štandardný čas|arabský štandardný čas|azerbajdžanský štandardný čas|indočínsky čas|krasnojarský štandardný čas|východoeurópsky čas|kirgizský čas|brunejský čas|indický čas|jakutský štandardný čas|indický čas|časové pásmo Sýria|\
    bangladéšsky štandardný čas|východotimorský čas|štandardný čas Perzského zálivu|tadžický čas|východoeurópsky čas|východoeurópsky čas|východoeurópsky čas|hongkonský štandardný čas|chovdský štandardný čas|irkutský štandardný čas|západoindonézsky čas|východoindonézsky čas|izraelský čas|afganský čas|Petropavlovsk-Kamčatský štandardný čas|\
    pakistanský štandardný čas|nepálsky čas|jakutský štandardný čas|krasnojarský štandardný čas|malajzijský čas|malajzijský čas|arabský štandardný čas|čínsky štandardný čas|magadanský štandardný čas|stredoindonézsky čas|filipínsky štandardný čas|štandardný čas Perzského zálivu|východoeurópsky čas|krasnojarský štandardný čas|\
    krasnojarský štandardný čas|omský štandardný čas|západokazachstanský čas|indočínsky čas|západoindonézsky čas|kórejský štandardný čas|arabský štandardný čas|východokazachstanský čas|západokazachstanský čas|mjanmarský čas|arabský štandardný čas|indočínsky čas|magadanský štandardný čas|uzbecký štandardný čas|kórejský štandardný čas|\
    čínsky štandardný čas|singapurský štandardný čas|magadanský štandardný čas|tchajpejský štandardný čas|uzbecký štandardný čas|gruzínsky štandardný čas|iránsky štandardný čas|bhutánsky čas|japonský štandardný čas|krasnojarský štandardný čas|ulanbátarský štandardný čas|časové pásmo Urumči|vladivostocký štandardný čas|indočínsky čas|\
    vladivostocký štandardný čas|jakutský štandardný čas|jekaterinburský štandardný čas|arménsky štandardný čas|azorský čas|atlantický čas|západoeurópsky čas|kapverdský štandardný čas|západoeurópsky čas|západoeurópsky čas|greenwichský čas|čas Južnej Georgie|greenwichský čas|falklandský štandardný čas|stredoaustrálsky čas|\
    východoaustrálsky štandardný čas|stredoaustrálsky čas|stredoaustrálsky štandardný čas|stredozápadný austrálsky štandardný čas|východoaustrálsky čas|východoaustrálsky štandardný čas|čas ostrova lorda Howa|východoaustrálsky čas|západoaustrálsky štandardný čas|východoaustrálsky čas|stredoeurópsky čas|stredoeurópsky čas|\
    Samarský štandardný čas|východoeurópsky čas|stredoeurópsky čas|stredoeurópsky čas|stredoeurópsky čas|stredoeurópsky čas|východoeurópsky čas|stredoeurópsky čas|stredoeurópsky čas|východoeurópsky čas|stredoeurópsky čas|časové pásmo Írsko|stredoeurópsky čas|časové pásmo Guernsey|východoeurópsky čas|časové pásmo Ostrov Man|\
    časové pásmo Turecko|časové pásmo Jersey|východoeurópsky štandardný čas|východoeurópsky čas|moskovský štandardný čas|západoeurópsky čas|stredoeurópsky čas|časové pásmo Spojené kráľovstvo|stredoeurópsky čas|stredoeurópsky čas|stredoeurópsky čas|východoeurópsky čas|moskovský štandardný čas|stredoeurópsky čas|moskovský štandardný čas|\
    stredoeurópsky čas|stredoeurópsky čas|stredoeurópsky čas|stredoeurópsky čas|východoeurópsky čas|stredoeurópsky čas|Samarský štandardný čas|stredoeurópsky čas|stredoeurópsky čas|Samarský štandardný čas|moskovský štandardný čas|stredoeurópsky čas|východoeurópsky čas|stredoeurópsky čas|východoeurópsky čas|stredoeurópsky čas|\
    Samarský štandardný čas|stredoeurópsky čas|stredoeurópsky čas|stredoeurópsky čas|východoeurópsky čas|moskovský štandardný čas|stredoeurópsky čas|stredoeurópsky čas|stredoeurópsky čas|východoafrický čas|indickooceánsky čas|čas Vianočného ostrova|čas Kokosových ostrovov|východoafrický čas|čas Francúzskych južných a antarktických území|\
    seychelský čas|maldivský čas|maurícijský štandardný čas|východoafrický čas|réunionský čas|apijský štandardný čas|novozélandský čas|časové pásmo Bougainville|chathamský čas|čas Veľkonočného ostrova|vanuatský štandardný čas|čas Fénixových ostrovov|tokelauský čas|fidžijský štandardný čas|tuvalský čas|galapágsky čas|gambierský čas|\
    čas Šalamúnových ostrovov|chamorrský čas|havajsko-aleutský štandardný čas|čas Rovníkových ostrovov|kosrajský čas|čas Marshallových ostrovov|čas Marshallových ostrovov|markézsky čas|samojský štandardný čas|nauruský čas|niuejský čas|norfolský čas|novokaledónsky štandardný čas|samojský štandardný čas|palauský čas|čas Pitcairnových ostrovov|\
    ponapský čas|čas Papuy-Novej Guiney|štandardný čas Cookových ostrovov|chamorrský čas|tahitský čas|čas Gilbertových ostrovov|tonžský štandardný čas|chuukský čas|čas ostrova Wake|čas ostrovov Wallis a Futuna");

#[rustfmt::skip]
const SK_NAMES: NamesData = NamesData {
    regions: &SK_NAMES_REGIONS,
    languages: &SK_NAMES_LANGUAGES,
    currencies: &SK_NAMES_CURRENCIES,
    language_dialects: &SK_NAMES_LANGUAGE_DIALECTS,
    locale_pattern: "{0} ({1})",
    utc_name: "koordinovaný svetový čas",
    gmt_positive: "GMT+{hour}:{minute}",
    gmt_negative: "GMT-{hour}:{minute}",
    zones: &SK_NAMES_ZONES,
    gmt_zero: "GMT+00:00",
};

#[rustfmt::skip]
const SK_BASE: LocaleData = LocaleData { number: SK_NUMBER, date: SK_DATE, names: SK_NAMES };

#[rustfmt::skip]
pub(super) static SK: LocaleData = SK_BASE;
