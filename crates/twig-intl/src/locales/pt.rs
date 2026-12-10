// Generated from ICU 78.3 (CLDR 48.0); do not edit.

use super::{
    CurrencyNames, CurrencySymbols, DateData, LanguageNames, LocaleData, LocaleNames, MonthNames, Names,
    NamesData, NumberData, RegionNames, WeekdayNames, ZoneNames,
};

#[rustfmt::skip]
static PT_NUMBER_CURRENCY_SYMBOLS: CurrencySymbols = CurrencySymbols::new(&[
    (7u16, "AU$"), (19u16, "R$"), (25u16, "CA$"), (29u16, "CN¥"),
    (43u16, "€"), (46u16, "£"), (54u16, "HK$"), (60u16, "₪"),
    (61u16, "₹"), (67u16, "JP¥"), (73u16, "₩"), (94u16, "MX$"),
    (102u16, "NZ$"), (132u16, "฿"), (139u16, "NT$"), (143u16, "US$"),
    (147u16, "₫"), (150u16, "FCFA"), (151u16, "EC$"), (152u16, "Cg."),
    (154u16, "F CFA"), (155u16, "CFPF"),
]);

#[rustfmt::skip]
const PT_NUMBER: NumberData = NumberData {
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
    currency_positive: "{currency} {number}",
    currency_negative: "{minus}{currency} {number}",
    currency_symbols: &PT_NUMBER_CURRENCY_SYMBOLS,
};

#[rustfmt::skip]
const PT_DATE_MONTHS_FORMAT_WIDE: MonthNames = MonthNames::new([
    "janeiro", "fevereiro", "março", "abril",
    "maio", "junho", "julho", "agosto",
    "setembro", "outubro", "novembro", "dezembro",
]);

#[rustfmt::skip]
const PT_DATE_MONTHS_FORMAT_ABBREVIATED: MonthNames = MonthNames::new([
    "jan.", "fev.", "mar.", "abr.",
    "mai.", "jun.", "jul.", "ago.",
    "set.", "out.", "nov.", "dez.",
]);

#[rustfmt::skip]
const PT_DATE_WEEKDAYS_WIDE: WeekdayNames = WeekdayNames::new([
    "domingo", "segunda-feira", "terça-feira", "quarta-feira",
    "quinta-feira", "sexta-feira", "sábado",
]);

#[rustfmt::skip]
const PT_DATE_WEEKDAYS_ABBREVIATED: WeekdayNames = WeekdayNames::new([
    "dom.", "seg.", "ter.", "qua.",
    "qui.", "sex.", "sáb.",
]);

#[rustfmt::skip]
const PT_DATE_DATE_PATTERNS: [&str; 4] = ["dd'/'MM'/'yyyy", "d' de 'MMM' de 'yyyy", "d' de 'MMMM' de 'yyyy", "EEEE', 'd' de 'MMMM' de 'yyyy"];

#[rustfmt::skip]
const PT_DATE_TIME_PATTERNS: [&str; 4] = ["HH':'mm", "HH':'mm':'ss", "HH':'mm':'ss' 'z", "HH':'mm':'ss' 'zzzz"];

#[rustfmt::skip]
const PT_DATE_DATETIME_PATTERNS: [&str; 4] = ["{date}, {time}", "{date}, {time}", "{date} às {time}", "{date} às {time}"];

#[rustfmt::skip]
const PT_DATE: DateData = DateData {
    months_format_wide: PT_DATE_MONTHS_FORMAT_WIDE,
    months_format_abbreviated: PT_DATE_MONTHS_FORMAT_ABBREVIATED,
    months_standalone_wide: PT_DATE_MONTHS_FORMAT_WIDE,
    months_standalone_abbreviated: PT_DATE_MONTHS_FORMAT_ABBREVIATED,
    weekdays_wide: PT_DATE_WEEKDAYS_WIDE,
    weekdays_abbreviated: PT_DATE_WEEKDAYS_ABBREVIATED,
    first_weekday: 0u8,
    am: "AM",
    pm: "PM",
    date_patterns: PT_DATE_DATE_PATTERNS,
    flexible_am: "AM",
    flexible_pm: "PM",
    time_patterns: PT_DATE_TIME_PATTERNS,
    datetime_patterns: PT_DATE_DATETIME_PATTERNS,
};

#[rustfmt::skip]
static PT_NAMES_REGIONS: RegionNames = Names::new("Andorra|Emirados Árabes Unidos|Afeganistão|Antígua e Barbuda|Anguila|Albânia|Armênia|Angola|Antártida|Argentina|Samoa Americana|Áustria|Austrália|Aruba|Ilhas Aland|Azerbaijão|Bósnia e Herzegovina|Barbados|Bangladesh|Bélgica|Burquina Faso|Bulgária|Barein|Burundi|Benin|São Bartolomeu|Bermudas|Brunei|Bolívia|Países Baixos Caribenhos|Brasil|\
    Bahamas|Butão|Ilha Bouvet|Botsuana|Bielorrússia|Belize|Canadá|Ilhas Cocos (Keeling)|Congo - Kinshasa|República Centro-Africana|República do Congo|Suíça|Costa do Marfim|Ilhas Cook|Chile|Camarões|China|Colômbia|Costa Rica|Cuba|Cabo Verde|Curaçao|Ilha Christmas|Chipre|Tchéquia|Alemanha|Djibuti|Dinamarca|Dominica|República Dominicana|Argélia|\
    Equador|Estônia|Egito|Saara Ocidental|Eritreia|Espanha|Etiópia|Finlândia|Fiji|Ilhas Malvinas|Micronésia|Ilhas Faroé|França|Gabão|Reino Unido|Granada|Geórgia|Guiana Francesa|Guernsey|Gana|Gibraltar|Groenlândia|Gâmbia|Guiné|Guadalupe|Guiné Equatorial|Grécia|Ilhas Geórgia do Sul e Sandwich do Sul|Guatemala|Guam|Guiné-Bissau|Guiana|\
    Hong Kong, RAE da China|Ilhas Heard e McDonald|Honduras|Croácia|Haiti|Hungria|Indonésia|Irlanda|Israel|Ilha de Man|Índia|Território Britânico do Oceano Índico|Iraque|Irã|Islândia|Itália|Jersey|Jamaica|Jordânia|Japão|Quênia|Quirguistão|Camboja|Quiribati|Comores|São Cristóvão e Névis|Coreia do Norte|Coreia do Sul|Kuwait|Ilhas Cayman|\
    Cazaquistão|Laos|Líbano|Santa Lúcia|Liechtenstein|Sri Lanka|Libéria|Lesoto|Lituânia|Luxemburgo|Letônia|Líbia|Marrocos|Mônaco|Moldávia|Montenegro|São Martinho|Madagascar|Ilhas Marshall|Macedônia do Norte|Mali|Mianmar (Birmânia)|Mongólia|Macau, RAE da China|Ilhas Marianas do Norte|Martinica|Mauritânia|Montserrat|Malta|Maurício|Maldivas|\
    Malaui|México|Malásia|Moçambique|Namíbia|Nova Caledônia|Níger|Ilha Norfolk|Nigéria|Nicarágua|Países Baixos|Noruega|Nepal|Nauru|Niue|Nova Zelândia|Omã|Panamá|Peru|Polinésia Francesa|Papua-Nova Guiné|Filipinas|Paquistão|Polônia|São Pedro e Miquelão|Ilhas Pitcairn|Porto Rico|Territórios palestinos|Portugal|Palau|Paraguai|Catar|Reunião|\
    Romênia|Sérvia|Rússia|Ruanda|Arábia Saudita|Ilhas Salomão|Seicheles|Sudão|Suécia|Singapura|Santa Helena|Eslovênia|Svalbard e Jan Mayen|Eslováquia|Serra Leoa|San Marino|Senegal|Somália|Suriname|Sudão do Sul|São Tomé e Príncipe|El Salvador|Sint Maarten|Síria|Essuatíni|Ilhas Turcas e Caicos|Chade|Territórios Franceses do Sul|Togo|Tailândia|\
    Tadjiquistão|Tokelau|Timor-Leste|Turcomenistão|Tunísia|Tonga|Turquia|Trinidad e Tobago|Tuvalu|Taiwan|Tanzânia|Ucrânia|Uganda|Ilhas Menores Distantes dos EUA|Estados Unidos|Uruguai|Uzbequistão|Cidade do Vaticano|São Vicente e Granadinas|Venezuela|Ilhas Virgens Britânicas|Ilhas Virgens Americanas|Vietnã|Vanuatu|Wallis e Futuna|Samoa|Iêmen|\
    Mayotte|África do Sul|Zâmbia|Zimbábue");

