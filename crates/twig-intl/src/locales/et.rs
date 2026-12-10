// Generated from ICU 78.3 (CLDR 48.0); do not edit.

use super::{
    CurrencyNames, CurrencySymbols, DateData, LanguageNames, LocaleData, LocaleNames, MonthNames, Names,
    NamesData, NumberData, RegionNames, WeekdayNames, ZoneNames,
};

#[rustfmt::skip]
static ET_NUMBER_CURRENCY_SYMBOLS: CurrencySymbols = CurrencySymbols::new(&[
    (7u16, "AU$"), (19u16, "R$"), (25u16, "CA$"), (29u16, "CN¥"),
    (43u16, "€"), (46u16, "£"), (54u16, "HK$"), (60u16, "₪"),
    (61u16, "₹"), (67u16, "¥"), (73u16, "₩"), (94u16, "MX$"),
    (102u16, "NZ$"), (132u16, "฿"), (139u16, "NT$"), (143u16, "$"),
    (147u16, "₫"), (150u16, "FCFA"), (151u16, "EC$"), (152u16, "Cg."),
    (154u16, "F CFA"), (155u16, "CFPF"),
]);

#[rustfmt::skip]
const ET_NUMBER: NumberData = NumberData {
    decimal: ',',
    grouping: ' ',
    minus: "−",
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
    currency_symbols: &ET_NUMBER_CURRENCY_SYMBOLS,
};

#[rustfmt::skip]
const ET_DATE_MONTHS_FORMAT_WIDE: MonthNames = MonthNames::new([
    "jaanuar", "veebruar", "märts", "aprill",
    "mai", "juuni", "juuli", "august",
    "september", "oktoober", "november", "detsember",
]);

#[rustfmt::skip]
const ET_DATE_MONTHS_FORMAT_ABBREVIATED: MonthNames = MonthNames::new([
    "jaan", "veebr", "märts", "apr",
    "mai", "juuni", "juuli", "aug",
    "sept", "okt", "nov", "dets",
]);

#[rustfmt::skip]
const ET_DATE_WEEKDAYS_WIDE: WeekdayNames = WeekdayNames::new([
    "pühapäev", "esmaspäev", "teisipäev", "kolmapäev",
    "neljapäev", "reede", "laupäev",
]);

#[rustfmt::skip]
const ET_DATE_WEEKDAYS_ABBREVIATED: WeekdayNames = WeekdayNames::new([
    "P", "E", "T", "K",
    "N", "R", "L",
]);

#[rustfmt::skip]
const ET_DATE_DATE_PATTERNS: [&str; 4] = ["dd'.'MM'.'yy", "d'. 'MMM' 'yyyy", "d'. 'MMMM' 'yyyy", "EEEE', 'd'. 'MMMM' 'yyyy"];

#[rustfmt::skip]
const ET_DATE_TIME_PATTERNS: [&str; 4] = ["HH':'mm", "HH':'mm':'ss", "HH':'mm':'ss' 'z", "HH':'mm':'ss' 'zzzz"];

#[rustfmt::skip]
const ET_DATE_DATETIME_PATTERNS: [&str; 4] = ["{date}, {time}", "{date}, {time}", "{date}, kell {time}", "{date}, kell {time}"];

#[rustfmt::skip]
const ET_DATE: DateData = DateData {
    months_format_wide: ET_DATE_MONTHS_FORMAT_WIDE,
    months_format_abbreviated: ET_DATE_MONTHS_FORMAT_ABBREVIATED,
    months_standalone_wide: ET_DATE_MONTHS_FORMAT_WIDE,
    months_standalone_abbreviated: ET_DATE_MONTHS_FORMAT_ABBREVIATED,
    weekdays_wide: ET_DATE_WEEKDAYS_WIDE,
    weekdays_abbreviated: ET_DATE_WEEKDAYS_ABBREVIATED,
    first_weekday: 1u8,
    am: "AM",
    pm: "PM",
    date_patterns: ET_DATE_DATE_PATTERNS,
    flexible_am: "AM",
    flexible_pm: "PM",
    time_patterns: ET_DATE_TIME_PATTERNS,
    datetime_patterns: ET_DATE_DATETIME_PATTERNS,
};

