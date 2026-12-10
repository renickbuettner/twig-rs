// Generated from ICU 78.3 (CLDR 48.0); do not edit.

use super::{
    CurrencyNames, CurrencySymbols, DateData, LanguageNames, LocaleData, LocaleNames, MonthNames, Names,
    NamesData, NumberData, RegionNames, WeekdayNames, ZoneNames,
};

#[rustfmt::skip]
static FR_NUMBER_CURRENCY_SYMBOLS: CurrencySymbols = CurrencySymbols::new(&[
    (6u16, "$AR"), (7u16, "$AU"), (16u16, "$BM"), (17u16, "$BN"),
    (19u16, "R$"), (24u16, "$BZ"), (25u16, "$CA"), (28u16, "$CL"),
    (30u16, "$CO"), (43u16, "€"), (44u16, "$FJ"), (45u16, "£FK"),
    (46u16, "£GB"), (49u16, "£GI"), (60u16, "₪"), (61u16, "₹"),
    (73u16, "₩"), (78u16, "£LB"), (94u16, "$MX"), (97u16, "$NA"),
    (102u16, "$NZ"), (117u16, "$SB"), (121u16, "$SG"), (126u16, "$SR"),
    (138u16, "$TT"), (143u16, "$US"), (144u16, "$UY"), (147u16, "₫"),
    (149u16, "$WS"), (150u16, "FCFA"), (152u16, "Cg."), (154u16, "F CFA"),
    (155u16, "FCFP"),
]);

#[rustfmt::skip]
const FR_NUMBER: NumberData = NumberData {
    decimal: ',',
    grouping: ' ',
    minus: "-",
    infinity: "∞",
    nan: "NaN",
    percent_sign: "%",
    min_grouping_digits: 1u8,
    currency_decimal: ',',
    currency_grouping: ' ',
    percent_positive: "{number} {percent}",
    percent_negative: "{minus}{number} {percent}",
    currency_positive: "{number} {currency}",
    currency_negative: "{minus}{number} {currency}",
    currency_symbols: &FR_NUMBER_CURRENCY_SYMBOLS,
};

#[rustfmt::skip]
const FR_DATE_MONTHS_FORMAT_WIDE: MonthNames = MonthNames::new([
    "janvier", "février", "mars", "avril",
    "mai", "juin", "juillet", "août",
    "septembre", "octobre", "novembre", "décembre",
]);

#[rustfmt::skip]
const FR_DATE_MONTHS_FORMAT_ABBREVIATED: MonthNames = MonthNames::new([
    "janv.", "févr.", "mars", "avr.",
    "mai", "juin", "juil.", "août",
    "sept.", "oct.", "nov.", "déc.",
]);

#[rustfmt::skip]
const FR_DATE_WEEKDAYS_WIDE: WeekdayNames = WeekdayNames::new([
    "dimanche", "lundi", "mardi", "mercredi",
    "jeudi", "vendredi", "samedi",
]);

#[rustfmt::skip]
const FR_DATE_WEEKDAYS_ABBREVIATED: WeekdayNames = WeekdayNames::new([
    "dim.", "lun.", "mar.", "mer.",
    "jeu.", "ven.", "sam.",
]);

#[rustfmt::skip]
const FR_DATE_DATE_PATTERNS: [&str; 4] = ["dd'/'MM'/'yyyy", "d' 'MMM' 'yyyy", "d' 'MMMM' 'yyyy", "EEEE' 'd' 'MMMM' 'yyyy"];

#[rustfmt::skip]
const FR_DATE_TIME_PATTERNS: [&str; 4] = ["HH':'mm", "HH':'mm':'ss", "HH':'mm':'ss' 'z", "HH':'mm':'ss' 'zzzz"];

#[rustfmt::skip]
const FR_DATE_DATETIME_PATTERNS: [&str; 4] = ["{date} {time}", "{date}, {time}", "{date} à {time}", "{date} à {time}"];

#[rustfmt::skip]
const FR_DATE: DateData = DateData {
    months_format_wide: FR_DATE_MONTHS_FORMAT_WIDE,
    months_format_abbreviated: FR_DATE_MONTHS_FORMAT_ABBREVIATED,
    months_standalone_wide: FR_DATE_MONTHS_FORMAT_WIDE,
    months_standalone_abbreviated: FR_DATE_MONTHS_FORMAT_ABBREVIATED,
    weekdays_wide: FR_DATE_WEEKDAYS_WIDE,
    weekdays_abbreviated: FR_DATE_WEEKDAYS_ABBREVIATED,
    first_weekday: 1u8,
    am: "AM",
    pm: "PM",
    date_patterns: FR_DATE_DATE_PATTERNS,
    flexible_am: "AM",
    flexible_pm: "PM",
    time_patterns: FR_DATE_TIME_PATTERNS,
    datetime_patterns: FR_DATE_DATETIME_PATTERNS,
};

#[rustfmt::skip]
static FR_NAMES_REGIONS: RegionNames = Names::new("Andorre|Émirats arabes unis|Afghanistan|Antigua-et-Barbuda|Anguilla|Albanie|Arménie|Angola|Antarctique|Argentine|Samoa américaines|Autriche|Australie|Aruba|Îles Åland|Azerbaïdjan|Bosnie-Herzégovine|Barbade|Bangladesh|Belgique|Burkina Faso|Bulgarie|Bahreïn|Burundi|Bénin|Saint-Barthélemy|Bermudes|Brunei|Bolivie|Pays-Bas caribéens|Brésil|\
    Bahamas|Bhoutan|Île Bouvet|Botswana|Biélorussie|Belize|Canada|Îles Cocos|Congo-Kinshasa|République centrafricaine|Congo-Brazzaville|Suisse|Côte d’Ivoire|Îles Cook|Chili|Cameroun|Chine|Colombie|Costa Rica|Cuba|Cap-Vert|Curaçao|Île Christmas|Chypre|Tchéquie|Allemagne|Djibouti|Danemark|Dominique|République dominicaine|Algérie|Équateur|\
    Estonie|Égypte|Sahara occidental|Érythrée|Espagne|Éthiopie|Finlande|Fidji|Îles Malouines|Micronésie|Îles Féroé|France|Gabon|Royaume-Uni|Grenade|Géorgie|Guyane française|Guernesey|Ghana|Gibraltar|Groenland|Gambie|Guinée|Guadeloupe|Guinée équatoriale|Grèce|Géorgie du Sud-et-les Îles Sandwich du Sud|Guatemala|Guam|Guinée-Bissau|Guyana|\
    R.A.S. chinoise de Hong Kong|Îles Heard-et-MacDonald|Honduras|Croatie|Haïti|Hongrie|Indonésie|Irlande|Israël|Île de Man|Inde|Territoire britannique de l’océan Indien|Irak|Iran|Islande|Italie|Jersey|Jamaïque|Jordanie|Japon|Kenya|Kirghizstan|Cambodge|Kiribati|Comores|Saint-Christophe-et-Niévès|Corée du Nord|Corée du Sud|Koweït|Îles Caïmans|\
    Kazakhstan|Laos|Liban|Sainte-Lucie|Liechtenstein|Sri Lanka|Liberia|Lesotho|Lituanie|Luxembourg|Lettonie|Libye|Maroc|Monaco|Moldavie|Monténégro|Saint-Martin|Madagascar|Îles Marshall|Macédoine du Nord|Mali|Myanmar (Birmanie)|Mongolie|R.A.S. chinoise de Macao|Îles Mariannes du Nord|Martinique|Mauritanie|Montserrat|Malte|Maurice|Maldives|\
    Malawi|Mexique|Malaisie|Mozambique|Namibie|Nouvelle-Calédonie|Niger|Île Norfolk|Nigeria|Nicaragua|Pays-Bas|Norvège|Népal|Nauru|Niue|Nouvelle-Zélande|Oman|Panama|Pérou|Polynésie française|Papouasie-Nouvelle-Guinée|Philippines|Pakistan|Pologne|Saint-Pierre-et-Miquelon|Îles Pitcairn|Porto Rico|Territoires palestiniens|Portugal|Palaos|\
    Paraguay|Qatar|La Réunion|Roumanie|Serbie|Russie|Rwanda|Arabie saoudite|Îles Salomon|Seychelles|Soudan|Suède|Singapour|Sainte-Hélène|Slovénie|Svalbard et Jan Mayen|Slovaquie|Sierra Leone|Saint-Marin|Sénégal|Somalie|Suriname|Soudan du Sud|Sao Tomé-et-Principe|Salvador|Saint-Martin (partie néerlandaise)|Syrie|Eswatini|\
    Îles Turques-et-Caïques|Tchad|Terres australes françaises|Togo|Thaïlande|Tadjikistan|Tokelau|Timor oriental|Turkménistan|Tunisie|Tonga|Turquie|Trinité-et-Tobago|Tuvalu|Taïwan|Tanzanie|Ukraine|Ouganda|Îles mineures éloignées des États-Unis|États-Unis|Uruguay|Ouzbékistan|État de la Cité du Vatican|Saint-Vincent-et-les Grenadines|Venezuela|\
    Îles Vierges britanniques|Îles Vierges des États-Unis|Viêt Nam|Vanuatu|Wallis-et-Futuna|Samoa|Yémen|Mayotte|Afrique du Sud|Zambie|Zimbabwe");

