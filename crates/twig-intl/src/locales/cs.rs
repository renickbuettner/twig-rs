// Generated from ICU 78.3 (CLDR 48.0); do not edit.

use super::{
    CurrencyNames, CurrencySymbols, DateData, LanguageNames, LocaleData, LocaleNames, MonthNames, Names,
    NamesData, NumberData, RegionNames, WeekdayNames, ZoneNames,
};

#[rustfmt::skip]
static CS_NUMBER_CURRENCY_SYMBOLS: CurrencySymbols = CurrencySymbols::new(&[
    (7u16, "AU$"), (19u16, "R$"), (25u16, "CA$"), (29u16, "CN¥"),
    (35u16, "Kč"), (43u16, "€"), (46u16, "£"), (54u16, "HK$"),
    (67u16, "JP¥"), (73u16, "₩"), (94u16, "MX$"), (102u16, "NZ$"),
    (139u16, "NT$"), (143u16, "US$"), (150u16, "FCFA"), (151u16, "EC$"),
    (152u16, "Cg."), (154u16, "F CFA"), (155u16, "CFPF"),
]);

#[rustfmt::skip]
const CS_NUMBER: NumberData = NumberData {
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
    currency_symbols: &CS_NUMBER_CURRENCY_SYMBOLS,
};

#[rustfmt::skip]
const CS_DATE_MONTHS_FORMAT_WIDE: MonthNames = MonthNames::new([
    "ledna", "února", "března", "dubna",
    "května", "června", "července", "srpna",
    "září", "října", "listopadu", "prosince",
]);

#[rustfmt::skip]
const CS_DATE_MONTHS_FORMAT_ABBREVIATED: MonthNames = MonthNames::new([
    "1", "2", "3", "4",
    "5", "6", "7", "8",
    "9", "10", "11", "12",
]);

#[rustfmt::skip]
const CS_DATE_MONTHS_STANDALONE_WIDE: MonthNames = MonthNames::new([
    "leden", "únor", "březen", "duben",
    "květen", "červen", "červenec", "srpen",
    "září", "říjen", "listopad", "prosinec",
]);

#[rustfmt::skip]
const CS_DATE_MONTHS_STANDALONE_ABBREVIATED: MonthNames = MonthNames::new([
    "led", "úno", "bře", "dub",
    "kvě", "čvn", "čvc", "srp",
    "zář", "říj", "lis", "pro",
]);

#[rustfmt::skip]
const CS_DATE_WEEKDAYS_WIDE: WeekdayNames = WeekdayNames::new([
    "neděle", "pondělí", "úterý", "středa",
    "čtvrtek", "pátek", "sobota",
]);

#[rustfmt::skip]
const CS_DATE_WEEKDAYS_ABBREVIATED: WeekdayNames = WeekdayNames::new([
    "ne", "po", "út", "st",
    "čt", "pá", "so",
]);

#[rustfmt::skip]
const CS_DATE_DATE_PATTERNS: [&str; 4] = ["dd'.'MM'.'yy", "d'. 'M'. 'yyyy", "d'. 'MMMM' 'yyyy", "EEEE' 'd'. 'MMMM' 'yyyy"];

#[rustfmt::skip]
const CS_DATE_TIME_PATTERNS: [&str; 4] = ["H':'mm", "H':'mm':'ss", "H':'mm':'ss' 'z", "H':'mm':'ss', 'zzzz"];

#[rustfmt::skip]
const CS_DATE_DATETIME_PATTERNS: [&str; 4] = ["{date} {time}", "{date} {time}", "{date} v {time}", "{date} v {time}"];

#[rustfmt::skip]
const CS_DATE: DateData = DateData {
    months_format_wide: CS_DATE_MONTHS_FORMAT_WIDE,
    months_format_abbreviated: CS_DATE_MONTHS_FORMAT_ABBREVIATED,
    months_standalone_wide: CS_DATE_MONTHS_STANDALONE_WIDE,
    months_standalone_abbreviated: CS_DATE_MONTHS_STANDALONE_ABBREVIATED,
    weekdays_wide: CS_DATE_WEEKDAYS_WIDE,
    weekdays_abbreviated: CS_DATE_WEEKDAYS_ABBREVIATED,
    first_weekday: 1u8,
    am: "dop.",
    pm: "odp.",
    date_patterns: CS_DATE_DATE_PATTERNS,
    flexible_am: "dop.",
    flexible_pm: "odp.",
    time_patterns: CS_DATE_TIME_PATTERNS,
    datetime_patterns: CS_DATE_DATETIME_PATTERNS,
};