#[rustfmt::skip]
static PT_NAMES_LANGUAGES: LanguageNames = Names::new("afar|abcázio|avéstico|africâner|akan|amárico|aragonês|árabe|assamês|avárico|aimará|azerbaijano|bashkir|bielorrusso|búlgaro|bhojpuri|bislamá|bambara|bengali|tibetano|bretão|bósnio|catalão|checheno|chamorro|corso|cree|tcheco|eslavo eclesiástico|tchuvache|galês|dinamarquês|alemão|divehi|dzonga|ewe|grego|inglês|esperanto|espanhol|estoniano|\
    basco|persa|fula|finlandês|fijiano|feroês|francês|frísio ocidental|irlandês|gaélico escocês|galego|guarani|guzerate|manx|hauçá|hebraico|hindi|hiri motu|croata|haitiano|húngaro|armênio|herero|interlíngua|indonésio|interlingue|igbo|sichuan yi|inupiaque|indonésio|ido|islandês|italiano|inuktitut|hebraico|japonês|iídiche|javanês|javanês|\
    georgiano|congolês|quicuio|cuanhama|cazaque|groenlandês|khmer|canarim|coreano|canúri|caxemira|curdo|komi|córnico|quirguiz|latim|luxemburguês|luganda|limburguês|lingala|laosiano|lituano|luba-catanga|letão|malgaxe|marshalês|maori|macedônio|malaiala|mongol|romeno|marati|malaio|maltês|birmanês|nauruano|bokmål norueguês|ndebele do norte|\
    nepalês|dongo|holandês|nynorsk norueguês|norueguês|ndebele do sul|navajo|nianja|occitânico|ojibwa|oromo|oriá|osseto|panjabi|páli|polonês|pashto|português|quíchua|romanche|rundi|romeno|russo|quiniaruanda|sânscrito|sardo|sindi|sami setentrional|sango|sérvio (latim)|cingalês|eslovaco|esloveno|samoano|xona|somali|albanês|sérvio|suázi|\
    soto do sul|sundanês|sueco|suaíli|tâmil|télugo|tadjique|tailandês|tigrínia|turcomeno|filipino|tswana|tonganês|turco|tsonga|tártaro|akan|taitiano|uigur|ucraniano|urdu|uzbeque|venda|vietnamita|volapuque|valão|uolofe|xhosa|iídiche|iorubá|zhuang|chinês|zulu");

#[rustfmt::skip]
static PT_NAMES_CURRENCIES: CurrencyNames = Names::new("Dirham dos Emirados Árabes Unidos|Afegane afegão|Lek albanês|Dram armênio|Florim das Antilhas Holandesas|Kwanza angolano|Peso argentino|Dólar australiano|Florim arubano|Manat azeri|Marco conversível da Bósnia e Herzegovina|Dólar barbadense|Taka bengali|Lev búlgaro|Dinar bareinita|Franco burundiano|Dólar bermudense|Dólar bruneano|\
    Boliviano da Bolívia|Real brasileiro|Dólar bahamense|Ngultrum butanês|Pula botsuanesa|Rublo bielorrusso|Dólar belizenho|Dólar canadense|Franco congolês|Franco suíço|Peso chileno|Yuan chinês|Peso colombiano|Colón costarriquenho|Peso cubano conversível|Peso cubano|Escudo cabo-verdiano|Coroa tcheca|Franco djiboutiano|Coroa dinamarquesa|\
    Peso dominicano|Dinar argelino|Libra egípcia|Nakfa da Eritreia|Birr etíope|Euro|Dólar fijiano|Libra malvinense|Libra esterlina|Lari georgiano|Cedi ganês|Libra de Gibraltar|Dalasi gambiano|Franco guineano|Quetzal guatemalteco|Dólar guianense|Dólar de Hong Kong|Lempira hondurenha|Kuna croata|Gourde haitiano|Florim húngaro|Rupia indonésia|\
    Novo shekel israelense|Rupia indiana|Dinar iraquiano|Rial iraniano|Coroa islandesa|Dólar jamaicano|Dinar jordaniano|Iene japonês|Xelim queniano|Som quirguiz|Riel cambojano|Franco comoriano|Won norte-coreano|Won sul-coreano|Dinar kuwaitiano|Dólar das Ilhas Cayman|Tenge cazaque|Kip laosiano|Libra libanesa|Rupia cingalesa|Dólar liberiano|\
    Loti lesotiano|Dinar líbio|Dirham marroquino|Leu moldávio|Ariary malgaxe|Dinar macedônio|Quiate mianmarense|Tugrik mongol|Pataca macaense|Ouguiya mauritana|Rupia mauriciana|Rupia maldivana|Kwacha malauiana|Peso mexicano|Ringgit malaio|Metical moçambicano|Dólar namibiano|Naira nigeriana|Córdoba nicaraguense|Coroa norueguesa|Rupia nepalesa|\
    Dólar neozelandês|Rial omanense|Balboa panamenho|Novo sol peruano|Kina papuásia|Peso filipino|Rupia paquistanesa|Zloty polonês|Guarani paraguaio|Rial catariano|Leu romeno|Dinar sérvio|Rublo russo|Franco ruandês|Riyal saudita|Dólar das Ilhas Salomão|Rupia seichelense|Libra sudanesa|Coroa sueca|Dólar singapuriano|Libra de Santa Helena|\
    Leone de Serra Leoa|Leone de Serra Leoa (1964—2022)|Xelim somali|Dólar surinamês|Libra sul-sudanesa|Dobra de São Tomé e Príncipe|Colom salvadorenho|Libra síria|Lilangeni suazi|Baht tailandês|Somoni tadjique|Manat turcomeno|Dinar tunisiano|Paʻanga tonganesa|Lira turca|Dólar de Trinidad e Tobago|Novo dólar taiwanês|Xelim tanzaniano|\
    Hryvnia ucraniano|Xelim ugandense|Dólar americano|Peso uruguaio|Som uzbeque|Bolívar venezuelano|Dong vietnamita|Vatu de Vanuatu|Tala samoano|Franco CFA de BEAC|Dólar do Caribe Oriental|Florim do Caribe|Direitos Especiais de Giro|Franco CFA de BCEAO|Franco CFP|XSU|Rial iemenita|Rand sul-africano|Kwacha zambiano|Ouro zimbabueano|\
    Dólar do Zimbábue (2009)");