#[rustfmt::skip]
static ET_NAMES_REGIONS: RegionNames = Names::new("Andorra|Araabia Ühendemiraadid|Afganistan|Antigua ja Barbuda|Anguilla|Albaania|Armeenia|Angola|Antarktika|Argentina|Ameerika Samoa|Austria|Austraalia|Aruba|Ahvenamaa|Aserbaidžaan|Bosnia ja Hertsegoviina|Barbados|Bangladesh|Belgia|Burkina Faso|Bulgaaria|Bahrein|Burundi|Benin|Saint-Barthélemy|Bermuda|Brunei|Boliivia|Kariibi Madalmaad|\
    Brasiilia|Bahama|Bhutan|Bouvet’ saar|Botswana|Valgevene|Belize|Kanada|Kookossaared|Kongo DV|Kesk-Aafrika Vabariik|Kongo Vabariik|Šveits|Elevandiluurannik|Cooki saared|Tšiili|Kamerun|Hiina|Colombia|Costa Rica|Kuuba|Roheneemesaared|Curaçao|Jõulusaar|Küpros|Tšehhi|Saksamaa|Djibouti|Taani|Dominica|Dominikaani Vabariik|Alžeeria|Ecuador|Eesti|\
    Egiptus|Lääne-Sahara|Eritrea|Hispaania|Etioopia|Soome|Fidži|Falklandi saared|Mikroneesia|Fääri saared|Prantsusmaa|Gabon|Ühendkuningriik|Grenada|Gruusia|Prantsuse Guajaana|Guernsey|Ghana|Gibraltar|Gröönimaa|Gambia|Guinea|Guadeloupe|Ekvatoriaal-Guinea|Kreeka|Lõuna-Georgia ja Lõuna-Sandwichi saared|Guatemala|Guam|Guinea-Bissau|Guyana|\
    Hongkongi erihalduspiirkond|Heardi ja McDonaldi saared|Honduras|Horvaatia|Haiti|Ungari|Indoneesia|Iirimaa|Iisrael|Mani saar|India|Briti India ookeani ala|Iraak|Iraan|Island|Itaalia|Jersey|Jamaica|Jordaania|Jaapan|Keenia|Kõrgõzstan|Kambodža|Kiribati|Komoorid|Saint Kitts ja Nevis|Põhja-Korea|Lõuna-Korea|Kuveit|Kaimanisaared|Kasahstan|Laos|\
    Liibanon|Saint Lucia|Liechtenstein|Sri Lanka|Libeeria|Lesotho|Leedu|Luksemburg|Läti|Liibüa|Maroko|Monaco|Moldova|Montenegro|Saint-Martin|Madagaskar|Marshalli Saared|Põhja-Makedoonia|Mali|Myanmar (Birma)|Mongoolia|Macau erihalduspiirkond|Põhja-Mariaanid|Martinique|Mauritaania|Montserrat|Malta|Mauritius|Maldiivid|Malawi|Mehhiko|Malaisia|\
    Mosambiik|Namiibia|Uus-Kaledoonia|Niger|Norfolk|Nigeeria|Nicaragua|Holland|Norra|Nepal|Nauru|Niue|Uus-Meremaa|Omaan|Panama|Peruu|Prantsuse Polüneesia|Paapua Uus-Guinea|Filipiinid|Pakistan|Poola|Saint-Pierre ja Miquelon|Pitcairni saared|Puerto Rico|Palestiina alad|Portugal|Belau|Paraguay|Katar|Réunion|Rumeenia|Serbia|Venemaa|Rwanda|\
    Saudi Araabia|Saalomoni Saared|Seišellid|Sudaan|Rootsi|Singapur|Saint Helena|Sloveenia|Svalbard ja Jan Mayen|Slovakkia|Sierra Leone|San Marino|Senegal|Somaalia|Suriname|Lõuna-Sudaan|São Tomé ja Príncipe|El Salvador|Sint Maarten|Süüria|Svaasimaa|Turks ja Caicos|Tšaad|Prantsuse Lõunaalad|Togo|Tai|Tadžikistan|Tokelau|Ida-Timor|Türkmenistan|\
    Tuneesia|Tonga|Türgi|Trinidad ja Tobago|Tuvalu|Taiwan|Tansaania|Ukraina|Uganda|Ühendriikide hajasaared|Ameerika Ühendriigid|Uruguay|Usbekistan|Vatikan|Saint Vincent ja Grenadiinid|Venezuela|Briti Neitsisaared|USA Neitsisaared|Vietnam|Vanuatu|Wallis ja Futuna|Samoa|Jeemen|Mayotte|Lõuna-Aafrika Vabariik|Sambia|Zimbabwe");