#[rustfmt::skip]
static CS_NAMES_REGIONS: RegionNames = Names::new("Andorra|Spojené arabské emiráty|Afghánistán|Antigua a Barbuda|Anguilla|Albánie|Arménie|Angola|Antarktida|Argentina|Americká Samoa|Rakousko|Austrálie|Aruba|Ålandy|Ázerbájdžán|Bosna a Hercegovina|Barbados|Bangladéš|Belgie|Burkina Faso|Bulharsko|Bahrajn|Burundi|Benin|Svatý Bartoloměj|Bermudy|Brunej|Bolívie|Karibské Nizozemsko|Brazílie|\
    Bahamy|Bhútán|Bouvetův ostrov|Botswana|Bělorusko|Belize|Kanada|Kokosové ostrovy|Kongo – Kinshasa|Středoafrická republika|Kongo – Brazzaville|Švýcarsko|Pobřeží slonoviny|Cookovy ostrovy|Chile|Kamerun|Čína|Kolumbie|Kostarika|Kuba|Kapverdy|Curaçao|Vánoční ostrov|Kypr|Česko|Německo|Džibutsko|Dánsko|Dominika|Dominikánská republika|Alžírsko|\
    Ekvádor|Estonsko|Egypt|Západní Sahara|Eritrea|Španělsko|Etiopie|Finsko|Fidži|Falklandské ostrovy|Mikronésie|Faerské ostrovy|Francie|Gabon|Spojené království|Grenada|Gruzie|Francouzská Guyana|Guernsey|Ghana|Gibraltar|Grónsko|Gambie|Guinea|Guadeloupe|Rovníková Guinea|Řecko|Jižní Georgie a Jižní Sandwichovy ostrovy|Guatemala|Guam|\
    Guinea-Bissau|Guyana|Hongkong – ZAO Číny|Heardův ostrov a McDonaldovy ostrovy|Honduras|Chorvatsko|Haiti|Maďarsko|Indonésie|Irsko|Izrael|Ostrov Man|Indie|Britské indickooceánské území|Irák|Írán|Island|Itálie|Jersey|Jamajka|Jordánsko|Japonsko|Keňa|Kyrgyzstán|Kambodža|Kiribati|Komory|Svatý Kryštof a Nevis|Severní Korea|Jižní Korea|Kuvajt|\
    Kajmanské ostrovy|Kazachstán|Laos|Libanon|Svatá Lucie|Lichtenštejnsko|Srí Lanka|Libérie|Lesotho|Litva|Lucembursko|Lotyšsko|Libye|Maroko|Monako|Moldavsko|Černá Hora|Svatý Martin (Francie)|Madagaskar|Marshallovy ostrovy|Severní Makedonie|Mali|Myanmar (Barma)|Mongolsko|Macao – ZAO Číny|Severní Mariany|Martinik|Mauritánie|Montserrat|Malta|\
    Mauricius|Maledivy|Malawi|Mexiko|Malajsie|Mosambik|Namibie|Nová Kaledonie|Niger|Norfolk|Nigérie|Nikaragua|Nizozemsko|Norsko|Nepál|Nauru|Niue|Nový Zéland|Omán|Panama|Peru|Francouzská Polynésie|Papua-Nová Guinea|Filipíny|Pákistán|Polsko|Saint-Pierre a Miquelon|Pitcairnovy ostrovy|Portoriko|Palestinská území|Portugalsko|Palau|Paraguay|Katar|\
    Réunion|Rumunsko|Srbsko|Rusko|Rwanda|Saúdská Arábie|Šalamounovy ostrovy|Seychely|Súdán|Švédsko|Singapur|Svatá Helena|Slovinsko|Špicberky a Jan Mayen|Slovensko|Sierra Leone|San Marino|Senegal|Somálsko|Surinam|Jižní Súdán|Svatý Tomáš a Princův ostrov|Salvador|Svatý Martin (Nizozemsko)|Sýrie|Eswatini|Turks a Caicos|Čad|\
    Francouzská jižní území|Togo|Thajsko|Tádžikistán|Tokelau|Východní Timor|Turkmenistán|Tunisko|Tonga|Turecko|Trinidad a Tobago|Tuvalu|Tchaj-wan|Tanzanie|Ukrajina|Uganda|Menší odlehlé ostrovy USA|Spojené státy|Uruguay|Uzbekistán|Vatikán|Svatý Vincenc a Grenadiny|Venezuela|Britské Panenské ostrovy|Americké Panenské ostrovy|Vietnam|Vanuatu|\
    Wallis a Futuna|Samoa|Jemen|Mayotte|Jihoafrická republika|Zambie|Zimbabwe");