#[rustfmt::skip]
static PT_NAMES_LANGUAGE_DIALECTS: LocaleNames = Names::new("búlgaro (Bulgária)|catalão (Espanha)|tcheco (Tchéquia)|dinamarquês (Dinamarca)|alemão (Áustria)|alto alemão (Suíça)|alemão (Alemanha)|grego (Grécia)|inglês (Reino Unido)|inglês (Estados Unidos)|espanhol (Espanha)|espanhol (México)|espanhol (Estados Unidos)|estoniano (Estônia)|finlandês (Finlândia)|francês (Bélgica)|francês (Canadá)|\
    francês (Suíça)|francês (França)|irlandês (Irlanda)|croata (Croácia)|húngaro (Hungria)|islandês (Islândia)|italiano (Suíça)|italiano (Itália)|japonês (Japão)|lituano (Lituânia)|letão (Letônia)|maltês (Malta)|bokmål norueguês (Noruega)|flamengo|holandês (Países Baixos)|polonês (Polônia)|português (Brasil)|português (Portugal)|\
    romeno (Romênia)|russo (Rússia)|eslovaco (Eslováquia)|esloveno (Eslovênia)|sérvio (cirílico, Sérvia)|sérvio (latim)|sueco (Suécia)|turco (Turquia)|ucraniano (Ucrânia)|chinês (Hong Kong, RAE da China)|chinês simplificado|chinês (simplificado, China)|chinês tradicional|chinês (tradicional, Hong Kong, RAE da China)|\
    chinês (tradicional, Macau, RAE da China)|chinês (tradicional, Taiwan)|chinês (Macau, RAE da China)|chinês (Taiwan)");