#[rustfmt::skip]
static ET_NAMES_LANGUAGES: LanguageNames = Names::new("afari|abhaasi|avesta|afrikaani|akani|amhara|aragoni|araabia|assami|avaari|aimara|aserbaidžaani|baškiiri|valgevene|bulgaaria|bhodžpuri|bislama|bambara|bengali|tiibeti|bretooni|bosnia|katalaani|tšetšeeni|tšamorro|korsika|krii|tšehhi|kirikuslaavi|tšuvaši|kõmri|taani|saksa|maldiivi|dzongkha|eve|kreeka|inglise|esperanto|hispaania|eesti|baski|\
    pärsia|fula|soome|fidži|fääri|prantsuse|läänefriisi|iiri|gaeli|galeegi|guaranii|gudžarati|mänksi|hausa|heebrea|hindi|hirimotu|horvaadi|haiti|ungari|armeenia|herero|interlingua|indoneesia|interlingue|ibo|nuosu|injupiaki|indoneesia|ido|islandi|itaalia|inuktituti|heebrea|jaapani|jidiši|jaava|jaava|gruusia|kongo|kikuju|kvanjama|kasahhi|\
    grööni|khmeeri|kannada|korea|kanuri|kašmiiri|kurdi|komi|korni|kirgiisi|ladina|letseburgi|ganda|limburgi|lingala|lao|leedu|Katanga luba|läti|malagassi|maršalli|maoori|makedoonia|malajalami|mongoli|rumeenia|marathi|malai|malta|birma|nauru|norra bokmål|põhjandebele|nepali|ndonga|hollandi|uusnorra|norra|lõunandebele|navaho|njandža|oksitaani|\
    odžibvei|oromo|oria|osseedi|pandžabi|paali|poola|puštu|portugali|ketšua|romanši|rundi|rumeenia|vene|ruanda|sanskriti|sardi|sindhi|põhjasaami|sango|serbia (ladina)|singali|slovaki|sloveeni|samoa|šona|somaali|albaania|serbia|svaasi|lõunasotho|sunda|rootsi|suahiili|tamili|telugu|tadžiki|tai|tigrinja|türkmeeni|filipiini|tsvana|tonga|türgi|\
    tsonga|tatari|akani|tahiti|uiguuri|ukraina|urdu|usbeki|venda|vietnami|volapüki|vallooni|volofi|koosa|jidiši|joruba|tšuangi|hiina|suulu");