#[rustfmt::skip]
static CS_NAMES_LANGUAGES: LanguageNames = Names::new("afarština|abcházština|avestánština|afrikánština|akanština|amharština|aragonština|arabština|ásámština|avarština|ajmarština|ázerbájdžánština|baškirština|běloruština|bulharština|bhódžpurština|bislamština|bambarština|bengálština|tibetština|bretonština|bosenština|katalánština|čečenština|čamoro|korsičtina|kríjština|čeština|staroslověnština|\
    čuvaština|velština|dánština|němčina|maledivština|dzongkä|eweština|řečtina|angličtina|esperanto|španělština|estonština|baskičtina|perština|fulbština|finština|fidžijština|faerština|francouzština|fríština (západní)|irština|skotská gaelština|galicijština|guaranština|gudžarátština|manština|hauština|hebrejština|hindština|hiri motu|chorvatština|\
    haitština|maďarština|arménština|hererština|interlingua|indonéština|interlingue|igboština|iština (sečuánská)|inupiakština|indonéština|ido|islandština|italština|inuktitutština|hebrejština|japonština|jidiš|javánština|javánština|gruzínština|konžština|kikujština|kuaňamština|kazaština|grónština|khmérština|kannadština|korejština|kanuri|\
    kašmírština|kurdština|komijština|kornština|kyrgyzština|latina|lucemburština|gandština|limburština|lingalština|laoština|litevština|lubu-katanžština|lotyština|malgaština|maršálština|maorština|makedonština|malajálamština|mongolština|rumunština|maráthština|malajština|maltština|barmština|naurština|norština (bokmål)|ndebele (Zimbabwe)|\
    nepálština|ndondština|nizozemština|norština (nynorsk)|norština|ndebele (Jižní Afrika)|navažština|ňandžština|okcitánština|odžibvejština|oromština|urijština|osetština|paňdžábština|pálí|polština|paštština|portugalština|kečuánština|rétorománština|kirundština|rumunština|ruština|kiňarwandština|sanskrt|sardština|sindhština|sámština (severní)|\
    sangština|srbština (latinka)|sinhálština|slovenština|slovinština|samojština|šonština|somálština|albánština|srbština|siswatština|sotština (jižní)|sundština|švédština|svahilština|tamilština|telugština|tádžičtina|thajština|tigrinijština|turkmenština|filipínština|setswanština|tongánština|turečtina|tsonga|tatarština|akanština|tahitština|\
    ujgurština|ukrajinština|urdština|uzbečtina|venda|vietnamština|volapük|valonština|wolofština|xhoština|jidiš|jorubština|čuangština|čínština|zuluština");