#[rustfmt::skip]
static PT_NAMES_ZONES: ZoneNames = Names::new("Horário do Meridiano de Greenwich|Horário do Meridiano de Greenwich|Horário da África Oriental|Horário Padrão da Europa Central|Horário da África Oriental|Horário do Meridiano de Greenwich|Horário da África Ocidental|Horário do Meridiano de Greenwich|Horário do Meridiano de Greenwich|Horário da África Central|Horário da África Ocidental|\
    Horário da África Central|Horário da Europa Oriental|Horário Marrocos|Horário da Europa Central|Horário do Meridiano de Greenwich|Horário do Meridiano de Greenwich|Horário da África Oriental|Horário da África Oriental|Horário da África Ocidental|Horário Saara Ocidental|Horário do Meridiano de Greenwich|Horário da África Central|\
    Horário da África Central|Horário da África do Sul|Horário da África Central|Horário da África Oriental|Horário da África Central|Horário da África Central|Horário da África Ocidental|Horário da África Ocidental|Horário da África Ocidental|Horário do Meridiano de Greenwich|Horário da África Ocidental|Horário da África Central|\
    Horário da África Central|Horário da África Ocidental|Horário da África Central|Horário da África do Sul|Horário da África do Sul|Horário da África Oriental|Horário do Meridiano de Greenwich|Horário da África Oriental|Horário da África Ocidental|Horário da África Ocidental|Horário do Meridiano de Greenwich|\
    Horário do Meridiano de Greenwich|Horário da África Ocidental|Horário do Meridiano de Greenwich|Horário Padrão da Europa Oriental|Horário Padrão da Europa Central|Horário da África Central|Horário do Havaí e Ilhas Aleutas|Horário do Alasca|Horário Padrão do Atlântico|Horário Padrão do Atlântico|Horário Padrão de Brasília|\
    Horário Padrão da Argentina|Horário Padrão da Argentina|Horário Padrão da Argentina|Horário Padrão da Argentina|Horário Padrão da Argentina|Horário Padrão da Argentina|Horário Padrão da Argentina|Horário Padrão do Atlântico|Horário do Paraguai|Horário Padrão de Brasília|Horário Padrão Central|Horário Padrão do Atlântico|\
    Horário Padrão de Brasília|Horário Padrão Central|Horário Padrão do Atlântico|Horário Padrão do Amazonas|Horário Padrão da Colômbia|Horário das Montanhas|Horário Padrão da Argentina|Horário das Montanhas|Horário Padrão do Amazonas|Horário Padrão do Leste|Horário da Venezuela|Horário Padrão da Argentina|Horário da Guiana Francesa|\
    Horário Padrão do Leste|Horário Central|Horário Padrão Central|Horário das Montanhas|Horário Padrão do Leste|Horário Padrão da Argentina|Horário Padrão Central|Horário do Chile|Horário Padrão das Montanhas|Horário Padrão do Amazonas|Horário Padrão do Atlântico|Horário do Meridiano de Greenwich|Horário do Yukon|\
    Horário Padrão das Montanhas|Horário das Montanhas|Horário do Leste|Horário Padrão do Atlântico|Horário das Montanhas|Horário Padrão do Acre|Horário Padrão Central|Horário Padrão das Montanhas|Horário Padrão de Brasília|Horário do Atlântico|Horário da Groenlândia Ocidental|Horário do Atlântico|Horário do Leste|Horário Padrão do Atlântico|\
    Horário Padrão do Atlântico|Horário Padrão Central|Horário do Equador|Horário da Guiana|Horário do Atlântico|Horário de Cuba|Horário Padrão do Pacífico Mexicano|Horário Central|Horário do Leste|Horário do Leste|Horário Central|Horário do Leste|Horário do Leste|Horário do Leste|Horário do Leste|Horário das Montanhas|Horário do Leste|\
    Horário Padrão do Leste|Horário Padrão da Argentina|Horário do Alasca|Horário do Leste|Horário Padrão do Atlântico|Horário da Bolívia|Horário Padrão do Peru|Horário do Pacífico|Horário do Leste|Horário Padrão do Atlântico|Horário Padrão de Brasília|Horário Padrão Central|Horário Padrão do Amazonas|Horário Padrão do Atlântico|\
    Horário Padrão do Atlântico|Horário Central|Horário Padrão do Pacífico Mexicano|Horário Padrão da Argentina|Horário Central|Horário Padrão Central|Horário do Alasca|Horário Padrão Central|Horário de São Pedro e Miquelão|Horário do Atlântico|Horário Padrão Central|Horário Padrão do Uruguai|Horário Padrão do Atlântico|Horário do Leste|\
    Horário do Leste|Horário do Alasca|Horário Padrão de Fernando de Noronha|Horário Central|Horário Central|Horário Central|Horário Central|Horário Padrão do Leste|Horário do Suriname|Horário Padrão das Montanhas|Horário do Leste|Horário Padrão do Atlântico|Horário Padrão do Amazonas|Horário Padrão do Atlântico|Horário Punta Arenas|\
    Horário Central|Horário Padrão de Brasília|Horário Padrão Central|Horário Central|Horário Padrão do Acre|Horário Padrão de Brasília|Horário do Chile|Horário Padrão do Atlântico|Horário Padrão de Brasília|Horário da Groelândia Oriental|Horário do Alasca|Horário Padrão do Atlântico|Horário da Terra Nova|Horário Padrão do Atlântico|\
    Horário Padrão do Atlântico|Horário Padrão do Atlântico|Horário Padrão do Atlântico|Horário Padrão Central|Horário Padrão Central|Horário do Atlântico|Horário do Pacífico|Horário do Leste|Horário Padrão do Atlântico|Horário do Pacífico|Horário do Yukon|Horário Central|Horário do Alasca|Horário Padrão da Austrália Ocidental|\
    Horário de Davis|Horário de Dumont-d’Urville|Horário da Austrália Oriental|Horário de Mawson|Horário da Nova Zelândia|Horário Palmer|Horário de Rothera|Horário de Syowa|Horário Troll|Horário de Vostok|Horário da Europa Central|Horário Padrão da Arábia|Horário do Cazaquistão Oriental|Horário Jordânia|\
    Horário Padrão de Petropavlovsk-Kamchatski|Horário do Cazaquistão Ocidental|Horário do Cazaquistão Ocidental|Horário Padrão do Turcomenistão|Horário do Cazaquistão Ocidental|Horário Padrão da Arábia|Horário Padrão da Arábia|Horário Padrão do Arzeibaijão|Horário da Indochina|Horário Padrão de Krasnoyarsk|Horário da Europa Oriental|\
    Horário do Quirguistão|Horário de Brunei Darussalam|Horário Padrão da Índia|Horário Padrão de Yakutsk|Horário Padrão da Índia|Horário Síria|Horário Padrão de Bangladesh|Horário do Timor-Leste|Horário do Golfo|Horário do Tajiquistão|Horário da Europa Oriental|Horário da Europa Oriental|Horário da Europa Oriental|\
    Horário Padrão de Hong Kong|Horário Padrão de Hovd|Horário Padrão de Irkutsk|Horário da Indonésia Ocidental|Horário da Indonésia Oriental|Horário de Israel|Horário do Afeganistão|Horário Padrão de Petropavlovsk-Kamchatski|Horário Padrão do Paquistão|Horário do Nepal|Horário Padrão de Yakutsk|Horário Padrão de Krasnoyarsk|\
    Horário da Malásia|Horário da Malásia|Horário Padrão da Arábia|Horário Padrão da China|Horário Padrão de Magadan|Horário da Indonésia Central|Horário Padrão das Filipinas|Horário do Golfo|Horário da Europa Oriental|Horário Padrão de Krasnoyarsk|Horário Padrão de Krasnoyarsk|Horário Padrão de Omsk|Horário do Cazaquistão Ocidental|\
    Horário da Indochina|Horário da Indonésia Ocidental|Horário Padrão da Coreia|Horário Padrão da Arábia|Horário do Cazaquistão Oriental|Horário do Cazaquistão Ocidental|Horário de Mianmar|Horário Padrão da Arábia|Horário da Indochina|Horário Padrão de Magadan|Horário Padrão do Uzbequistão|Horário Padrão da Coreia|Horário Padrão da China|\
    Horário Padrão de Singapura|Horário Padrão de Magadan|Horário Padrão de Taipei|Horário Padrão do Uzbequistão|Horário Padrão da Geórgia|Horário Padrão do Irã|Horário do Butão|Horário Padrão do Japão|Horário Padrão de Krasnoyarsk|Horário Padrão de Ulan Bator|Horário Ürümqi|Horário Padrão de Vladivostok|Horário da Indochina|\
    Horário Padrão de Vladivostok|Horário Padrão de Yakutsk|Horário Padrão de Ecaterimburgo|Horário Padrão da Armênia|Horário dos Açores|Horário do Atlântico|Horário da Europa Ocidental|Horário Padrão de Cabo Verde|Horário da Europa Ocidental|Horário da Europa Ocidental|Horário do Meridiano de Greenwich|Horário da Geórgia do Sul|\
    Horário do Meridiano de Greenwich|Horário Padrão das Ilhas Malvinas|Horário da Austrália Central|Horário Padrão da Austrália Oriental|Horário da Austrália Central|Horário Padrão da Austrália Central|Horário Padrão da Austrália Centro-Ocidental|Horário da Austrália Oriental|Horário Padrão da Austrália Oriental|Horário de Lord Howe|\
    Horário da Austrália Oriental|Horário Padrão da Austrália Ocidental|Horário da Austrália Oriental|Horário da Europa Central|Horário da Europa Central|Horário Padrão de Samara|Horário da Europa Oriental|Horário da Europa Central|Horário da Europa Central|Horário da Europa Central|Horário da Europa Central|Horário da Europa Oriental|\
    Horário da Europa Central|Horário da Europa Central|Horário da Europa Oriental|Horário da Europa Central|Horário Irlanda|Horário da Europa Central|Horário Guernsey|Horário da Europa Oriental|Horário Ilha de Man|Horário Padrão da Turquia|Horário Jersey|Horário Padrão da Europa Oriental|Horário da Europa Oriental|Horário Padrão de Moscou|\
    Horário da Europa Ocidental|Horário da Europa Central|Horário Reino Unido|Horário da Europa Central|Horário da Europa Central|Horário da Europa Central|Horário da Europa Oriental|Horário Padrão de Moscou|Horário da Europa Central|Horário Padrão de Moscou|Horário da Europa Central|Horário da Europa Central|Horário da Europa Central|\
    Horário da Europa Central|Horário da Europa Oriental|Horário da Europa Central|Horário Padrão de Samara|Horário da Europa Central|Horário da Europa Central|Horário Padrão de Samara|Horário Padrão de Moscou|Horário da Europa Central|Horário da Europa Oriental|Horário da Europa Central|Horário da Europa Oriental|Horário da Europa Central|\
    Horário Padrão de Samara|Horário da Europa Central|Horário da Europa Central|Horário da Europa Central|Horário da Europa Oriental|Horário Padrão de Moscou|Horário da Europa Central|Horário da Europa Central|Horário da Europa Central|Horário da África Oriental|Horário do Oceano Índico|Horário da Ilha Christmas|Horário das Ilhas Coco|\
    Horário da África Oriental|Horário dos Territórios Franceses do Sul e Antártida|Horário de Seicheles|Horário das Ilhas Maldivas|Horário Padrão de Maurício|Horário da África Oriental|Horário de Reunião|Horário Padrão de Apia|Horário da Nova Zelândia|Horário Bougainville|Horário de Chatham|Horário da Ilha de Páscoa|\
    Horário Padrão de Vanuatu|Horário das Ilhas Fênix|Horário de Tokelau|Horário Padrão de Fiji|Horário de Tuvalu|Horário de Galápagos|Horário de Gambier|Horário das Ilhas Salomão|Horário de Chamorro|Horário Padrão do Havaí e Ilhas Aleutas|Horário das Ilhas da Linha|Horário de Kosrae|Horário das Ilhas Marshall|Horário das Ilhas Marshall|\
    Horário das Marquesas|Horário Padrão de Samoa|Horário de Nauru|Horário de Niue|Horário da Ilha Norfolk|Horário Padrão da Nova Caledônia|Horário Padrão de Samoa|Horário de Palau|Horário de Pitcairn|Horário de Ponape|Horário de Papua-Nova Guiné|Horário Padrão das Ilhas Cook|Horário de Chamorro|Horário do Taiti|Horário das Ilhas Gilberto|\
    Horário Padrão de Tonga|Horário de Chuuk|Horário das Ilhas Wake|Horário de Wallis e Futuna");