#[rustfmt::skip]
static ET_NAMES_CURRENCIES: CurrencyNames = Names::new("Araabia Ühendemiraatide dirhem|Afganistani afgaani|Albaania lekk|Armeenia dramm|Hollandi Antillide kulden|Angola kvanza|Argentina peeso|Austraalia dollar|Aruba kulden|Aserbaidžaani manat|Bosnia ja Hertsegoviina konverteeritav mark|Barbadose dollar|Bangladeshi taka|Bulgaaria leev|Bahreini dinaar|Burundi frank|Bermuda dollar|Brunei dollar|\
    Boliivia boliviaano|Brasiilia reaal|Bahama dollar|Bhutani ngultrum|Botswana pula|Valgevene rubla|Belize’i dollar|Kanada dollar|Kongo frank|Šveitsi frank|Tšiili peeso|Hiina jüaan|Colombia peeso|Costa Rica koloon|Kuuba konverteeritav peeso|Kuuba peeso|Cabo Verde eskuudo|Tšehhi kroon|Djibouti frank|Taani kroon|Dominikaani peeso|\
    Alžeeria dinaar|Egiptuse nael|Eritrea nakfa|Etioopia birr|euro|Fidži dollar|Falklandi saarte nael|Suurbritannia naelsterling|Gruusia lari|Ghana sedi|Gibraltari nael|Gambia dalasi|Guinea frank|Guatemala ketsaal|Guyana dollar|Hongkongi dollar|Hondurase lempiira|Horvaatia kuna|Haiti gurd|Ungari forint|Indoneesia ruupia|Iisraeli uus seekel|\
    India ruupia|Iraagi dinaar|Iraani riaal|Islandi kroon|Jamaica dollar|Jordaania dinaar|Jaapani jeen|Keenia šilling|Kõrgõzstani somm|Kambodža riaal|Komoori frank|Põhja-Korea vonn|Lõuna-Korea vonn|Kuveidi dinaar|Kaimanisaarte dollar|Kasahstani tenge|Laose kiip|Liibanoni nael|Sri Lanka ruupia|Libeeria dollar|Lesotho loti|Liibüa dinaar|\
    Maroko dirhem|Moldova leu|Madagaskari ariari|Makedoonia dinaar|Myanmari kjatt|Mongoolia tugrik|Macau pataaka|Mauritaania ugia|Mauritiuse ruupia|Maldiivi ruupia|Malawi kvatša|Mehhiko peeso|Malaisia ringgit|Mosambiigi metikal|Namiibia dollar|Nigeeria naira|Nicaragua kordoba|Norra kroon|Nepali ruupia|Uus-Meremaa dollar|Omaani riaal|\
    Panama balboa|Peruu soll|Paapua Uus-Guinea kina|Filipiini peeso|Pakistani ruupia|Poola zlott|Paraguay guaranii|Katari riaal|Rumeenia leu|Serbia dinaar|Venemaa rubla|Rwanda frank|Saudi Araabia riaal|Saalomoni Saarte dollar|Seišelli ruupia|Sudaani nael|Rootsi kroon|Singapuri dollar|Saint Helena nael|Sierra Leone leoone|\
    Sierra Leone leoone (1964–2022)|Somaalia šilling|Suriname dollar|Lõuna-Sudaani nael|São Tomé ja Príncipe dobra|El Salvadori koloon|Süüria nael|Svaasimaa lilangeni|Tai baat|Tadžikistani somoni|Türkmenistani manat|Tuneesia dinaar|Tonga pa’anga|Türgi liir|Trinidadi ja Tobago dollar|uus Taiwani dollar|Tansaania šilling|Ukraina grivna|\
    Uganda šilling|USA dollar|Uruguay peeso|Usbekistani somm|Venezuela boliivar|Vietnami dong|Vanuatu vatu|Samoa taala|Kesk-Aafrika CFA frank|Ida-Kariibi dollar|Kariibi kulden|Rahvusvahelise Valuutafondi arvestusühik|Lääne-Aafrika CFA frank|CFP frank|XSU|Jeemeni riaal|Lõuna-Aafrika rand|Sambia kvatša|Zimbabwe kuld|Zimbabwe dollar (2009)");