#[rustfmt::skip]
static CS_NAMES_CURRENCIES: CurrencyNames = Names::new("SAE dirham|afghánský afghán|albánský lek|arménský dram|nizozemskoantilský gulden|angolská kwanza|argentinské peso|australský dolar|arubský zlatý|ázerbájdžánský manat|bosenská konvertibilní marka|barbadoský dolar|bangladéšská taka|bulharský leva|bahrajnský dinár|burundský frank|bermudský dolar|brunejský dolar|bolivijský boliviano|\
    brazilský real|bahamský dolar|bhútánský ngultrum|botswanská pula|běloruský rubl|belizský dolar|kanadský dolar|konžský frank|švýcarský frank|chilské peso|čínský jüan|kolumbijské peso|kostarický colón|kubánské konvertibilní peso|kubánské peso|kapverdské escudo|česká koruna|džibutský frank|dánská koruna|dominikánské peso|alžírský dinár|\
    egyptská libra|eritrejská nakfa|etiopský birr|euro|fidžijský dolar|falklandská libra|britská libra|gruzínské lari|ghanský cedi|gibraltarská libra|gambijský dalasi|guinejský frank|guatemalský quetzal|guyanský dolar|hongkongský dolar|honduraská lempira|chorvatská kuna|haitský gourde|maďarský forint|indonéská rupie|izraelský nový šekel|\
    indická rupie|irácký dinár|íránský rijál|islandská koruna|jamajský dolar|jordánský dinár|japonský jen|keňský šilink|kyrgyzský som|kambodžský riel|komorský frank|severokorejský won|jihokorejský won|kuvajtský dinár|kajmanský dolar|kazašské tenge|laoský kip|libanonská libra|srílanská rupie|liberijský dolar|lesothský loti|libyjský dinár|\
    marocký dinár|moldavský leu|madagaskarský ariary|makedonský denár|myanmarský kyat|mongolský tugrik|macajská pataca|mauritánská ouguiya|mauricijská rupie|maledivská rupie|malawijská kwacha|mexické peso|malajsijský ringgit|mozambický metical|namibijský dolar|nigerijská naira|nikaragujská córdoba|norská koruna|nepálská rupie|\
    novozélandský dolar|ománský rijál|panamská balboa|peruánský sol|papuánská nová kina|filipínské peso|pákistánská rupie|polský zlotý|paraguajské guarani|katarský rijál|rumunský leu|srbský dinár|ruský rubl|rwandský frank|saúdský rijál|šalamounský dolar|seychelská rupie|súdánská libra|švédská koruna|singapurský dolar|svatohelenská libra|\
    sierraleonský leone|sierraleonský leone (1964—2022)|somálský šilink|surinamský dolar|jihosúdánská libra|svatotomášská dobra|salvadorský colón|syrská libra|svazijský lilangeni|thajský baht|tádžické somoni|turkmenský manat|tuniský dinár|tonžská paanga|turecká lira|trinidadský dolar|tchajwanský dolar|tanzanský šilink|ukrajinská hřivna|\
    ugandský šilink|americký dolar|uruguayské peso|uzbecký sum|venezuelský bolívar|vietnamský dong|vanuatský vatu|samojská tala|CFA/BEAC frank|východokaribský dolar|karibský gulden|SDR|CFA/BCEAO frank|CFP frank|sucre|jemenský rijál|jihoafrický rand|zambijská kwacha|zimbabwský zlatý|zimbabwský dolar (2009)");

#[rustfmt::skip]
static CS_NAMES_LANGUAGE_DIALECTS: LocaleNames = Names::new("bulharština (Bulharsko)|katalánština (Španělsko)|čeština (Česko)|dánština (Dánsko)|němčina (Rakousko)|němčina standardní (Švýcarsko)|němčina (Německo)|řečtina (Řecko)|angličtina (Velká Británie)|angličtina (USA)|španělština (Evropa)|španělština (Mexiko)|španělština (Spojené státy)|estonština (Estonsko)|finština (Finsko)|\
    francouzština (Belgie)|francouzština (Kanada)|francouzština (Švýcarsko)|francouzština (Francie)|irština (Irsko)|chorvatština (Chorvatsko)|maďarština (Maďarsko)|islandština (Island)|italština (Švýcarsko)|italština (Itálie)|japonština (Japonsko)|litevština (Litva)|lotyština (Lotyšsko)|maltština (Malta)|norština (bokmål) (Norsko)|vlámština|\
    nizozemština (Nizozemsko)|polština (Polsko)|portugalština (Brazílie)|portugalština (Evropa)|rumunština (Rumunsko)|ruština (Rusko)|slovenština (Slovensko)|slovinština (Slovinsko)|srbština (cyrilice, Srbsko)|srbština (latinka)|švédština (Švédsko)|turečtina (Turecko)|ukrajinština (Ukrajina)|čínština (Hongkong – ZAO Číny)|\
    čínština (zjednodušená)|čínština (zjednodušené, Čína)|čínština (tradiční)|čínština (tradiční, Hongkong – ZAO Číny)|čínština (tradiční, Macao – ZAO Číny)|čínština (tradiční, Tchaj-wan)|čínština (Macao – ZAO Číny)|čínština (Tchaj-wan)");