#[rustfmt::skip]
const PT_NAMES: NamesData = NamesData {
    regions: &PT_NAMES_REGIONS,
    languages: &PT_NAMES_LANGUAGES,
    currencies: &PT_NAMES_CURRENCIES,
    language_dialects: &PT_NAMES_LANGUAGE_DIALECTS,
    locale_pattern: "{0} ({1})",
    utc_name: "Horário Universal Coordenado",
    gmt_positive: "GMT+{hour}:{minute}",
    gmt_negative: "GMT-{hour}:{minute}",
    zones: &PT_NAMES_ZONES,
    gmt_zero: "GMT+00:00",
};

#[rustfmt::skip]
const PT_BASE: LocaleData = LocaleData { number: PT_NUMBER, date: PT_DATE, names: PT_NAMES };

#[rustfmt::skip]
pub(super) static PT: LocaleData = PT_BASE;

#[rustfmt::skip]
const PT_PT_PT_NUMBER: NumberData = NumberData {
    grouping: ' ',
    min_grouping_digits: 2u8,
    currency_grouping: ' ',
    currency_positive: "{number} {currency}",
    currency_negative: "{minus}{number} {currency}",
    ..PT_NUMBER
};

#[rustfmt::skip]
const PT_DATE_MONTHS_FORMAT_ABBREVIATED_1: MonthNames = MonthNames::new([
    "01", "02", "03", "04",
    "05", "06", "07", "08",
    "09", "10", "11", "12",
]);

#[rustfmt::skip]
const PT_DATE_WEEKDAYS_ABBREVIATED_1: WeekdayNames = WeekdayNames::new([
    "domingo", "segunda", "terça", "quarta",
    "quinta", "sexta", "sábado",
]);

#[rustfmt::skip]
const PT_DATE_DATE_PATTERNS_1: [&str; 4] = ["dd'/'MM'/'yy", "dd'/'MM'/'yyyy", "d' de 'MMMM' de 'yyyy", "EEEE', 'd' de 'MMMM' de 'yyyy"];

#[rustfmt::skip]
const PT_PT_PT_DATE: DateData = DateData {
    months_format_abbreviated: PT_DATE_MONTHS_FORMAT_ABBREVIATED_1,
    weekdays_abbreviated: PT_DATE_WEEKDAYS_ABBREVIATED_1,
    am: "a.m.",
    pm: "p.m.",
    date_patterns: PT_DATE_DATE_PATTERNS_1,
    flexible_am: "a.m.",
    flexible_pm: "p.m.",
    ..PT_DATE
};

#[rustfmt::skip]
static PT_NAMES_REGIONS_1: RegionNames = Names::new("Andorra|Emirados Árabes Unidos|Afeganistão|Antígua e Barbuda|Anguila|Albânia|Arménia|Angola|Antártida|Argentina|Samoa Americana|Áustria|Austrália|Aruba|Alanda|Azerbaijão|Bósnia e Herzegovina|Barbados|Bangladeche|Bélgica|Burquina Faso|Bulgária|Barém|Burundi|Benim|São Bartolomeu|Bermudas|Brunei|Bolívia|Países Baixos Caribenhos|Brasil|\
    Baamas|Butão|Ilha Bouvet|Botsuana|Bielorrússia|Belize|Canadá|Ilhas dos Cocos (Keeling)|Congo-Kinshasa|República Centro-Africana|Congo-Brazzaville|Suíça|Côte d’Ivoire (Costa do Marfim)|Ilhas Cook|Chile|Camarões|China|Colômbia|Costa Rica|Cuba|Cabo Verde|Curaçau|Ilha do Natal|Chipre|Chéquia|Alemanha|Jibuti|Dinamarca|Domínica|\
    República Dominicana|Argélia|Equador|Estónia|Egito|Sara Ocidental|Eritreia|Espanha|Etiópia|Finlândia|Fiji|Ilhas Falkland|Micronésia|Ilhas Faroé|França|Gabão|Reino Unido|Granada|Geórgia|Guiana Francesa|Guernesey|Gana|Gibraltar|Gronelândia|Gâmbia|Guiné|Guadalupe|Guiné Equatorial|Grécia|Ilhas Geórgia do Sul e Sandwich do Sul|Guatemala|Guame|\
    Guiné-Bissau|Guiana|Hong Kong, RAE da China|Ilhas Heard e McDonald|Honduras|Croácia|Haiti|Hungria|Indonésia|Irlanda|Israel|Ilha de Man|Índia|Território Britânico do Oceano Índico|Iraque|Irão|Islândia|Itália|Jersey|Jamaica|Jordânia|Japão|Quénia|Quirguistão|Camboja|Quiribáti|Comores|São Cristóvão e Neves|Coreia do Norte|Coreia do Sul|\
    Koweit|Ilhas Caimão|Cazaquistão|Laos|Líbano|Santa Lúcia|Listenstaine|Sri Lanca|Libéria|Lesoto|Lituânia|Luxemburgo|Letónia|Líbia|Marrocos|Mónaco|Moldávia|Montenegro|São Martinho (Saint-Martin)|Madagáscar|Ilhas Marshall|Macedónia do Norte|Mali|Mianmar (Birmânia)|Mongólia|Macau, RAE da China|Ilhas Marianas do Norte|Martinica|Mauritânia|\
    Monserrate|Malta|Maurícia|Maldivas|Maláui|México|Malásia|Moçambique|Namíbia|Nova Caledónia|Níger|Ilha Norfolk|Nigéria|Nicarágua|Países Baixos|Noruega|Nepal|Nauru|Niuê|Nova Zelândia|Omã|Panamá|Peru|Polinésia Francesa|Papua-Nova Guiné|Filipinas|Paquistão|Polónia|São Pedro e Miquelão|Ilhas Pitcairn|Porto Rico|Territórios palestinianos|\
    Portugal|Palau|Paraguai|Catar|Reunião|Roménia|Sérvia|Rússia|Ruanda|Arábia Saudita|Ilhas Salomão|Seicheles|Sudão|Suécia|Singapura|Santa Helena|Eslovénia|Svalbard e Jan Mayen|Eslováquia|Serra Leoa|São Marinho|Senegal|Somália|Suriname|Sudão do Sul|São Tomé e Príncipe|Salvador|São Martinho (Sint Maarten)|Síria|Essuatíni|Ilhas Turcas e Caicos|\
    Chade|Territórios Austrais Franceses|Togo|Tailândia|Tajiquistão|Toquelau|Timor-Leste|Turquemenistão|Tunísia|Tonga|Turquia|Trindade e Tobago|Tuvalu|Taiwan|Tanzânia|Ucrânia|Uganda|Ilhas Menores Afastadas dos EUA|Estados Unidos|Uruguai|Usbequistão|Cidade do Vaticano|São Vicente e Granadinas|Venezuela|Ilhas Virgens Britânicas|\
    Ilhas Virgens dos EUA|Vietname|Vanuatu|Wallis e Futuna|Samoa|Iémen|Maiote|África do Sul|Zâmbia|Zimbabué");