#[rustfmt::skip]
static FR_NAMES_LANGUAGES: LanguageNames = Names::new("afar|abkhaze|avestique|afrikaans|akan|amharique|aragonais|arabe|assamais|avar|aymara|azerbaïdjanais|bachkir|biélorusse|bulgare|bhodjpouri|bichelamar|bambara|bengali|tibétain|breton|bosniaque|catalan|tchétchène|chamorro|corse|cree|tchèque|slavon d’église|tchouvache|gallois|danois|allemand|maldivien|dzongkha|éwé|grec|anglais|espéranto|\
    espagnol|estonien|basque|persan|peul|finnois|fidjien|féroïen|français|frison occidental|irlandais|gaélique écossais|galicien|guarani|goudjarati|mannois|haoussa|hébreu|hindi|hiri motu|croate|créole haïtien|hongrois|arménien|héréro|interlingua|indonésien|interlingue|igbo|yi du Sichuan|inupiaq|indonésien|ido|islandais|italien|inuktitut|\
    hébreu|japonais|yiddish|javanais|javanais|géorgien|kikongo|kikuyu|kuanyama|kazakh|groenlandais|khmer|kannada|coréen|kanouri|cachemiri|kurde|komi|cornique|kirghize|latin|luxembourgeois|ganda|limbourgeois|lingala|lao|lituanien|luba-katanga (kiluba)|letton|malgache|marshallais|maori|macédonien|malayalam|mongol|roumain|marathi|malais|maltais|\
    birman|nauruan|norvégien bokmål|ndébélé du Nord|népalais|ndonga|néerlandais|norvégien nynorsk|norvégien|ndébélé du Sud|navajo|chewa|occitan|ojibwa|oromo|odia|ossète|pendjabi|pali|polonais|pachto|portugais|quechua|romanche|roundi|roumain|russe|kinyarwanda|sanskrit|sarde|sindhi|same du Nord|sango|serbe (latin)|cingalais|slovaque|slovène|\
    samoan|shona|somali|albanais|serbe|swati|sotho du Sud|soundanais|suédois|swahili|tamoul|télougou|tadjik|thaï|tigrigna|turkmène|filipino|tswana|tongien|turc|tsonga|tatar|akan|tahitien|ouïghour|ukrainien|ourdou|ouzbek|venda|vietnamien|volapük|wallon|wolof|xhosa|yiddish|yoruba|zhuang|chinois|zoulou");

#[rustfmt::skip]
static FR_NAMES_CURRENCIES: CurrencyNames = Names::new("dirham des Émirats arabes unis|afghani afghan|lek albanais|dram arménien|florin antillais|kwanza angolais|peso argentin|dollar australien|florin arubais|manat azéri|mark convertible bosniaque|dollar barbadien|taka bangladeshi|lev bulgare|dinar bahreïni|franc burundais|dollar bermudien|dollar brunéien|boliviano bolivien|réal brésilien|\
    dollar bahaméen|ngultrum bouthanais|pula botswanais|rouble biélorusse|dollar bélizéen|dollar canadien|franc congolais|franc suisse|peso chilien|yuan renminbi chinois|peso colombien|colón costaricain|peso cubain convertible|peso cubain|escudo capverdien|couronne tchèque|franc djiboutien|couronne danoise|peso dominicain|dinar algérien|\
    livre égyptienne|nafka érythréen|birr éthiopien|euro|dollar fidjien|livre des îles Malouines|livre sterling|lari géorgien|cédi ghanéen|livre de Gibraltar|dalasi gambien|franc guinéen|quetzal guatémaltèque|dollar du Guyana|dollar de Hong Kong|lempira hondurien|kuna croate|gourde haïtienne|forint hongrois|roupie indonésienne|\
    nouveau shekel israélien|roupie indienne|dinar irakien|riyal iranien|couronne islandaise|dollar jamaïcain|dinar jordanien|yen japonais|shilling kényan|som kirghize|riel cambodgien|franc comorien|won nord-coréen|won sud-coréen|dinar koweïtien|dollar des îles Caïmans|tenge kazakh|kip laotien|livre libanaise|roupie srilankaise|\
    dollar libérien|loti lesothan|dinar libyen|dirham marocain|leu moldave|ariary malgache|denar macédonien|kyat myanmarais|tugrik mongol|pataca macanaise|ouguiya mauritanien|roupie mauricienne|rufiyaa maldivienne|kwacha malawite|peso mexicain|ringgit malais|metical mozambicain|dollar namibien|naira nigérian|córdoba oro nicaraguayen|\
    couronne norvégienne|roupie népalaise|dollar néo-zélandais|riyal omanais|balboa panaméen|sol péruvien|kina papouan-néo-guinéen|peso philippin|roupie pakistanaise|zloty polonais|guaraní paraguayen|riyal qatari|leu roumain|dinar serbe|rouble russe|franc rwandais|riyal saoudien|dollar des îles Salomon|roupie des Seychelles|livre soudanaise|\
    couronne suédoise|dollar de Singapour|livre de Sainte-Hélène|leone sierra-léonais|leone sierra-léonais (1964—2022)|shilling somalien|dollar surinamais|livre sud-soudanaise|dobra santoméen|colón salvadorien|livre syrienne|lilangeni swazi|baht thaïlandais|somoni tadjik|nouveau manat turkmène|dinar tunisien|pa’anga tongan|livre turque|\
    dollar de Trinité-et-Tobago|nouveau dollar taïwanais|shilling tanzanien|hryvnia ukrainienne|shilling ougandais|dollar des États-Unis|peso uruguayen|sum ouzbek|bolivar vénézuélien|dông vietnamien|vatu vanuatuan|tala samoan|franc CFA (BEAC)|dollar des Caraïbes orientales|florin caribéen|droit de tirage spécial|franc CFA (BCEAO)|franc CFP|\
    XSU|riyal yéménite|rand sud-africain|kwacha zambien|or du Zimbabwe|dollar zimbabwéen (2009)");

#[rustfmt::skip]
static FR_NAMES_LANGUAGE_DIALECTS: LocaleNames = Names::new("bulgare (Bulgarie)|catalan (Espagne)|tchèque (Tchéquie)|danois (Danemark)|allemand autrichien|allemand suisse|allemand (Allemagne)|grec (Grèce)|anglais britannique|anglais américain|espagnol d’Espagne|espagnol du Mexique|espagnol (États-Unis)|estonien (Estonie)|finnois (Finlande)|français (Belgique)|français canadien|français suisse|\
    français (France)|irlandais (Irlande)|croate (Croatie)|hongrois (Hongrie)|islandais (Islande)|italien (Suisse)|italien (Italie)|japonais (Japon)|lituanien (Lituanie)|letton (Lettonie)|maltais (Malte)|norvégien bokmål (Norvège)|flamand|néerlandais (Pays-Bas)|polonais (Pologne)|portugais brésilien|portugais européen|roumain (Roumanie)|\
    russe (Russie)|slovaque (Slovaquie)|slovène (Slovénie)|serbe (cyrillique, Serbie)|serbe (latin)|suédois (Suède)|turc (Turquie)|ukrainien (Ukraine)|chinois (R.A.S. chinoise de Hong Kong)|chinois simplifié|chinois (simplifié, Chine)|chinois traditionnel|chinois (traditionnel, R.A.S. chinoise de Hong Kong)|\
    chinois (traditionnel, R.A.S. chinoise de Macao)|chinois (traditionnel, Taïwan)|chinois (R.A.S. chinoise de Macao)|chinois (Taïwan)");