#[rustfmt::skip]
static ET_NAMES_LANGUAGE_DIALECTS: LocaleNames = Names::new("bulgaaria (Bulgaaria)|katalaani (Hispaania)|tšehhi (Tšehhi)|taani (Taani)|Austria saksa|Šveitsi ülemsaksa|saksa (Saksamaa)|kreeka (Kreeka)|Briti inglise|Ameerika inglise|Euroopa hispaania|Mehhiko hispaania|hispaania (Ameerika Ühendriigid)|eesti (Eesti)|soome (Soome)|prantsuse (Belgia)|Kanada prantsuse|Šveitsi prantsuse|\
    prantsuse (Prantsusmaa)|iiri (Iirimaa)|horvaadi (Horvaatia)|ungari (Ungari)|islandi (Island)|itaalia (Šveits)|itaalia (Itaalia)|jaapani (Jaapan)|leedu (Leedu)|läti (Läti)|malta (Malta)|norra bokmål (Norra)|flaami|hollandi (Holland)|poola (Poola)|Brasiilia portugali|Euroopa portugali|rumeenia (Rumeenia)|vene (Venemaa)|slovaki (Slovakkia)|\
    sloveeni (Sloveenia)|serbia (kirillitsa, Serbia)|serbia (ladina)|rootsi (Rootsi)|türgi (Türgi)|ukraina (Ukraina)|hiina (Hongkongi erihalduspiirkond)|lihtsustatud hiina|hiina (lihtsustatud, Hiina)|traditsiooniline hiina|hiina (traditsiooniline, Hongkongi erihalduspiirkond)|hiina (traditsiooniline, Macau erihalduspiirkond)|\
    hiina (traditsiooniline, Taiwan)|hiina (Macau erihalduspiirkond)|hiina (Taiwan)");