#[rustfmt::skip]
static PT_NAMES_LANGUAGES_1: LanguageNames = Names::new("afar|abcázio|avéstico|africanês|akan|amárico|aragonês|árabe|assamês|avar|aimará|azerbaijano|bashkir|bielorrusso|búlgaro|bhojpuri|bislamá|bambara|bengalês|tibetano|bretão|bósnio|catalão|checheno|chamorro|córsico|cree|checo|eslavo eclesiástico|chuvash|galês|dinamarquês|alemão|divehi|dzonga|ewe|grego|inglês|esperanto|espanhol|estónio|basco|\
    persa|fula|finlandês|fijiano|feroês|francês|frísico ocidental|irlandês|gaélico escocês|galego|guarani|guzerate|manx|haúça|hebraico|hindi|hiri motu|croata|haitiano|húngaro|arménio|herero|interlíngua|indonésio|interlingue|igbo|sichuan yi|inupiaque|indonésio|ido|islandês|italiano|inuktitut|hebraico|japonês|iídiche|javanês|javanês|georgiano|\
    congolês|quicuio|cuanhama|cazaque|gronelandês|khmer|canarim|coreano|canúri|caxemira|curdo|komi|córnico|quirguiz|latim|luxemburguês|ganda|limburguês|lingala|laosiano|lituano|luba-catanga|letão|malgaxe|marshalês|maori|macedónio|malaiala|mongol|romeno|marata|malaio|maltês|birmanês|nauruano|norueguês bokmål|ndebele do norte|nepalês|dongo|\
    neerlandês|norueguês nynorsk|norueguês|ndebele do sul|navajo|nianja|occitano|ojibwa|oromo|oriá|ossético|panjabi|páli|polaco|pastó|português|quíchua|romanche|rundi|romeno|russo|quiniaruanda|sânscrito|sardo|sindi|sami do norte|sango|sérvio (latim)|cingalês|eslovaco|esloveno|samoano|shona|somali|albanês|sérvio|suázi|sesoto|sundanês|sueco|\
    suaíli|tâmil|telugu|tajique|tailandês|tigrínia|turcomano|filipino|tswana|tonga|turco|tsonga|tatar|akan|taitiano|uigur|ucraniano|urdu|usbeque|venda|vietnamita|volapuque|valão|uólofe|xosa|iídiche|ioruba|zhuang|chinês|zulu");

#[rustfmt::skip]
static PT_NAMES_CURRENCIES_1: CurrencyNames = Names::new("dirham dos Emirados Árabes Unidos|afegâni afegão|lek albanês|dram arménio|florim das Antilhas Holandesas|kwanza angolano|peso argentino|dólar australiano|florim de Aruba|manat azeri|marco bósnio-herzegóvino conversível|dólar barbadense|taka bengali|lev búlgaro|dinar baremita|franco burundiano|dólar bermudense|dólar bruneano|boliviano|\
    real brasileiro|dólar das Bahamas|ngultrum butanês|pula de Botswana|rublo bielorrusso|dólar belizense|dólar canadiano|franco congolês|franco suíço|peso chileno|yuan|peso colombiano|colon costa-riquenho|peso cubano conversível|peso cubano|escudo cabo-verdiano|coroa checa|franco jibutiano|coroa dinamarquesa|peso dominicano|dinar argelino|\
    libra egípcia|nakfa eritreia|birr etíope|euro|dólar fijiano|libra das Ilhas Falkland|libra esterlina britânica|lari georgiano|cedi ganês|libra de Gibraltar|dalasi gambiano|franco guineense|quetzal da Guatemala|dólar da Guiana|dólar de Hong Kong|lempira das Honduras|kuna croata|gourde haitiano|forint húngaro|rupia indonésia|\
    sheqel novo israelita|rupia indiana|dinar iraquiano|rial iraniano|coroa islandesa|dólar jamaicano|dinar jordaniano|iene japonês|xelim queniano|som quirguiz|riel cambojano|franco comoriano|won norte-coreano|won sul-coreano|dinar kuwaitiano|dólar das Ilhas Caimão|tenge cazaque|kip laosiano|libra libanesa|rupia do Sri Lanka|dólar liberiano|\
    loti lesotiano|dinar líbio|dirham marroquino|leu moldavo|ariari malgaxe|dinar macedónio|kyat de Mianmar|tugrik mongol|pataca macaense|ouguiya mauritana|rupia mauriciana|rupia maldivana|kwacha malauiano|peso mexicano|ringgit malaio|metical moçambicano|dólar namibiano|naira nigeriana|córdoba nicaraguano|coroa norueguesa|rupia nepalesa|\
    dólar neozelandês|rial omanense|balboa do Panamá|sol peruano|kina papuásia|peso filipino|rupia paquistanesa|zloti polaco|guarani paraguaio|rial catarense|leu romeno|dinar sérvio|rublo russo|franco ruandês|rial saudita|dólar das Ilhas Salomão|rupia seichelense|libra sudanesa|coroa sueca|dólar singapuriano|libra santa-helenense|\
    leone de Serra Leoa|leone de Serra Leoa (1964—2022)|xelim somali|dólar do Suriname|libra sul-sudanesa|dobra de São Tomé e Príncipe|Colom salvadorenho|libra síria|lilangeni suázi|baht tailandês|somoni tajique|manat turcomeno|dinar tunisino|paʻanga tonganesa|lira turca|dólar de Trindade e Tobago|novo dólar taiwanês|xelim tanzaniano|\
    hryvnia ucraniano|xelim ugandense|dólar dos Estados Unidos|peso uruguaio|som uzbeque|bolívar|dong vietnamita|vatu de Vanuatu|tala samoano|franco CFA (BEAC)|dólar das Caraíbas Orientais|florim caribenho|Direitos Especiais de Giro|franco CFA (BCEAO)|franco CFP|XSU|rial iemenita|rand sul-africano|kwacha zambiano|ouro zimbabuense|\
    Dólar do Zimbábue (2009)");