#[rustfmt::skip]
static FR_NAMES_ZONES: ZoneNames = Names::new("heure moyenne de Greenwich|heure moyenne de Greenwich|heure normale d’Afrique de l’Est|heure normale d’Europe centrale|heure normale d’Afrique de l’Est|heure moyenne de Greenwich|heure d’Afrique de l’Ouest|heure moyenne de Greenwich|heure moyenne de Greenwich|heure normale d’Afrique centrale|heure d’Afrique de l’Ouest|\
    heure normale d’Afrique centrale|heure d’Europe de l’Est|heure : Maroc|heure d’Europe centrale|heure moyenne de Greenwich|heure moyenne de Greenwich|heure normale d’Afrique de l’Est|heure normale d’Afrique de l’Est|heure d’Afrique de l’Ouest|heure : Sahara occidental|heure moyenne de Greenwich|heure normale d’Afrique centrale|\
    heure normale d’Afrique centrale|heure normale d’Afrique méridionale|heure normale d’Afrique centrale|heure normale d’Afrique de l’Est|heure normale d’Afrique centrale|heure normale d’Afrique centrale|heure d’Afrique de l’Ouest|heure d’Afrique de l’Ouest|heure d’Afrique de l’Ouest|heure moyenne de Greenwich|heure d’Afrique de l’Ouest|\
    heure normale d’Afrique centrale|heure normale d’Afrique centrale|heure d’Afrique de l’Ouest|heure normale d’Afrique centrale|heure normale d’Afrique méridionale|heure normale d’Afrique méridionale|heure normale d’Afrique de l’Est|heure moyenne de Greenwich|heure normale d’Afrique de l’Est|heure d’Afrique de l’Ouest|\
    heure d’Afrique de l’Ouest|heure moyenne de Greenwich|heure moyenne de Greenwich|heure d’Afrique de l’Ouest|heure moyenne de Greenwich|heure normale d’Europe de l’Est|heure normale d’Europe centrale|heure normale d’Afrique centrale|heure d’Hawaï - Aléoutiennes|heure de l’Alaska|heure normale de l’Atlantique|heure normale de l’Atlantique|\
    heure normale de Brasilia|heure normale d’Argentine|heure normale d’Argentine|heure normale d’Argentine|heure normale d’Argentine|heure normale d’Argentine|heure normale d’Argentine|heure normale d’Argentine|heure normale de l’Atlantique|heure du Paraguay|heure normale de Brasilia|heure normale du centre nord-américain|\
    heure normale de l’Atlantique|heure normale de Brasilia|heure normale du centre nord-américain|heure normale de l’Atlantique|heure normale de l’Amazonie|heure normale de Colombie|heure des Rocheuses|heure normale d’Argentine|heure des Rocheuses|heure normale de l’Amazonie|heure normale de l’Est nord-américain|heure du Venezuela|\
    heure normale d’Argentine|heure de la Guyane française|heure normale de l’Est nord-américain|heure du centre nord-américain|heure normale du centre nord-américain|heure des Rocheuses|heure normale de l’Est nord-américain|heure normale d’Argentine|heure normale du centre nord-américain|heure du Chili|heure normale des Rocheuses|\
    heure normale de l’Amazonie|heure normale de l’Atlantique|heure moyenne de Greenwich|heure normale du Yukon|heure normale des Rocheuses|heure des Rocheuses|heure de l’Est nord-américain|heure normale de l’Atlantique|heure des Rocheuses|heure normale de l’Acre|heure normale du centre nord-américain|heure normale des Rocheuses|\
    heure normale de Brasilia|heure de l’Atlantique|heure de l’Ouest du Groenland|heure de l’Atlantique|heure de l’Est nord-américain|heure normale de l’Atlantique|heure normale de l’Atlantique|heure normale du centre nord-américain|heure de l’Équateur|heure du Guyana|heure de l’Atlantique|heure de Cuba|heure normale du Pacifique mexicain|\
    heure du centre nord-américain|heure de l’Est nord-américain|heure de l’Est nord-américain|heure du centre nord-américain|heure de l’Est nord-américain|heure de l’Est nord-américain|heure de l’Est nord-américain|heure de l’Est nord-américain|heure des Rocheuses|heure de l’Est nord-américain|heure normale de l’Est nord-américain|\
    heure normale d’Argentine|heure de l’Alaska|heure de l’Est nord-américain|heure normale de l’Atlantique|heure de Bolivie|heure normale du Pérou|heure du Pacifique nord-américain|heure de l’Est nord-américain|heure normale de l’Atlantique|heure normale de Brasilia|heure normale du centre nord-américain|heure normale de l’Amazonie|\
    heure normale de l’Atlantique|heure normale de l’Atlantique|heure du centre nord-américain|heure normale du Pacifique mexicain|heure normale d’Argentine|heure du centre nord-américain|heure normale du centre nord-américain|heure de l’Alaska|heure normale du centre nord-américain|heure de Saint-Pierre-et-Miquelon|heure de l’Atlantique|\
    heure normale du centre nord-américain|heure normale de l’Uruguay|heure normale de l’Atlantique|heure de l’Est nord-américain|heure de l’Est nord-américain|heure de l’Alaska|heure normale de Fernando de Noronha|heure du centre nord-américain|heure du centre nord-américain|heure du centre nord-américain|heure du centre nord-américain|\
    heure normale de l’Est nord-américain|heure du Suriname|heure normale des Rocheuses|heure de l’Est nord-américain|heure normale de l’Atlantique|heure normale de l’Amazonie|heure normale de l’Atlantique|heure : Punta Arenas|heure du centre nord-américain|heure normale de Brasilia|heure normale du centre nord-américain|\
    heure du centre nord-américain|heure normale de l’Acre|heure normale de Brasilia|heure du Chili|heure normale de l’Atlantique|heure normale de Brasilia|heure de l’Est du Groenland|heure de l’Alaska|heure normale de l’Atlantique|heure de Terre-Neuve|heure normale de l’Atlantique|heure normale de l’Atlantique|heure normale de l’Atlantique|\
    heure normale de l’Atlantique|heure normale du centre nord-américain|heure normale du centre nord-américain|heure de l’Atlantique|heure du Pacifique nord-américain|heure de l’Est nord-américain|heure normale de l’Atlantique|heure du Pacifique nord-américain|heure normale du Yukon|heure du centre nord-américain|heure de l’Alaska|\
    heure normale de l’Ouest de l’Australie|heure de Davis|heure de Dumont-d’Urville|heure de l’Est de l’Australie|heure de Mawson|heure de la Nouvelle-Zélande|heure : Palmer|heure de Rothera|heure de Syowa|heure : Troll|heure de Vostok|heure d’Europe centrale|heure normale de l’Arabie|heure de l’Est du Kazakhstan|heure : Jordanie|\
    heure normale de Petropavlovsk-Kamchatski|heure de l’Ouest du Kazakhstan|heure de l’Ouest du Kazakhstan|heure normale du Turkménistan|heure de l’Ouest du Kazakhstan|heure normale de l’Arabie|heure normale de l’Arabie|heure normale de l’Azerbaïdjan|heure d’Indochine|heure normale de Krasnoïarsk|heure d’Europe de l’Est|\
    heure du Kirghizistan|heure du Brunei|heure de l’Inde|heure normale de Iakoutsk|heure de l’Inde|heure : Syrie|heure normale du Bangladesh|heure du Timor oriental|heure du Golfe|heure du Tadjikistan|heure d’Europe de l’Est|heure d’Europe de l’Est|heure d’Europe de l’Est|heure normale de Hong Kong|heure normale de Hovd|\
    heure normale d’Irkoutsk|heure de l’Ouest indonésien|heure de l’Est indonésien|heure d’Israël|heure de l’Afghanistan|heure normale de Petropavlovsk-Kamchatski|heure normale du Pakistan|heure du Népal|heure normale de Iakoutsk|heure normale de Krasnoïarsk|heure de la Malaisie|heure de la Malaisie|heure normale de l’Arabie|\
    heure normale de la Chine|heure normale de Magadan|heure du Centre indonésien|heure normale des Philippines|heure du Golfe|heure d’Europe de l’Est|heure normale de Krasnoïarsk|heure normale de Krasnoïarsk|heure normale de Omsk|heure de l’Ouest du Kazakhstan|heure d’Indochine|heure de l’Ouest indonésien|heure normale de la Corée|\
    heure normale de l’Arabie|heure de l’Est du Kazakhstan|heure de l’Ouest du Kazakhstan|heure du Myanmar|heure normale de l’Arabie|heure d’Indochine|heure normale de Magadan|heure normale de l’Ouzbékistan|heure normale de la Corée|heure normale de la Chine|heure de Singapour|heure normale de Magadan|heure normale de Taipei|\
    heure normale de l’Ouzbékistan|heure normale de la Géorgie|heure normale d’Iran|heure du Bhoutan|heure normale du Japon|heure normale de Krasnoïarsk|heure normale d’Oulan-Bator|heure : Ürümqi|heure normale de Vladivostok|heure d’Indochine|heure normale de Vladivostok|heure normale de Iakoutsk|heure normale d’Ekaterinbourg|\
    heure normale de l’Arménie|heure des Açores|heure de l’Atlantique|heure d’Europe de l’Ouest|heure normale du Cap-Vert|heure d’Europe de l’Ouest|heure d’Europe de l’Ouest|heure moyenne de Greenwich|heure de Géorgie du Sud|heure moyenne de Greenwich|heure normale des îles Malouines|heure du centre de l’Australie|\
    heure normale de l’Est de l’Australie|heure du centre de l’Australie|heure normale du centre de l’Australie|heure normale du centre-ouest de l’Australie|heure de l’Est de l’Australie|heure normale de l’Est de l’Australie|heure de Lord Howe|heure de l’Est de l’Australie|heure normale de l’Ouest de l’Australie|heure de l’Est de l’Australie|\
    heure d’Europe centrale|heure d’Europe centrale|heure normale de Samara|heure d’Europe de l’Est|heure d’Europe centrale|heure d’Europe centrale|heure d’Europe centrale|heure d’Europe centrale|heure d’Europe de l’Est|heure d’Europe centrale|heure d’Europe centrale|heure d’Europe de l’Est|heure d’Europe centrale|heure : Irlande|\
    heure d’Europe centrale|heure : Guernesey|heure d’Europe de l’Est|heure : Île de Man|heure normale de Turquie|heure : Jersey|heure normale d’Europe de l’Est|heure d’Europe de l’Est|heure normale de Moscou|heure d’Europe de l’Ouest|heure d’Europe centrale|heure : Royaume-Uni|heure d’Europe centrale|heure d’Europe centrale|\
    heure d’Europe centrale|heure d’Europe de l’Est|heure normale de Moscou|heure d’Europe centrale|heure normale de Moscou|heure d’Europe centrale|heure d’Europe centrale|heure d’Europe centrale|heure d’Europe centrale|heure d’Europe de l’Est|heure d’Europe centrale|heure normale de Samara|heure d’Europe centrale|heure d’Europe centrale|\
    heure normale de Samara|heure normale de Moscou|heure d’Europe centrale|heure d’Europe de l’Est|heure d’Europe centrale|heure d’Europe de l’Est|heure d’Europe centrale|heure normale de Samara|heure d’Europe centrale|heure d’Europe centrale|heure d’Europe centrale|heure d’Europe de l’Est|heure normale de Moscou|heure d’Europe centrale|\
    heure d’Europe centrale|heure d’Europe centrale|heure normale d’Afrique de l’Est|heure de l’Océan Indien|heure de l’île Christmas|heure des îles Cocos|heure normale d’Afrique de l’Est|heure des Terres australes et antarctiques françaises|heure des Seychelles|heure des Maldives|heure normale de Maurice|heure normale d’Afrique de l’Est|\
    heure de La Réunion|heure normale d’Apia|heure de la Nouvelle-Zélande|heure : Bougainville|heure des îles Chatham|heure de l’île de Pâques|heure normale du Vanuatu|heure des îles Phoenix|heure de Tokelau|heure normale des îles Fidji|heure des Tuvalu|heure des îles Galápagos|heure des îles Gambier|heure des îles Salomon|heure des Chamorro|\
    heure normale d’Hawaï - Aléoutiennes|heure des îles de la Ligne|heure de Kosrae|heure des îles Marshall|heure des îles Marshall|heure des îles Marquises|heure normale des Samoa|heure de Nauru|heure de Niue|heure de l’île Norfolk|heure normale de la Nouvelle-Calédonie|heure normale des Samoa|heure des Palaos|heure des îles Pitcairn|\
    heure de l’île de Pohnpei|heure de la Papouasie-Nouvelle-Guinée|heure normale des îles Cook|heure des Chamorro|heure de Tahiti|heure des îles Gilbert|heure normale des Tonga|heure de Chuuk|heure de l’île Wake|heure de Wallis-et-Futuna");