#[rustfmt::skip]
static ET_NAMES_ZONES: ZoneNames = Names::new("Greenwichi aeg|Greenwichi aeg|Ida-Aafrika aeg|Kesk-Euroopa standardaeg|Ida-Aafrika aeg|Greenwichi aeg|Lääne-Aafrika aeg|Greenwichi aeg|Greenwichi aeg|Kesk-Aafrika aeg|Lääne-Aafrika aeg|Kesk-Aafrika aeg|Ida-Euroopa aeg|(Maroko)|Kesk-Euroopa aeg|Greenwichi aeg|Greenwichi aeg|Ida-Aafrika aeg|Ida-Aafrika aeg|Lääne-Aafrika aeg|(Lääne-Sahara)|\
    Greenwichi aeg|Kesk-Aafrika aeg|Kesk-Aafrika aeg|Lõuna-Aafrika standardaeg|Kesk-Aafrika aeg|Ida-Aafrika aeg|Kesk-Aafrika aeg|Kesk-Aafrika aeg|Lääne-Aafrika aeg|Lääne-Aafrika aeg|Lääne-Aafrika aeg|Greenwichi aeg|Lääne-Aafrika aeg|Kesk-Aafrika aeg|Kesk-Aafrika aeg|Lääne-Aafrika aeg|Kesk-Aafrika aeg|Lõuna-Aafrika standardaeg|\
    Lõuna-Aafrika standardaeg|Ida-Aafrika aeg|Greenwichi aeg|Ida-Aafrika aeg|Lääne-Aafrika aeg|Lääne-Aafrika aeg|Greenwichi aeg|Greenwichi aeg|Lääne-Aafrika aeg|Greenwichi aeg|Ida-Euroopa standardaeg|Kesk-Euroopa standardaeg|Kesk-Aafrika aeg|Hawaii-Aleuudi aeg|Alaska aeg|Atlandi standardaeg|Atlandi standardaeg|Brasiilia standardaeg|\
    Argentina standardaeg|Argentina standardaeg|Argentina standardaeg|Argentina standardaeg|Argentina standardaeg|Argentina standardaeg|Argentina standardaeg|Atlandi standardaeg|Paraguay aeg|Brasiilia standardaeg|Kesk-Ameerika standardaeg|Atlandi standardaeg|Brasiilia standardaeg|Kesk-Ameerika standardaeg|Atlandi standardaeg|\
    Amazonase standardaeg|Colombia standardaeg|Mäestikuvööndi aeg|Argentina standardaeg|Mäestikuvööndi aeg|Amazonase standardaeg|Idaranniku standardaeg|Venezuela aeg|Argentina standardaeg|Prantsuse Guajaana aeg|Idaranniku standardaeg|Kesk-Ameerika aeg|Kesk-Ameerika standardaeg|Mäestikuvööndi aeg|Idaranniku standardaeg|Argentina standardaeg|\
    Kesk-Ameerika standardaeg|Tšiili aeg|Mäestikuvööndi standardaeg|Amazonase standardaeg|Atlandi standardaeg|Greenwichi aeg|Yukoni aeg|Mäestikuvööndi standardaeg|Mäestikuvööndi aeg|Idaranniku aeg|Atlandi standardaeg|Mäestikuvööndi aeg|Acre standardaeg|Kesk-Ameerika standardaeg|Mäestikuvööndi standardaeg|Brasiilia standardaeg|Atlandi aeg|\
    Lääne-Gröönimaa aeg|Atlandi aeg|Idaranniku aeg|Atlandi standardaeg|Atlandi standardaeg|Kesk-Ameerika standardaeg|Ecuadori aeg|Guyana aeg|Atlandi aeg|Kuuba aeg|Mehhiko Vaikse ookeani standardaeg|Kesk-Ameerika aeg|Idaranniku aeg|Idaranniku aeg|Kesk-Ameerika aeg|Idaranniku aeg|Idaranniku aeg|Idaranniku aeg|Idaranniku aeg|Mäestikuvööndi aeg|\
    Idaranniku aeg|Idaranniku standardaeg|Argentina standardaeg|Alaska aeg|Idaranniku aeg|Atlandi standardaeg|Boliivia aeg|Peruu standardaeg|Vaikse ookeani aeg|Idaranniku aeg|Atlandi standardaeg|Brasiilia standardaeg|Kesk-Ameerika standardaeg|Amazonase standardaeg|Atlandi standardaeg|Atlandi standardaeg|Kesk-Ameerika aeg|\
    Mehhiko Vaikse ookeani standardaeg|Argentina standardaeg|Kesk-Ameerika aeg|Kesk-Ameerika standardaeg|Alaska aeg|Kesk-Ameerika standardaeg|Saint-Pierre’i ja Miqueloni aeg|Atlandi aeg|Kesk-Ameerika standardaeg|Uruguay standardaeg|Atlandi standardaeg|Idaranniku aeg|Idaranniku aeg|Alaska aeg|Fernando de Noronha standardaeg|Kesk-Ameerika aeg|\
    Kesk-Ameerika aeg|Kesk-Ameerika aeg|Kesk-Ameerika aeg|Idaranniku standardaeg|Suriname aeg|Mäestikuvööndi standardaeg|Idaranniku aeg|Atlandi standardaeg|Amazonase standardaeg|Atlandi standardaeg|(Punta Arenas)|Kesk-Ameerika aeg|Brasiilia standardaeg|Kesk-Ameerika standardaeg|Kesk-Ameerika aeg|Acre standardaeg|Brasiilia standardaeg|\
    Tšiili aeg|Atlandi standardaeg|Brasiilia standardaeg|Ida-Gröönimaa aeg|Alaska aeg|Atlandi standardaeg|Newfoundlandi aeg|Atlandi standardaeg|Atlandi standardaeg|Atlandi standardaeg|Atlandi standardaeg|Kesk-Ameerika standardaeg|Kesk-Ameerika standardaeg|Atlandi aeg|Vaikse ookeani aeg|Idaranniku aeg|Atlandi standardaeg|Vaikse ookeani aeg|\
    Yukoni aeg|Kesk-Ameerika aeg|Alaska aeg|Lääne-Austraalia standardaeg|Davise aeg|Dumont d’Urville’i aeg|Ida-Austraalia aeg|Mawsoni aeg|Uus-Meremaa aeg|(Palmer)|Rothera aeg|Syowa aeg|(Troll)|Vostoki aeg|Kesk-Euroopa aeg|Araabia standardaeg|Ida-Kasahstani aeg|(Jordaania)|Kamtšatka standardaeg|Lääne-Kasahstani aeg|Lääne-Kasahstani aeg|\
    Türkmenistani standardaeg|Lääne-Kasahstani aeg|Araabia standardaeg|Araabia standardaeg|Aserbaidžaani standardaeg|Indohiina aeg|Krasnojarski standardaeg|Ida-Euroopa aeg|Kõrgõzstani aeg|Brunei aeg|India aeg|Jakutski standardaeg|India aeg|(Süüria)|Bangladeshi standardaeg|Ida-Timori aeg|Pärsia lahe standardaeg|Tadžikistani aeg|\
    Ida-Euroopa aeg|Ida-Euroopa aeg|Ida-Euroopa aeg|Hongkongi standardaeg|Hovdi standardaeg|Irkutski standardaeg|Lääne-Indoneesia aeg|Ida-Indoneesia aeg|Iisraeli aeg|Afganistani aeg|Kamtšatka standardaeg|Pakistani standardaeg|Nepali aeg|Jakutski standardaeg|Krasnojarski standardaeg|Malaisia aeg|Malaisia aeg|Araabia standardaeg|\
    Hiina standardaeg|Magadani standardaeg|Kesk-Indoneesia aeg|Filipiini standardaeg|Pärsia lahe standardaeg|Ida-Euroopa aeg|Krasnojarski standardaeg|Krasnojarski standardaeg|Omski standardaeg|Lääne-Kasahstani aeg|Indohiina aeg|Lääne-Indoneesia aeg|Korea standardaeg|Araabia standardaeg|Ida-Kasahstani aeg|Lääne-Kasahstani aeg|Birma aeg|\
    Araabia standardaeg|Indohiina aeg|Magadani standardaeg|Usbekistani standardaeg|Korea standardaeg|Hiina standardaeg|Singapuri standardaeg|Magadani standardaeg|Taipei standardaeg|Usbekistani standardaeg|Gruusia standardaeg|Iraani standardaeg|Bhutani aeg|Jaapani standardaeg|Krasnojarski standardaeg|Ulaanbaatari standardaeg|(Ürümqi)|\
    Vladivostoki standardaeg|Indohiina aeg|Vladivostoki standardaeg|Jakutski standardaeg|Jekaterinburgi standardaeg|Armeenia standardaeg|Assooride aeg|Atlandi aeg|Lääne-Euroopa aeg|Roheneemesaarte standardaeg|Lääne-Euroopa aeg|Lääne-Euroopa aeg|Greenwichi aeg|Lõuna-Georgia aeg|Greenwichi aeg|Falklandi saarte standardaeg|Kesk-Austraalia aeg|\
    Ida-Austraalia standardaeg|Kesk-Austraalia aeg|Kesk-Austraalia standardaeg|Austraalia Kesk-Lääne standardaeg|Ida-Austraalia aeg|Ida-Austraalia standardaeg|Lord Howe’i aeg|Ida-Austraalia aeg|Lääne-Austraalia standardaeg|Ida-Austraalia aeg|Kesk-Euroopa aeg|Kesk-Euroopa aeg|Samara standardaeg|Ida-Euroopa aeg|Kesk-Euroopa aeg|\
    Kesk-Euroopa aeg|Kesk-Euroopa aeg|Kesk-Euroopa aeg|Ida-Euroopa aeg|Kesk-Euroopa aeg|Kesk-Euroopa aeg|Ida-Euroopa aeg|Kesk-Euroopa aeg|(Iirimaa)|Kesk-Euroopa aeg|(Guernsey)|Ida-Euroopa aeg|(Mani saar)|Türgi standardaeg|(Jersey)|Ida-Euroopa standardaeg|Ida-Euroopa aeg|Moskva standardaeg|Lääne-Euroopa aeg|Kesk-Euroopa aeg|(Ühendkuningriik)|\
    Kesk-Euroopa aeg|Kesk-Euroopa aeg|Kesk-Euroopa aeg|Ida-Euroopa aeg|Moskva standardaeg|Kesk-Euroopa aeg|Moskva standardaeg|Kesk-Euroopa aeg|Kesk-Euroopa aeg|Kesk-Euroopa aeg|Kesk-Euroopa aeg|Ida-Euroopa aeg|Kesk-Euroopa aeg|Samara standardaeg|Kesk-Euroopa aeg|Kesk-Euroopa aeg|Samara standardaeg|Moskva standardaeg|Kesk-Euroopa aeg|\
    Ida-Euroopa aeg|Kesk-Euroopa aeg|Ida-Euroopa aeg|Kesk-Euroopa aeg|Samara standardaeg|Kesk-Euroopa aeg|Kesk-Euroopa aeg|Kesk-Euroopa aeg|Ida-Euroopa aeg|Moskva standardaeg|Kesk-Euroopa aeg|Kesk-Euroopa aeg|Kesk-Euroopa aeg|Ida-Aafrika aeg|India ookeani aeg|Jõulusaare aeg|Kookossaarte aeg|Ida-Aafrika aeg|\
    Prantsuse Antarktiliste ja Lõunaalade aeg|Seišelli aeg|Maldiivi aeg|Mauritiuse standardaeg|Ida-Aafrika aeg|Réunioni aeg|Apia standardaeg|Uus-Meremaa aeg|(Bougainville)|Chathami aeg|Lihavõttesaare aeg|Vanuatu standardaeg|Fööniksisaarte aeg|Tokelau aeg|Fidži standardaeg|Tuvalu aeg|Galapagose aeg|Gambier’ aeg|Saalomoni Saarte aeg|\
    Tšamorro standardaeg|Hawaii-Aleuudi standardaeg|Line’i saarte aeg|Kosrae aeg|Marshalli Saarte aeg|Marshalli Saarte aeg|Markiisaarte aeg|Samoa standardaeg|Nauru aeg|Niue aeg|Norfolki saare aeg|Uus-Kaledoonia standardaeg|Samoa standardaeg|Belau aeg|Pitcairni aeg|Pohnpei aeg|Paapua Uus-Guinea aeg|Cooki saarte standardaeg|\
    Tšamorro standardaeg|Tahiti aeg|Gilberti saarte aeg|Tonga standardaeg|Chuuki aeg|Wake’i aeg|Wallise ja Futuna aeg");

#[rustfmt::skip]
const ET_NAMES: NamesData = NamesData {
    regions: &ET_NAMES_REGIONS,
    languages: &ET_NAMES_LANGUAGES,
    currencies: &ET_NAMES_CURRENCIES,
    language_dialects: &ET_NAMES_LANGUAGE_DIALECTS,
    locale_pattern: "{0} ({1})",
    utc_name: "Koordineeritud maailmaaeg",
    gmt_positive: "GMT +{hour}:{minute}",
    gmt_negative: "GMT −{hour}:{minute}",
    zones: &ET_NAMES_ZONES,
    gmt_zero: "GMT +00:00",
};

#[rustfmt::skip]
const ET_BASE: LocaleData = LocaleData { number: ET_NUMBER, date: ET_DATE, names: ET_NAMES };

#[rustfmt::skip]
pub(super) static ET: LocaleData = ET_BASE;