#[rustfmt::skip]
static PT_NAMES_LANGUAGE_DIALECTS_1: LocaleNames = Names::new("búlgaro (Bulgária)|catalão (Espanha)|checo (Chéquia)|dinamarquês (Dinamarca)|alemão austríaco|alto alemão suíço|alemão (Alemanha)|grego (Grécia)|inglês britânico|inglês americano|espanhol europeu|espanhol mexicano|espanhol (Estados Unidos)|estónio (Estónia)|finlandês (Finlândia)|francês (Bélgica)|francês canadiano|francês suíço|\
    francês (França)|irlandês (Irlanda)|croata (Croácia)|húngaro (Hungria)|islandês (Islândia)|italiano (Suíça)|italiano (Itália)|japonês (Japão)|lituano (Lituânia)|letão (Letónia)|maltês (Malta)|norueguês bokmål (Noruega)|flamengo|neerlandês (Países Baixos)|polaco (Polónia)|português do Brasil|português europeu|romeno (Roménia)|\
    russo (Rússia)|eslovaco (Eslováquia)|esloveno (Eslovénia)|sérvio (cirílico, Sérvia)|sérvio (latim)|sueco (Suécia)|turco (Turquia)|ucraniano (Ucrânia)|chinês (Hong Kong, RAE da China)|chinês simplificado|chinês (simplificado, China)|chinês tradicional|chinês (tradicional, Hong Kong, RAE da China)|chinês (tradicional, Macau, RAE da China)|\
    chinês (tradicional, Taiwan)|chinês (Macau, RAE da China)|chinês (Taiwan)");