#[rustfmt::skip]
const FR_NAMES: NamesData = NamesData {
    regions: &FR_NAMES_REGIONS,
    languages: &FR_NAMES_LANGUAGES,
    currencies: &FR_NAMES_CURRENCIES,
    language_dialects: &FR_NAMES_LANGUAGE_DIALECTS,
    locale_pattern: "{0} ({1})",
    utc_name: "temps universel coordonné",
    gmt_positive: "UTC+{hour}:{minute}",
    gmt_negative: "UTC−{hour}:{minute}",
    zones: &FR_NAMES_ZONES,
    gmt_zero: "UTC+00:00",
};

#[rustfmt::skip]
const FR_BASE: LocaleData = LocaleData { number: FR_NUMBER, date: FR_DATE, names: FR_NAMES };

#[rustfmt::skip]
pub(super) static FR: LocaleData = FR_BASE;

#[rustfmt::skip]
static FR_NUMBER_CURRENCY_SYMBOLS_1: CurrencySymbols = CurrencySymbols::new(&[
    (7u16, "$ AU"), (19u16, "R$"), (25u16, "$"), (29u16, "CN¥"),
    (43u16, "€"), (46u16, "£"), (54u16, "$ HK"), (67u16, "¥"),
    (102u16, "$ NZ"), (121u16, "$ SG"), (143u16, "$ US"), (152u16, "Cg."),
]);

#[rustfmt::skip]
const FR_FR_CA_NUMBER: NumberData = NumberData {
    grouping: ' ',
    currency_grouping: ' ',
    currency_symbols: &FR_NUMBER_CURRENCY_SYMBOLS_1,
    ..FR_NUMBER
};

#[rustfmt::skip]
const FR_DATE_MONTHS_FORMAT_ABBREVIATED_1: MonthNames = MonthNames::new([
    "janv.", "févr.", "mars", "avr.",
    "mai", "juin", "juill.", "août",
    "sept.", "oct.", "nov.", "déc.",
]);

#[rustfmt::skip]
const FR_DATE_DATE_PATTERNS_1: [&str; 4] = ["yyyy'-'MM'-'dd", "d' 'MMM' 'yyyy", "d' 'MMMM' 'yyyy", "EEEE' 'd' 'MMMM' 'yyyy"];

#[rustfmt::skip]
const FR_DATE_TIME_PATTERNS_1: [&str; 4] = ["HH' h 'mm", "HH' h 'mm' min 'ss' s'", "HH' h 'mm' min 'ss' s 'z", "HH' h 'mm' min 'ss' s 'zzzz"];

#[rustfmt::skip]
const FR_FR_CA_DATE: DateData = DateData {
    months_format_abbreviated: FR_DATE_MONTHS_FORMAT_ABBREVIATED_1,
    months_standalone_abbreviated: FR_DATE_MONTHS_FORMAT_ABBREVIATED_1,
    first_weekday: 0u8,
    am: "a.m.",
    pm: "p.m.",
    date_patterns: FR_DATE_DATE_PATTERNS_1,
    flexible_am: "a.m.",
    flexible_pm: "p.m.",
    time_patterns: FR_DATE_TIME_PATTERNS_1,
    ..FR_DATE
};