#[rustfmt::skip]
static CS_NAMES_ZONES: ZoneNames = Names::new("greenwichský střední čas|greenwichský střední čas|východoafrický čas|středoevropský standardní čas|východoafrický čas|greenwichský střední čas|západoafrický čas|greenwichský střední čas|greenwichský střední čas|středoafrický čas|západoafrický čas|středoafrický čas|východoevropský čas|časové pásmo Maroko|středoevropský čas|\
    greenwichský střední čas|greenwichský střední čas|východoafrický čas|východoafrický čas|západoafrický čas|časové pásmo Západní Sahara|greenwichský střední čas|středoafrický čas|středoafrický čas|jihoafrický čas|středoafrický čas|východoafrický čas|středoafrický čas|středoafrický čas|západoafrický čas|západoafrický čas|západoafrický čas|\
    greenwichský střední čas|západoafrický čas|středoafrický čas|středoafrický čas|západoafrický čas|středoafrický čas|jihoafrický čas|jihoafrický čas|východoafrický čas|greenwichský střední čas|východoafrický čas|západoafrický čas|západoafrický čas|greenwichský střední čas|greenwichský střední čas|západoafrický čas|greenwichský střední čas|\
    východoevropský standardní čas|středoevropský standardní čas|středoafrický čas|havajsko-aleutský čas|aljašský čas|atlantický standardní čas|atlantický standardní čas|brasilijský standardní čas|argentinský standardní čas|argentinský standardní čas|argentinský standardní čas|argentinský standardní čas|argentinský standardní čas|\
    argentinský standardní čas|argentinský standardní čas|atlantický standardní čas|paraguayský čas|brasilijský standardní čas|severoamerický centrální standardní čas|atlantický standardní čas|brasilijský standardní čas|severoamerický centrální standardní čas|atlantický standardní čas|amazonský standardní čas|kolumbijský standardní čas|\
    severoamerický horský čas|argentinský standardní čas|severoamerický horský čas|amazonský standardní čas|severoamerický východní standardní čas|venezuelský čas|argentinský standardní čas|francouzskoguyanský čas|severoamerický východní standardní čas|severoamerický centrální čas|severoamerický centrální standardní čas|\
    severoamerický horský čas|severoamerický východní standardní čas|argentinský standardní čas|severoamerický centrální standardní čas|chilský čas|severoamerický horský standardní čas|amazonský standardní čas|atlantický standardní čas|greenwichský střední čas|yukonský čas|severoamerický horský standardní čas|severoamerický horský čas|\
    severoamerický východní čas|atlantický standardní čas|severoamerický horský čas|acrejský standardní čas|severoamerický centrální standardní čas|severoamerický horský standardní čas|brasilijský standardní čas|atlantický čas|západogrónský čas|atlantický čas|severoamerický východní čas|atlantický standardní čas|atlantický standardní čas|\
    severoamerický centrální standardní čas|ekvádorský čas|guyanský čas|atlantický čas|kubánský čas|mexický pacifický standardní čas|severoamerický centrální čas|severoamerický východní čas|severoamerický východní čas|severoamerický centrální čas|severoamerický východní čas|severoamerický východní čas|severoamerický východní čas|\
    severoamerický východní čas|severoamerický horský čas|severoamerický východní čas|severoamerický východní standardní čas|argentinský standardní čas|aljašský čas|severoamerický východní čas|atlantický standardní čas|bolivijský čas|peruánský standardní čas|severoamerický pacifický čas|severoamerický východní čas|atlantický standardní čas|\
    brasilijský standardní čas|severoamerický centrální standardní čas|amazonský standardní čas|atlantický standardní čas|atlantický standardní čas|severoamerický centrální čas|mexický pacifický standardní čas|argentinský standardní čas|severoamerický centrální čas|severoamerický centrální standardní čas|aljašský čas|\
    severoamerický centrální standardní čas|pierre-miquelonský čas|atlantický čas|severoamerický centrální standardní čas|uruguayský standardní čas|atlantický standardní čas|severoamerický východní čas|severoamerický východní čas|aljašský čas|standardní čas souostroví Fernando de Noronha|severoamerický centrální čas|\
    severoamerický centrální čas|severoamerický centrální čas|severoamerický centrální čas|severoamerický východní standardní čas|surinamský čas|severoamerický horský standardní čas|severoamerický východní čas|atlantický standardní čas|amazonský standardní čas|atlantický standardní čas|časové pásmo Punta Arenas|severoamerický centrální čas|\
    brasilijský standardní čas|severoamerický centrální standardní čas|severoamerický centrální čas|acrejský standardní čas|brasilijský standardní čas|chilský čas|atlantický standardní čas|brasilijský standardní čas|východogrónský čas|aljašský čas|atlantický standardní čas|newfoundlandský čas|atlantický standardní čas|\
    atlantický standardní čas|atlantický standardní čas|atlantický standardní čas|severoamerický centrální standardní čas|severoamerický centrální standardní čas|atlantický čas|severoamerický pacifický čas|severoamerický východní čas|atlantický standardní čas|severoamerický pacifický čas|yukonský čas|severoamerický centrální čas|aljašský čas|\
    západoaustralský standardní čas|čas Davisovy stanice|čas stanice Dumonta d’Urvilla|východoaustralský čas|čas Mawsonovy stanice|novozélandský čas|časové pásmo Palmer|čas Rotherovy stanice|čas stanice Šówa|časové pásmo Troll|čas stanice Vostok|středoevropský čas|arabský standardní čas|východokazachstánský čas|časové pásmo Jordánsko|\
    petropavlovsko-kamčatský standardní čas|západokazachstánský čas|západokazachstánský čas|turkmenský standardní čas|západokazachstánský čas|arabský standardní čas|arabský standardní čas|ázerbájdžánský standardní čas|indočínský čas|krasnojarský standardní čas|východoevropský čas|kyrgyzský čas|brunejský čas|indický čas|\
    jakutský standardní čas|indický čas|časové pásmo Sýrie|bangladéšský standardní čas|východotimorský čas|standardní čas Perského zálivu|tádžický čas|východoevropský čas|východoevropský čas|východoevropský čas|hongkongský standardní čas|hovdský standardní čas|irkutský standardní čas|západoindonéský čas|východoindonéský čas|izraelský čas|\
    afghánský čas|petropavlovsko-kamčatský standardní čas|pákistánský standardní čas|nepálský čas|jakutský standardní čas|krasnojarský standardní čas|malajský čas|malajský čas|arabský standardní čas|čínský standardní čas|magadanský standardní čas|středoindonéský čas|filipínský standardní čas|standardní čas Perského zálivu|východoevropský čas|\
    krasnojarský standardní čas|krasnojarský standardní čas|omský standardní čas|západokazachstánský čas|indočínský čas|západoindonéský čas|korejský standardní čas|arabský standardní čas|východokazachstánský čas|západokazachstánský čas|myanmarský čas|arabský standardní čas|indočínský čas|magadanský standardní čas|uzbecký standardní čas|\
    korejský standardní čas|čínský standardní čas|singapurský čas|magadanský standardní čas|tchajpejský standardní čas|uzbecký standardní čas|gruzínský standardní čas|íránský standardní čas|bhútánský čas|japonský standardní čas|krasnojarský standardní čas|ulánbátarský standardní čas|časové pásmo Urumči|vladivostocký standardní čas|\
    indočínský čas|vladivostocký standardní čas|jakutský standardní čas|jekatěrinburský standardní čas|arménský standardní čas|azorský čas|atlantický čas|západoevropský čas|kapverdský standardní čas|západoevropský čas|západoevropský čas|greenwichský střední čas|čas Jižní Georgie|greenwichský střední čas|falklandský standardní čas|\
    středoaustralský čas|východoaustralský standardní čas|středoaustralský čas|středoaustralský standardní čas|středozápadní australský standardní čas|východoaustralský čas|východoaustralský standardní čas|čas ostrova lorda Howa|východoaustralský čas|západoaustralský standardní čas|východoaustralský čas|středoevropský čas|středoevropský čas|\
    samarský standardní čas|východoevropský čas|středoevropský čas|středoevropský čas|středoevropský čas|středoevropský čas|východoevropský čas|středoevropský čas|středoevropský čas|východoevropský čas|středoevropský čas|časové pásmo Irsko|středoevropský čas|časové pásmo Guernsey|východoevropský čas|časové pásmo Ostrov Man|\
    Turecký standardní čas|časové pásmo Jersey|východoevropský standardní čas|východoevropský čas|moskevský standardní čas|západoevropský čas|středoevropský čas|časové pásmo Spojené království|středoevropský čas|středoevropský čas|středoevropský čas|východoevropský čas|moskevský standardní čas|středoevropský čas|moskevský standardní čas|\
    středoevropský čas|středoevropský čas|středoevropský čas|středoevropský čas|východoevropský čas|středoevropský čas|samarský standardní čas|středoevropský čas|středoevropský čas|samarský standardní čas|moskevský standardní čas|středoevropský čas|východoevropský čas|středoevropský čas|východoevropský čas|středoevropský čas|\
    samarský standardní čas|středoevropský čas|středoevropský čas|středoevropský čas|východoevropský čas|moskevský standardní čas|středoevropský čas|středoevropský čas|středoevropský čas|východoafrický čas|indickooceánský čas|čas Vánočního ostrova|čas Kokosových ostrovů|východoafrický čas|čas Francouzských jižních a antarktických území|\
    seychelský čas|maledivský čas|mauricijský standardní čas|východoafrický čas|réunionský čas|apijský standardní čas|novozélandský čas|časové pásmo Bougainville|chathamský čas|čas Velikonočního ostrova|vanuatský standardní čas|čas Fénixových ostrovů|tokelauský čas|fidžijský standardní čas|tuvalský čas|galapážský čas|gambierský čas|\
    čas Šalamounových ostrovů|chamorrský čas|havajsko-aleutský standardní čas|čas Rovníkových ostrovů|kosrajský čas|čas Marshallových ostrovů|čas Marshallových ostrovů|markézský čas|samojský standardní čas|naurský čas|niuejský čas|norfolkský čas|novokaledonský standardní čas|samojský standardní čas|palauský čas|čas Pitcairnových ostrovů|\
    ponapský čas|čas Papuy-Nové Guiney|standardní čas Cookových ostrovů|chamorrský čas|tahitský čas|čas Gilbertových ostrovů|tonžský standardní čas|chuukský čas|čas ostrova Wake|čas ostrovů Wallis a Futuna");

#[rustfmt::skip]
const CS_NAMES: NamesData = NamesData {
    regions: &CS_NAMES_REGIONS,
    languages: &CS_NAMES_LANGUAGES,
    currencies: &CS_NAMES_CURRENCIES,
    language_dialects: &CS_NAMES_LANGUAGE_DIALECTS,
    locale_pattern: "{0} ({1})",
    utc_name: "koordinovaný světový čas",
    gmt_positive: "GMT+{hour}:{minute}",
    gmt_negative: "GMT-{hour}:{minute}",
    zones: &CS_NAMES_ZONES,
    gmt_zero: "GMT+00:00",
};

#[rustfmt::skip]
const CS_BASE: LocaleData = LocaleData { number: CS_NUMBER, date: CS_DATE, names: CS_NAMES };

#[rustfmt::skip]
pub(super) static CS: LocaleData = CS_BASE;