#[rustfmt::skip]
static PT_NAMES_ZONES_1: ZoneNames = Names::new("Hora de Greenwich|Hora de Greenwich|Hora da África Oriental|Hora padrão da Europa Central|Hora da África Oriental|Hora de Greenwich|Hora da África Ocidental|Hora de Greenwich|Hora de Greenwich|Hora da África Central|Hora da África Ocidental|Hora da África Central|Hora da Europa Oriental|Hora de Marrocos|Hora da Europa Central|\
    Hora de Greenwich|Hora de Greenwich|Hora da África Oriental|Hora da África Oriental|Hora da África Ocidental|Hora de Sara Ocidental|Hora de Greenwich|Hora da África Central|Hora da África Central|Hora da África do Sul|Hora da África Central|Hora da África Oriental|Hora da África Central|Hora da África Central|Hora da África Ocidental|\
    Hora da África Ocidental|Hora da África Ocidental|Hora de Greenwich|Hora da África Ocidental|Hora da África Central|Hora da África Central|Hora da África Ocidental|Hora da África Central|Hora da África do Sul|Hora da África do Sul|Hora da África Oriental|Hora de Greenwich|Hora da África Oriental|Hora da África Ocidental|\
    Hora da África Ocidental|Hora de Greenwich|Hora de Greenwich|Hora da África Ocidental|Hora de Greenwich|Hora padrão da Europa Oriental|Hora padrão da Europa Central|Hora da África Central|Hora do Havai e Aleutas|Hora do Alasca|Hora padrão do Atlântico|Hora padrão do Atlântico|Hora padrão de Brasília|Hora padrão da Argentina|\
    Hora padrão da Argentina|Hora padrão da Argentina|Hora padrão da Argentina|Hora padrão da Argentina|Hora padrão da Argentina|Hora padrão da Argentina|Hora padrão do Atlântico|Hora do Paraguai|Hora padrão de Brasília|Hora padrão central norte-americana|Hora padrão do Atlântico|Hora padrão de Brasília|Hora padrão central norte-americana|\
    Hora padrão do Atlântico|Hora padrão do Amazonas|Hora padrão da Colômbia|Hora de montanha norte-americana|Hora padrão da Argentina|Hora de montanha norte-americana|Hora padrão do Amazonas|Hora padrão oriental norte-americana|Hora da Venezuela|Hora padrão da Argentina|Hora da Guiana Francesa|Hora padrão oriental norte-americana|\
    Hora central norte-americana|Hora padrão central norte-americana|Hora de montanha norte-americana|Hora padrão oriental norte-americana|Hora padrão da Argentina|Hora padrão central norte-americana|Hora do Chile|Hora padrão de montanha norte-americana|Hora padrão do Amazonas|Hora padrão do Atlântico|Hora de Greenwich|Hora do Yukon|\
    Hora padrão de montanha norte-americana|Hora de montanha norte-americana|Hora oriental norte-americana|Hora padrão do Atlântico|Hora de montanha norte-americana|Hora padrão do Acre|Hora padrão central norte-americana|Hora padrão de montanha norte-americana|Hora padrão de Brasília|Hora do Atlântico|Hora da Gronelândia Ocidental|\
    Hora do Atlântico|Hora oriental norte-americana|Hora padrão do Atlântico|Hora padrão do Atlântico|Hora padrão central norte-americana|Hora do Equador|Hora da Guiana|Hora do Atlântico|Hora de Cuba|Hora padrão do Pacífico Mexicano|Hora central norte-americana|Hora oriental norte-americana|Hora oriental norte-americana|\
    Hora central norte-americana|Hora oriental norte-americana|Hora oriental norte-americana|Hora oriental norte-americana|Hora oriental norte-americana|Hora de montanha norte-americana|Hora oriental norte-americana|Hora padrão oriental norte-americana|Hora padrão da Argentina|Hora do Alasca|Hora oriental norte-americana|\
    Hora padrão do Atlântico|Hora da Bolívia|Hora padrão do Peru|Hora do Pacífico norte-americana|Hora oriental norte-americana|Hora padrão do Atlântico|Hora padrão de Brasília|Hora padrão central norte-americana|Hora padrão do Amazonas|Hora padrão do Atlântico|Hora padrão do Atlântico|Hora central norte-americana|\
    Hora padrão do Pacífico Mexicano|Hora padrão da Argentina|Hora central norte-americana|Hora padrão central norte-americana|Hora do Alasca|Hora padrão central norte-americana|Hora de São Pedro e Miquelão|Hora do Atlântico|Hora padrão central norte-americana|Hora padrão do Uruguai|Hora padrão do Atlântico|Hora oriental norte-americana|\
    Hora oriental norte-americana|Hora do Alasca|Hora padrão de Fernando de Noronha|Hora central norte-americana|Hora central norte-americana|Hora central norte-americana|Hora central norte-americana|Hora padrão oriental norte-americana|Hora do Suriname|Hora padrão de montanha norte-americana|Hora oriental norte-americana|\
    Hora padrão do Atlântico|Hora padrão do Amazonas|Hora padrão do Atlântico|Hora de Punta Arenas|Hora central norte-americana|Hora padrão de Brasília|Hora padrão central norte-americana|Hora central norte-americana|Hora padrão do Acre|Hora padrão de Brasília|Hora do Chile|Hora padrão do Atlântico|Hora padrão de Brasília|\
    Hora da Gronelândia Oriental|Hora do Alasca|Hora padrão do Atlântico|Hora da Terra Nova|Hora padrão do Atlântico|Hora padrão do Atlântico|Hora padrão do Atlântico|Hora padrão do Atlântico|Hora padrão central norte-americana|Hora padrão central norte-americana|Hora do Atlântico|Hora do Pacífico norte-americana|\
    Hora oriental norte-americana|Hora padrão do Atlântico|Hora do Pacífico norte-americana|Hora do Yukon|Hora central norte-americana|Hora do Alasca|Hora padrão da Austrália Ocidental|Hora de Davis|Hora de Dumont-d’Urville|Hora da Austrália Oriental|Hora de Mawson|Hora da Nova Zelândia|Hora de Terra de Palmer|Hora de Rothera|Hora de Syowa|\
    Hora de Estação Troll|Hora de Vostok|Hora da Europa Central|Hora padrão da Arábia|Hora do Cazaquistão Oriental|Hora de Jordânia|Hora padrão de Petropavlovsk-Kamchatski|Hora do Cazaquistão Ocidental|Hora do Cazaquistão Ocidental|Hora padrão do Turquemenistão|Hora do Cazaquistão Ocidental|Hora padrão da Arábia|Hora padrão da Arábia|\
    Hora padrão do Azerbaijão|Hora da Indochina|Hora padrão de Krasnoyarsk|Hora da Europa Oriental|Hora do Quirguistão|Hora do Brunei|Hora padrão da Índia|Hora padrão de Yakutsk|Hora padrão da Índia|Hora de Síria|Hora padrão do Bangladeche|Hora de Timor Leste|Hora padrão do Golfo|Hora do Tajiquistão|Hora da Europa Oriental|\
    Hora da Europa Oriental|Hora da Europa Oriental|Hora padrão de Hong Kong|Hora padrão de Hovd|Hora padrão de Irkutsk|Hora da Indonésia Ocidental|Hora da Indonésia Oriental|Hora de Israel|Hora do Afeganistão|Hora padrão de Petropavlovsk-Kamchatski|Hora padrão do Paquistão|Hora do Nepal|Hora padrão de Yakutsk|Hora padrão de Krasnoyarsk|\
    Hora da Malásia|Hora da Malásia|Hora padrão da Arábia|Hora padrão da China|Hora padrão de Magadan|Hora da Indonésia Central|Hora padrão das Filipinas|Hora padrão do Golfo|Hora da Europa Oriental|Hora padrão de Krasnoyarsk|Hora padrão de Krasnoyarsk|Hora padrão de Omsk|Hora do Cazaquistão Ocidental|Hora da Indochina|\
    Hora da Indonésia Ocidental|Hora padrão da Coreia|Hora padrão da Arábia|Hora do Cazaquistão Oriental|Hora do Cazaquistão Ocidental|Hora de Mianmar|Hora padrão da Arábia|Hora da Indochina|Hora padrão de Magadan|Hora padrão do Uzbequistão|Hora padrão da Coreia|Hora padrão da China|Hora padrão de Singapura|Hora padrão de Magadan|\
    Hora padrão de Taiwan|Hora padrão do Uzbequistão|Hora padrão da Geórgia|Hora padrão do Irão|Hora do Butão|Hora padrão do Japão|Hora padrão de Krasnoyarsk|Hora padrão de Ulan Bator|Hora de Ürümqi|Hora padrão de Vladivostok|Hora da Indochina|Hora padrão de Vladivostok|Hora padrão de Yakutsk|Hora padrão de Ecaterimburgo|\
    Hora padrão da Arménia|Hora dos Açores|Hora do Atlântico|Hora da Europa Ocidental|Hora padrão de Cabo Verde|Hora da Europa Ocidental|Hora da Europa Ocidental|Hora de Greenwich|Hora da Geórgia do Sul|Hora de Greenwich|Hora padrão das Ilhas Falkland|Hora da Austrália Central|Hora padrão da Austrália Oriental|Hora da Austrália Central|\
    Hora padrão da Austrália Central|Hora padrão da Austrália Central Ocidental|Hora da Austrália Oriental|Hora padrão da Austrália Oriental|Hora de Lord Howe|Hora da Austrália Oriental|Hora padrão da Austrália Ocidental|Hora da Austrália Oriental|Hora da Europa Central|Hora da Europa Central|Hora padrão de Samara|Hora da Europa Oriental|\
    Hora da Europa Central|Hora da Europa Central|Hora da Europa Central|Hora da Europa Central|Hora da Europa Oriental|Hora da Europa Central|Hora da Europa Central|Hora da Europa Oriental|Hora da Europa Central|Hora de Irlanda|Hora da Europa Central|Hora de Guernesey|Hora da Europa Oriental|Hora de Ilha de Man|Hora Padrão da Turquia|\
    Hora de Jersey|Hora padrão da Europa Oriental|Hora da Europa Oriental|Hora padrão de Moscovo|Hora da Europa Ocidental|Hora da Europa Central|Hora de Reino Unido|Hora da Europa Central|Hora da Europa Central|Hora da Europa Central|Hora da Europa Oriental|Hora padrão de Moscovo|Hora da Europa Central|Hora padrão de Moscovo|\
    Hora da Europa Central|Hora da Europa Central|Hora da Europa Central|Hora da Europa Central|Hora da Europa Oriental|Hora da Europa Central|Hora padrão de Samara|Hora da Europa Central|Hora da Europa Central|Hora padrão de Samara|Hora padrão de Moscovo|Hora da Europa Central|Hora da Europa Oriental|Hora da Europa Central|\
    Hora da Europa Oriental|Hora da Europa Central|Hora padrão de Samara|Hora da Europa Central|Hora da Europa Central|Hora da Europa Central|Hora da Europa Oriental|Hora padrão de Moscovo|Hora da Europa Central|Hora da Europa Central|Hora da Europa Central|Hora da África Oriental|Hora do Oceano Índico|Hora da Ilha do Natal|\
    Hora das Ilhas Cocos|Hora da África Oriental|Hora das Terras Austrais e Antárcticas Francesas|Hora das Seicheles|Hora das Maldivas|Hora padrão da Maurícia|Hora da África Oriental|Hora de Reunião|Hora padrão de Samoa|Hora da Nova Zelândia|Hora de Bougainville|Hora de Chatham|Hora da Ilha da Páscoa|Hora padrão do Vanuatu|\
    Hora das Ilhas Fénix|Hora de Tokelau|Hora padrão de Fiji|Hora de Tuvalu|Hora das Galápagos|Hora de Gambier|Hora das Ilhas Salomão|Hora padrão de Chamorro|Hora padrão do Havai e Aleutas|Hora das Ilhas Line|Hora de Kosrae|Hora das Ilhas Marshall|Hora das Ilhas Marshall|Hora das Ilhas Marquesas|Hora padrão de Samoa Americana|Hora de Nauru|\
    Hora de Niuê|Hora da Ilha Norfolk|Hora padrão da Nova Caledónia|Hora padrão de Samoa Americana|Hora de Palau|Hora de Pitcairn|Hora de Pohnpei|Hora de Papua Nova Guiné|Hora padrão das Ilhas Cook|Hora padrão de Chamorro|Hora do Taiti|Hora das Ilhas Gilbert|Hora padrão de Tonga|Hora de Chuuk|Hora da Ilha Wake|Hora de Wallis e Futuna");

#[rustfmt::skip]
const PT_PT_PT_NAMES: NamesData = NamesData {
    regions: &PT_NAMES_REGIONS_1,
    languages: &PT_NAMES_LANGUAGES_1,
    currencies: &PT_NAMES_CURRENCIES_1,
    language_dialects: &PT_NAMES_LANGUAGE_DIALECTS_1,
    utc_name: "Hora Coordenada Universal",
    zones: &PT_NAMES_ZONES_1,
    ..PT_NAMES
};

#[rustfmt::skip]
pub(super) static PT_PT: LocaleData = LocaleData { number: PT_PT_PT_NUMBER, date: PT_PT_PT_DATE, names: PT_PT_PT_NAMES };