#[rustfmt::skip]
static FR_NAMES_REGIONS_1: RegionNames = Names::new("Andorre|Émirats arabes unis|Afghanistan|Antigua-et-Barbuda|Anguilla|Albanie|Arménie|Angola|Antarctique|Argentine|Samoa américaines|Autriche|Australie|Aruba|îles d’Åland|Azerbaïdjan|Bosnie-Herzégovine|Barbade|Bangladesh|Belgique|Burkina Faso|Bulgarie|Bahreïn|Burundi|Bénin|Saint-Barthélemy|Bermudes|Brunéi|Bolivie|Pays-Bas caribéens|Brésil|\
    Bahamas|Bhoutan|île Bouvet|Botswana|Bélarus|Bélize|Canada|îles Cocos (Keeling)|Congo-Kinshasa|République centrafricaine|Congo-Brazzaville|Suisse|Côte d’Ivoire|îles Cook|Chili|Cameroun|Chine|Colombie|Costa Rica|Cuba|Cap-Vert|Curaçao|île Christmas|Chypre|Tchéquie|Allemagne|Djibouti|Danemark|Dominique|République dominicaine|Algérie|Équateur|\
    Estonie|Égypte|Sahara occidental|Érythrée|Espagne|Éthiopie|Finlande|Fidji|îles Malouines|Micronésie|îles Féroé|France|Gabon|Royaume-Uni|Grenade|Géorgie|Guyane française|Guernesey|Ghana|Gibraltar|Groenland|Gambie|Guinée|Guadeloupe|Guinée équatoriale|Grèce|Géorgie du Sud-et-les Îles Sandwich du Sud|Guatemala|Guam|Guinée-Bissau|Guyana|\
    R.A.S. chinoise de Hong Kong|îles Heard et McDonald|Honduras|Croatie|Haïti|Hongrie|Indonésie|Irlande|Israël|île de Man|Inde|Territoire britannique de l’océan Indien|Irak|Iran|Islande|Italie|Jersey|Jamaïque|Jordanie|Japon|Kenya|Kirghizistan|Cambodge|Kiribati|Comores|Saint‑Kitts‑et‑Nevis|Corée du Nord|Corée du Sud|Koweït|Îles Caïmans|\
    Kazakhstan|Laos|Liban|Sainte-Lucie|Liechtenstein|Sri Lanka|Libéria|Lesotho|Lituanie|Luxembourg|Lettonie|Libye|Maroc|Monaco|Moldavie|Monténégro|Saint-Martin (France)|Madagascar|Îles Marshall|Macédoine du Nord|Mali|Myanmar|Mongolie|R.A.S. chinoise de Macao|Mariannes du Nord|Martinique|Mauritanie|Montserrat|Malte|Maurice|Maldives|Malawi|\
    Mexique|Malaisie|Mozambique|Namibie|Nouvelle-Calédonie|Niger|île Norfolk|Nigéria|Nicaragua|Pays-Bas|Norvège|Népal|Nauru|Niue|Nouvelle-Zélande|Oman|Panama|Pérou|Polynésie française|Papouasie-Nouvelle-Guinée|Philippines|Pakistan|Pologne|Saint-Pierre-et-Miquelon|îles Pitcairn|Porto Rico|Territoires palestiniens|Portugal|Palaos|Paraguay|\
    Qatar|la Réunion|Roumanie|Serbie|Russie|Rwanda|Arabie saoudite|Îles Salomon|Seychelles|Soudan|Suède|Singapour|Sainte-Hélène|Slovénie|Svalbard et Jan Mayen|Slovaquie|Sierra Leone|Saint-Marin|Sénégal|Somalie|Suriname|Soudan du Sud|Sao Tomé-et-Principe|Salvador|Saint-Martin (Pays-Bas)|Syrie|Eswatini|Îles Turques-et-Caïques|Tchad|\
    Terres australes françaises|Togo|Thaïlande|Tadjikistan|Tokelau|Timor-Leste|Turkménistan|Tunisie|Tonga|Turquie|Trinité-et-Tobago|Tuvalu|Taïwan|Tanzanie|Ukraine|Ouganda|îles mineures éloignées des États-Unis|États-Unis|Uruguay|Ouzbékistan|Cité du Vatican|Saint-Vincent-et-les Grenadines|Vénézuéla|îles Vierges britanniques|\
    îles Vierges américaines|Vietnam|Vanuatu|Wallis-et-Futuna|Samoa|Yémen|Mayotte|Afrique du Sud|Zambie|Zimbabwe");

#[rustfmt::skip]
static FR_NAMES_LANGUAGES_1: LanguageNames = Names::new("afar|abkhaze|avestique|afrikaans|akan|amharique|aragonais|arabe|assamais|avar|aymara|azerbaïdjanais|bachkir|biélorusse|bulgare|bhodjpouri|bichelamar|bambara|bengali|tibétain|breton|bosniaque|catalan|tchétchène|chamorro|corse|cri|tchèque|slavon d’église|tchouvache|gallois|danois|allemand|maldivien|dzongkha|éwé|grec|anglais|espéranto|\
    espagnol|estonien|basque|persan|peul|finnois|fidjien|féroïen|français|frison occidental|irlandais|gaélique écossais|galicien|guarani|gujarati|mannois|haoussa|hébreu|hindi|hiri motu|croate|créole haïtien|hongrois|arménien|héréro|interlingua|indonésien|interlingue|igbo|yi de Sichuan|inupiaq|indonésien|ido|islandais|italien|inuktitut|hébreu|\
    japonais|yiddish|javanais|javanais|géorgien|kikongo|kikuyu|kuanyama|kazakh|kalaallisut|khmer|kannada|coréen|kanouri|kashmiri|kurde|komi|cornique|kirghize|latin|luxembourgeois|ganda|limbourgeois|lingala|lao|lituanien|luba-katanga|letton|malgache|marshallais|maori|macédonien|malayalam|mongol|roumain|marathi|malais|maltais|birman|nauruan|\
    norvégien bokmål|ndébélé du Nord|népalais|ndonga|néerlandais|norvégien nynorsk|norvégien|ndébélé du Sud|navajo|chewa|occitan|ojibwa|oromo|odia|ossète|pendjabi|pali|polonais|pachto|portugais|quechua|romanche|roundi|roumain|russe|kinyarwanda|sanskrit|sarde|sindhi|same du Nord|sango|serbe (latin)|cingalais|slovaque|slovène|samoan|shona|\
    somali|albanais|serbe|swati|sotho du Sud|soundanais|suédois|swahili|tamoul|télougou|tadjik|thaï|tigrigna|turkmène|filipino|tswana|tongien|turc|tsonga|tatar|akan|tahitien|ouïghour|ukrainien|ourdou|ouzbek|venda|vietnamien|volapük|wallon|wolof|xhosa|yiddish|yoruba|zhuang|chinois|zoulou");

#[rustfmt::skip]
static FR_NAMES_CURRENCIES_1: CurrencyNames = Names::new("dirham des Émirats arabes unis|afghani afghan|lek albanais|dram arménien|florin antillais|kwanza angolais|peso argentin|dollar australien|florin arubais|manat azerbaïdjanais|mark convertible bosniaque|dollar barbadien|taka bangladeshi|lev bulgare|dinar bahreïni|franc burundais|dollar bermudien|dollar brunéien|boliviano bolivien|\
    réal brésilien|dollar bahaméen|ngultrum bouthanais|pula botswanais|rouble biélorusse|dollar bélizéen|dollar canadien|franc congolais|franc suisse|peso chilien|yuan renminbi chinois|peso colombien|colón costaricain|peso cubain convertible|peso cubain|escudo cap-verdien|couronne tchèque|franc djiboutien|couronne danoise|peso dominicain|\
    dinar algérien|livre égyptienne|nafka érythréen|birr éthiopien|euro|dollar fidjien|livre des îles Malouines|livre sterling|lari géorgien|cédi ghanéen|livre de Gibraltar|dalasi gambien|franc guinéen|quetzal guatémaltèque|dollar du Guyana|dollar de Hong Kong|lempira hondurien|kuna croate|gourde haïtienne|forint hongrois|roupie indonésienne|\
    nouveau shekel israélien|roupie indienne|dinar irakien|rial iranien|couronne islandaise|dollar jamaïcain|dinar jordanien|yen japonais|shilling kényan|som kirghize|riel cambodgien|franc comorien|won nord-coréen|won sud-coréen|dinar koweïtien|dollar des îles Caïmans|tenge kazakh|kip laotien|livre libanaise|roupie srilankaise|\
    dollar libérien|loti lesothan|dinar libyen|dirham marocain|leu moldave|ariary malgache|denar macédonien|kyat myanmarais|tugrik mongol|pataca macanaise|ouguiya mauritanien|roupie mauricienne|rufiyaa maldivienne|kwacha malawite|peso mexicain|ringgit malais|metical mozambicain|dollar namibien|naira nigérian|córdoba oro nicaraguayen|\
    couronne norvégienne|roupie népalaise|dollar néo-zélandais|rial omanais|balboa panaméen|nouveau sol péruvien|kina papou-néo-guinéen|peso philippin|roupie pakistanaise|zloty polonais|guaraní paraguayen|riyal du Qatar|leu roumain|dinar serbe|rouble russe|franc rwandais|rial saoudien|dollar des îles Salomon|roupie des Seychelles|\
    livre soudanaise|couronne suédoise|dollar de Singapour|livre de Sainte-Hélène|leone sierra-léonais|leone sierra-léonais (1964—2022)|shilling somalien|dollar du Suriname|livre sud-soudanaise|dobra santoméen|colón salvadorien|livre syrienne|lilangeni swazi|baht thaïlandais|somoni tadjik|nouveau manat turkmène|dinar tunisien|pa’anga|\
    livre turque|dollar de Trinité-et-Tobago|nouveau dollar taïwanais|shilling tanzanien|hryvnia ukrainienne|shilling ougandais|dollar des États-Unis|peso uruguayen|sum ouzbek|bolivar vénézuélien|dông vietnamien|vatu|tala|franc CFA (BEAC)|dollar des Caraïbes orientales|florin caribéen|droit de tirage spécial|franc CFA (BCEAO)|franc CFP|XSU|\
    rial yéménite|rand sud-africain|kwacha zambien|or du Zimbabwe|dollar zimbabwéen (2009)");

#[rustfmt::skip]
static FR_NAMES_LANGUAGE_DIALECTS_1: LocaleNames = Names::new("bulgare (Bulgarie)|catalan (Espagne)|tchèque (Tchéquie)|danois (Danemark)|allemand autrichien|allemand suisse|allemand (Allemagne)|grec (Grèce)|anglais britannique|anglais américain|espagnol d’Espagne|espagnol du Mexique|espagnol (États-Unis)|estonien (Estonie)|finnois (Finlande)|français (Belgique)|français canadien|français suisse|\
    français (France)|irlandais (Irlande)|croate (Croatie)|hongrois (Hongrie)|islandais (Islande)|italien (Suisse)|italien (Italie)|japonais (Japon)|lituanien (Lituanie)|letton (Lettonie)|maltais (Malte)|norvégien bokmål (Norvège)|flamand|néerlandais (Pays-Bas)|polonais (Pologne)|portugais brésilien|portugais européen|roumain (Roumanie)|\
    russe (Russie)|slovaque (Slovaquie)|slovène (Slovénie)|serbe (cyrillique, Serbie)|serbe (latin)|suédois (Suède)|turc (Turquie)|ukrainien (Ukraine)|chinois (R.A.S. chinoise de Hong Kong)|chinois simplifié|chinois (idéogrammes han simplifiés, Chine)|chinois traditionnel|chinois (idéogrammes han traditionnels, R.A.S. chinoise de Hong Kong)|\
    chinois (idéogrammes han traditionnels, R.A.S. chinoise de Macao)|chinois (idéogrammes han traditionnels, Taïwan)|chinois (R.A.S. chinoise de Macao)|chinois (Taïwan)");

#[rustfmt::skip]
static FR_NAMES_ZONES_1: ZoneNames = Names::new("heure moyenne de Greenwich|heure moyenne de Greenwich|heure d’Afrique orientale|heure normale de l’Europe centrale|heure d’Afrique orientale|heure moyenne de Greenwich|heure d’Afrique de l’Ouest|heure moyenne de Greenwich|heure moyenne de Greenwich|heure d’Afrique centrale|heure d’Afrique de l’Ouest|heure d’Afrique centrale|\
    heure de l’Europe de l’Est|heure : Maroc|heure de l’Europe centrale|heure moyenne de Greenwich|heure moyenne de Greenwich|heure d’Afrique orientale|heure d’Afrique orientale|heure d’Afrique de l’Ouest|heure : Sahara occidental|heure moyenne de Greenwich|heure d’Afrique centrale|heure d’Afrique centrale|heure normale d’Afrique du Sud|\
    heure d’Afrique centrale|heure d’Afrique orientale|heure d’Afrique centrale|heure d’Afrique centrale|heure d’Afrique de l’Ouest|heure d’Afrique de l’Ouest|heure d’Afrique de l’Ouest|heure moyenne de Greenwich|heure d’Afrique de l’Ouest|heure d’Afrique centrale|heure d’Afrique centrale|heure d’Afrique de l’Ouest|heure d’Afrique centrale|\
    heure normale d’Afrique du Sud|heure normale d’Afrique du Sud|heure d’Afrique orientale|heure moyenne de Greenwich|heure d’Afrique orientale|heure d’Afrique de l’Ouest|heure d’Afrique de l’Ouest|heure moyenne de Greenwich|heure moyenne de Greenwich|heure d’Afrique de l’Ouest|heure moyenne de Greenwich|heure normale de l’Europe de l’Est|\
    heure normale de l’Europe centrale|heure d’Afrique centrale|heure d’Hawaï-Aléoutiennes|heure de l’Alaska|heure normale de l’Atlantique|heure normale de l’Atlantique|heure normale de Brasilia|heure normale d’Argentine|heure normale d’Argentine|heure normale d’Argentine|heure normale d’Argentine|heure normale d’Argentine|\
    heure normale d’Argentine|heure normale d’Argentine|heure normale de l’Atlantique|heure du Paraguay|heure normale de Brasilia|heure normale du Centre|heure normale de l’Atlantique|heure normale de Brasilia|heure normale du Centre|heure normale de l’Atlantique|heure normale de l’Amazonie|heure normale de Colombie|heure des Rocheuses|\
    heure normale d’Argentine|heure des Rocheuses|heure normale de l’Amazonie|heure normale de l’Est|heure du Venezuela|heure normale d’Argentine|heure de Guyane française|heure normale de l’Est|heure du Centre|heure normale du Centre|heure des Rocheuses|heure normale de l’Est|heure normale d’Argentine|heure normale du Centre|heure du Chili|\
    heure normale des Rocheuses|heure normale de l’Amazonie|heure normale de l’Atlantique|heure moyenne de Greenwich|heure normale du Yukon|heure normale des Rocheuses|heure des Rocheuses|heure de l’Est|heure normale de l’Atlantique|heure des Rocheuses|heure normale de l’Acre|heure normale du Centre|heure normale des Rocheuses|\
    heure normale de Brasilia|heure de l’Atlantique|heure de l’Ouest du Groenland|heure de l’Atlantique|heure de l’Est|heure normale de l’Atlantique|heure normale de l’Atlantique|heure normale du Centre|heure de l’Équateur|heure du Guyana|heure de l’Atlantique|heure de Cuba|heure normale du Pacifique mexicain|heure du Centre|heure de l’Est|\
    heure de l’Est|heure du Centre|heure de l’Est|heure de l’Est|heure de l’Est|heure de l’Est|heure des Rocheuses|heure de l’Est|heure normale de l’Est|heure normale d’Argentine|heure de l’Alaska|heure de l’Est|heure normale de l’Atlantique|heure de Bolivie|heure normale du Pérou|heure du Pacifique|heure de l’Est|\
    heure normale de l’Atlantique|heure normale de Brasilia|heure normale du Centre|heure normale de l’Amazonie|heure normale de l’Atlantique|heure normale de l’Atlantique|heure du Centre|heure normale du Pacifique mexicain|heure normale d’Argentine|heure du Centre|heure normale du Centre|heure de l’Alaska|heure normale du Centre|\
    heure de Saint-Pierre-et-Miquelon|heure de l’Atlantique|heure normale du Centre|heure normale de l’Uruguay|heure normale de l’Atlantique|heure de l’Est|heure de l’Est|heure de l’Alaska|heure normale de Fernando de Noronha|heure du Centre|heure du Centre|heure du Centre|heure du Centre|heure normale de l’Est|heure du Suriname|\
    heure normale des Rocheuses|heure de l’Est|heure normale de l’Atlantique|heure normale de l’Amazonie|heure normale de l’Atlantique|heure : Punta Arenas|heure du Centre|heure normale de Brasilia|heure normale du Centre|heure du Centre|heure normale de l’Acre|heure normale de Brasilia|heure du Chili|heure normale de l’Atlantique|\
    heure normale de Brasilia|heure de l’Est du Groenland|heure de l’Alaska|heure normale de l’Atlantique|heure de Terre-Neuve|heure normale de l’Atlantique|heure normale de l’Atlantique|heure normale de l’Atlantique|heure normale de l’Atlantique|heure normale du Centre|heure normale du Centre|heure de l’Atlantique|heure du Pacifique|\
    heure de l’Est|heure normale de l’Atlantique|heure du Pacifique|heure normale du Yukon|heure du Centre|heure de l’Alaska|heure normale de l’Ouest de l’Australie|heure de Davis|heure de Dumont-d’Urville|heure de l’Est de l’Australie|heure de Mawson|heure de la Nouvelle-Zélande|heure : Palmer|heure de Rothera|heure de Syowa|heure : Troll|\
    heure de Vostok|heure de l’Europe centrale|heure normale de l’Arabie|heure de l’Est du Kazakhstan|heure : Jordanie|heure normale de Petropavlovsk-Kamchatski|heure de l’Ouest du Kazakhstan|heure de l’Ouest du Kazakhstan|heure normale du Turkménistan|heure de l’Ouest du Kazakhstan|heure normale de l’Arabie|heure normale de l’Arabie|\
    heure normale de l’Azerbaïdjan|heure d’Indochine|heure normale de Krasnoïarsk|heure de l’Europe de l’Est|heure du Kirghizistan|heure du Brunéi|heure de l’Inde|heure normale de Iakoutsk|heure de l’Inde|heure : Syrie|heure normale du Bangladesh|heure du Timor oriental|heure du Golfe|heure du Tadjikistan|heure de l’Europe de l’Est|\
    heure de l’Europe de l’Est|heure de l’Europe de l’Est|heure normale de Hong Kong|heure normale de Hovd|heure normale d’Irkoutsk|heure de l’Ouest indonésien|heure de l’Est indonésien|heure d’Israël|heure de l’Afghanistan|heure normale de Petropavlovsk-Kamchatski|heure normale du Pakistan|heure du Népal|heure normale de Iakoutsk|\
    heure normale de Krasnoïarsk|heure de la Malaisie|heure de la Malaisie|heure normale de l’Arabie|heure normale de Chine|heure normale de Magadan|heure du Centre indonésien|heure normale des Philippines|heure du Golfe|heure de l’Europe de l’Est|heure normale de Krasnoïarsk|heure normale de Krasnoïarsk|heure normale d’Omsk|\
    heure de l’Ouest du Kazakhstan|heure d’Indochine|heure de l’Ouest indonésien|heure normale de la Corée|heure normale de l’Arabie|heure de l’Est du Kazakhstan|heure de l’Ouest du Kazakhstan|heure du Myanmar|heure normale de l’Arabie|heure d’Indochine|heure normale de Magadan|heure normale de l’Ouzbékistan|heure normale de la Corée|\
    heure normale de Chine|heure de Singapour|heure normale de Magadan|heure normale de Taipei|heure normale de l’Ouzbékistan|heure normale de la Géorgie|heure normale d’Iran|heure du Bhoutan|heure normale du Japon|heure normale de Krasnoïarsk|heure normale d’Oulan-Bator|heure : Ürümqi|heure normale de Vladivostok|heure d’Indochine|\
    heure normale de Vladivostok|heure normale de Iakoutsk|heure normale d’Ekaterinbourg|heure normale de l’Arménie|heure des Açores|heure de l’Atlantique|heure de l’Europe de l’Ouest|heure normale du Cap-Vert|heure de l’Europe de l’Ouest|heure de l’Europe de l’Ouest|heure moyenne de Greenwich|heure de Géorgie du Sud|\
    heure moyenne de Greenwich|heure normale des îles Malouines|heure du centre de l’Australie|heure normale de l’Est de l’Australie|heure du centre de l’Australie|heure normale du centre de l’Australie|heure normale du centre-ouest de l’Australie|heure de l’Est de l’Australie|heure normale de l’Est de l’Australie|heure de Lord Howe|\
    heure de l’Est de l’Australie|heure normale de l’Ouest de l’Australie|heure de l’Est de l’Australie|heure de l’Europe centrale|heure de l’Europe centrale|heure normale de Samara|heure de l’Europe de l’Est|heure de l’Europe centrale|heure de l’Europe centrale|heure de l’Europe centrale|heure de l’Europe centrale|heure de l’Europe de l’Est|\
    heure de l’Europe centrale|heure de l’Europe centrale|heure de l’Europe de l’Est|heure de l’Europe centrale|heure : Irlande|heure de l’Europe centrale|heure : Guernesey|heure de l’Europe de l’Est|heure : île de Man|heure normale de Turquie|heure : Jersey|heure normale de l’Europe de l’Est|heure de l’Europe de l’Est|\
    heure normale de Moscou|heure de l’Europe de l’Ouest|heure de l’Europe centrale|heure : Royaume-Uni|heure de l’Europe centrale|heure de l’Europe centrale|heure de l’Europe centrale|heure de l’Europe de l’Est|heure normale de Moscou|heure de l’Europe centrale|heure normale de Moscou|heure de l’Europe centrale|heure de l’Europe centrale|\
    heure de l’Europe centrale|heure de l’Europe centrale|heure de l’Europe de l’Est|heure de l’Europe centrale|heure normale de Samara|heure de l’Europe centrale|heure de l’Europe centrale|heure normale de Samara|heure normale de Moscou|heure de l’Europe centrale|heure de l’Europe de l’Est|heure de l’Europe centrale|\
    heure de l’Europe de l’Est|heure de l’Europe centrale|heure normale de Samara|heure de l’Europe centrale|heure de l’Europe centrale|heure de l’Europe centrale|heure de l’Europe de l’Est|heure normale de Moscou|heure de l’Europe centrale|heure de l’Europe centrale|heure de l’Europe centrale|heure d’Afrique orientale|\
    heure de l’océan Indien|heure de l’île Christmas|heure des îles Cocos|heure d’Afrique orientale|heure des Terres australes et antarctiques françaises|heure des Seychelles|heure des Maldives|heure normale de Maurice|heure d’Afrique orientale|heure de la Réunion|heure normale d’Apia|heure de la Nouvelle-Zélande|heure : Bougainville|\
    heure des îles Chatham|heure de l’île de Pâques|heure normale du Vanuatu|heure des îles Phoenix|heure de Tokelau|heure normale des îles Fidji|heure des Tuvalu|heure des îles Galápagos|heure des îles Gambier|heure des îles Salomon|heure des Chamorro|heure normale d’Hawaï-Aléoutiennes|heure des îles de la Ligne|heure de Kosrae|\
    heure des îles Marshall|heure des îles Marshall|heure des îles Marquises|heure normale des Samoa|heure de Nauru|heure de Nioué|heure de l’île Norfolk|heure normale de la Nouvelle-Calédonie|heure normale des Samoa|heure des Palaos|heure des îles Pitcairn|heure de l’île de Pohnpei|heure de la Papouasie-Nouvelle-Guinée|\
    heure normale des îles Cook|heure des Chamorro|heure de Tahiti|heure des îles Gilbert|heure normale des Tonga|heure de Chuuk|heure de l’île Wake|heure de Wallis-et-Futuna");

#[rustfmt::skip]
const FR_FR_CA_NAMES: NamesData = NamesData {
    regions: &FR_NAMES_REGIONS_1,
    languages: &FR_NAMES_LANGUAGES_1,
    currencies: &FR_NAMES_CURRENCIES_1,
    language_dialects: &FR_NAMES_LANGUAGE_DIALECTS_1,
    zones: &FR_NAMES_ZONES_1,
    ..FR_NAMES
};

#[rustfmt::skip]
pub(super) static FR_CA: LocaleData = LocaleData { number: FR_FR_CA_NUMBER, date: FR_FR_CA_DATE, names: FR_FR_CA_NAMES };

#[rustfmt::skip]
const FR_FR_CH_NUMBER: NumberData = NumberData {
    grouping: '\'',
    currency_decimal: '.',
    currency_grouping: '\'',
    percent_positive: "{number}{percent}",
    percent_negative: "{minus}{number}{percent}",
    ..FR_NUMBER
};

#[rustfmt::skip]
const FR_DATE_DATE_PATTERNS_2: [&str; 4] = ["dd'.'MM'.'yy", "d' 'MMM' 'yyyy", "d' 'MMMM' 'yyyy", "EEEE', 'd' 'MMMM' 'yyyy"];

#[rustfmt::skip]
const FR_DATE_TIME_PATTERNS_2: [&str; 4] = ["HH':'mm", "HH':'mm':'ss", "HH':'mm':'ss' 'z", "HH'.'mm':'ss' h 'zzzz"];

#[rustfmt::skip]
const FR_FR_CH_DATE: DateData = DateData {
    date_patterns: FR_DATE_DATE_PATTERNS_2,
    time_patterns: FR_DATE_TIME_PATTERNS_2,
    ..FR_DATE
};

#[rustfmt::skip]
static FR_NAMES_LANGUAGES_2: LanguageNames = Names::new("afar|abkhaze|avestique|afrikaans|akan|amharique|aragonais|arabe|assamais|avar|aymara|azerbaïdjanais|bachkir|biélorusse|bulgare|bhodjpouri|bichelamar|bambara|bengali|tibétain|breton|bosniaque|catalan|tchétchène|chamorro|corse|cree|tchèque|slavon d’église|tchouvache|gallois|danois|allemand|maldivien|dzongkha|éwé|grec|anglais|espéranto|\
    espagnol|estonien|basque|persan|peul|finnois|fidjien|féroïen|français|frison occidental|irlandais|gaélique écossais|galicien|guarani|goudjrati|mannois|haoussa|hébreu|hindi|hiri motu|croate|créole haïtien|hongrois|arménien|héréro|interlingua|indonésien|interlingue|igbo|yi du Sichuan|inupiaq|indonésien|ido|islandais|italien|inuktitut|\
    hébreu|japonais|yiddish|javanais|javanais|géorgien|kikongo|kikuyu|kuanyama|kazakh|groenlandais|khmer|kannada|coréen|kanouri|cachemiri|kurde|komi|cornique|kirghize|latin|luxembourgeois|ganda|limbourgeois|lingala|lao|lituanien|luba-katanga (kiluba)|letton|malgache|marshallais|maori|macédonien|malayalam|mongol|roumain|marathi|malais|maltais|\
    birman|nauruan|norvégien bokmål|ndébélé du Nord|népalais|ndonga|néerlandais|norvégien nynorsk|norvégien|ndébélé du Sud|navajo|chewa|occitan|ojibwa|oromo|odia|ossète|pendjabi|pali|polonais|pachto|portugais|quechua|romanche|roundi|roumain|russe|kinyarwanda|sanskrit|sarde|sindhi|same du Nord|sango|serbe (latin)|cingalais|slovaque|slovène|\
    samoan|shona|somali|albanais|serbe|swati|sotho du Sud|soundanais|suédois|swahili|tamoul|télougou|tadjik|thaï|tigrigna|turkmène|filipino|tswana|tongien|turc|tsonga|tatar|akan|tahitien|ouïghour|ukrainien|ourdou|ouzbek|venda|vietnamien|volapük|wallon|wolof|xhosa|yiddish|yoruba|zhuang|chinois|zoulou");

#[rustfmt::skip]
const FR_FR_CH_NAMES: NamesData = NamesData {
    languages: &FR_NAMES_LANGUAGES_2,
    ..FR_NAMES
};

#[rustfmt::skip]
pub(super) static FR_CH: LocaleData = LocaleData { number: FR_FR_CH_NUMBER, date: FR_FR_CH_DATE, names: FR_FR_CH_NAMES };

#[rustfmt::skip]
const FR_DATE_DATE_PATTERNS_3: [&str; 4] = ["d'/'MM'/'yy", "d' 'MMM' 'yyyy", "d' 'MMMM' 'yyyy", "EEEE' 'd' 'MMMM' 'yyyy"];

#[rustfmt::skip]
const FR_DATE_TIME_PATTERNS_3: [&str; 4] = ["HH':'mm", "HH':'mm':'ss", "HH':'mm':'ss' 'z", "H' h 'mm' min 'ss' s 'zzzz"];

#[rustfmt::skip]
const FR_FR_BE_DATE: DateData = DateData {
    date_patterns: FR_DATE_DATE_PATTERNS_3,
    time_patterns: FR_DATE_TIME_PATTERNS_3,
    ..FR_DATE
};

#[rustfmt::skip]
static FR_NAMES_REGIONS_2: RegionNames = Names::new("Andorre|Émirats arabes unis|Afghanistan|Antigua-et-Barbuda|Anguilla|Albanie|Arménie|Angola|Antarctique|Argentine|Samoa américaines|Autriche|Australie|Aruba|Îles Åland|Azerbaïdjan|Bosnie-Herzégovine|Barbade|Bangladesh|Belgique|Burkina Faso|Bulgarie|Bahreïn|Burundi|Bénin|Saint-Barthélemy|Bermudes|Brunei|Bolivie|Pays-Bas caribéens|Brésil|\
    Bahamas|Bhoutan|Île Bouvet|Botswana|Biélorussie|Belize|Canada|Îles Cocos|Congo-Kinshasa|République centrafricaine|Congo-Brazzaville|Suisse|Côte d’Ivoire|Îles Cook|Chili|Cameroun|Chine|Colombie|Costa Rica|Cuba|Cap-Vert|Curaçao|Île Christmas|Chypre|Tchéquie|Allemagne|Djibouti|Danemark|Dominique|République dominicaine|Algérie|Équateur|\
    Estonie|Égypte|Sahara occidental|Érythrée|Espagne|Éthiopie|Finlande|Fidji|Îles Malouines|Micronésie|Îles Féroé|France|Gabon|Royaume-Uni|Grenade|Géorgie|Guyane française|Guernesey|Ghana|Gibraltar|Groenland|Gambie|Guinée|Guadeloupe|Guinée équatoriale|Grèce|Îles Géorgie du Sud et Sandwich du Sud|Guatemala|Guam|Guinée-Bissau|Guyana|\
    R.A.S. chinoise de Hong Kong|Îles Heard-et-MacDonald|Honduras|Croatie|Haïti|Hongrie|Indonésie|Irlande|Israël|Île de Man|Inde|Territoire britannique de l’océan Indien|Irak|Iran|Islande|Italie|Jersey|Jamaïque|Jordanie|Japon|Kenya|Kirghizstan|Cambodge|Kiribati|Comores|Saint-Christophe-et-Niévès|Corée du Nord|Corée du Sud|Koweït|Îles Caïmans|\
    Kazakhstan|Laos|Liban|Sainte-Lucie|Liechtenstein|Sri Lanka|Liberia|Lesotho|Lituanie|Luxembourg|Lettonie|Libye|Maroc|Monaco|Moldavie|Monténégro|Saint-Martin|Madagascar|Îles Marshall|Macédoine du Nord|Mali|Myanmar (Birmanie)|Mongolie|R.A.S. chinoise de Macao|Îles Mariannes du Nord|Martinique|Mauritanie|Montserrat|Malte|Maurice|Maldives|\
    Malawi|Mexique|Malaisie|Mozambique|Namibie|Nouvelle-Calédonie|Niger|Île Norfolk|Nigeria|Nicaragua|Pays-Bas|Norvège|Népal|Nauru|Niue|Nouvelle-Zélande|Oman|Panama|Pérou|Polynésie française|Papouasie-Nouvelle-Guinée|Philippines|Pakistan|Pologne|Saint-Pierre-et-Miquelon|Îles Pitcairn|Porto Rico|Territoires palestiniens|Portugal|Palaos|\
    Paraguay|Qatar|La Réunion|Roumanie|Serbie|Russie|Rwanda|Arabie saoudite|Îles Salomon|Seychelles|Soudan|Suède|Singapour|Sainte-Hélène|Slovénie|Svalbard et Jan Mayen|Slovaquie|Sierra Leone|Saint-Marin|Sénégal|Somalie|Suriname|Soudan du Sud|Sao Tomé-et-Principe|Salvador|Saint-Martin (partie néerlandaise)|Syrie|Eswatini|\
    Îles Turques-et-Caïques|Tchad|Terres australes françaises|Togo|Thaïlande|Tadjikistan|Tokelau|Timor oriental|Turkménistan|Tunisie|Tonga|Turquie|Trinité-et-Tobago|Tuvalu|Taïwan|Tanzanie|Ukraine|Ouganda|Îles mineures éloignées des États-Unis|États-Unis|Uruguay|Ouzbékistan|État de la Cité du Vatican|Saint-Vincent-et-les Grenadines|Venezuela|\
    Îles Vierges britanniques|Îles Vierges des États-Unis|Viêt Nam|Vanuatu|Wallis-et-Futuna|Samoa|Yémen|Mayotte|Afrique du Sud|Zambie|Zimbabwe");

#[rustfmt::skip]
static FR_NAMES_LANGUAGES_3: LanguageNames = Names::new("afar|abkhaze|avestique|afrikaans|akan|amharique|aragonais|arabe|assamais|avar|aymara|azerbaïdjanais|bachkir|biélorusse|bulgare|bhodjpouri|bichelamar|bambara|bengali|tibétain|breton|bosniaque|catalan|tchétchène|chamorro|corse|cree|tchèque|slavon d’église|tchouvache|gallois|danois|allemand|maldivien|dzongkha|éwé|grec|anglais|espéranto|\
    espagnol|estonien|basque|persan|peul|finnois|fidjien|féroïen|français|frison occidental|irlandais|gaélique écossais|galicien|guarani|gujarati|mannois|haoussa|hébreu|hindi|hiri motu|croate|créole haïtien|hongrois|arménien|héréro|interlingua|indonésien|interlingue|igbo|yi du Sichuan|inupiaq|indonésien|ido|islandais|italien|inuktitut|hébreu|\
    japonais|yiddish|javanais|javanais|géorgien|kikongo|kikuyu|kuanyama|kazakh|groenlandais|khmer|kannada|coréen|kanouri|cachemiri|kurde|komi|cornique|kirghize|latin|luxembourgeois|ganda|limbourgeois|lingala|lao|lituanien|luba-katanga (kiluba)|letton|malgache|marshallais|maori|macédonien|malayalam|mongol|roumain|marathi|malais|maltais|birman|\
    nauruan|norvégien bokmål|ndébélé du Nord|népalais|ndonga|néerlandais|norvégien nynorsk|norvégien|ndébélé du Sud|navajo|chewa|occitan|ojibwa|oromo|odia|ossète|pendjabi|pali|polonais|pachto|portugais|quechua|romanche|roundi|roumain|russe|kinyarwanda|sanskrit|sarde|sindhi|same du Nord|sango|serbe (latin)|cingalais|slovaque|slovène|samoan|\
    shona|somali|albanais|serbe|swati|sotho du Sud|soundanais|suédois|swahili|tamoul|télougou|tadjik|thaï|tigrigna|turkmène|filipino|tswana|tongien|turc|tsonga|tatar|akan|tahitien|ouïghour|ukrainien|ourdou|ouzbek|venda|vietnamien|volapük|wallon|wolof|xhosa|yiddish|yoruba|zhuang|chinois|zoulou");

#[rustfmt::skip]
const FR_FR_BE_NAMES: NamesData = NamesData {
    regions: &FR_NAMES_REGIONS_2,
    languages: &FR_NAMES_LANGUAGES_3,
    ..FR_NAMES
};

#[rustfmt::skip]
pub(super) static FR_BE: LocaleData = LocaleData { date: FR_FR_BE_DATE, names: FR_FR_BE_NAMES, ..FR_BASE };
