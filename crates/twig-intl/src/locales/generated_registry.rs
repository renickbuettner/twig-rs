pub(super) const LANGUAGES: &[(&str, &LocaleData)] = &[
#[cfg(feature = "lang-bg")]
    ("bg", &bg::BG),
#[cfg(feature = "lang-ca")]
    ("ca", &ca::CA),
#[cfg(feature = "lang-cs")]
    ("cs", &cs::CS),
#[cfg(feature = "lang-da")]
    ("da", &da::DA),
#[cfg(feature = "lang-de")]
    ("de", &de::DE),
#[cfg(feature = "lang-el")]
    ("el", &el::EL),
    ("en", &en::EN),
#[cfg(feature = "lang-es")]
    ("es", &es::ES),
#[cfg(feature = "lang-et")]
    ("et", &et::ET),
#[cfg(feature = "lang-fi")]
    ("fi", &fi::FI),
#[cfg(feature = "lang-fr")]
    ("fr", &fr::FR),
#[cfg(feature = "lang-ga")]
    ("ga", &ga::GA),
#[cfg(feature = "lang-hr")]
    ("hr", &hr::HR),
#[cfg(feature = "lang-hu")]
    ("hu", &hu::HU),
#[cfg(feature = "lang-is")]
    ("is", &is::IS),
#[cfg(feature = "lang-it")]
    ("it", &it::IT),
#[cfg(feature = "lang-ja")]
    ("ja", &ja::JA),
#[cfg(feature = "lang-lt")]
    ("lt", &lt::LT),
#[cfg(feature = "lang-lv")]
    ("lv", &lv::LV),
#[cfg(feature = "lang-mt")]
    ("mt", &mt::MT),
#[cfg(feature = "lang-nb")]
    ("nb", &nb::NB),
#[cfg(feature = "lang-nl")]
    ("nl", &nl::NL),
#[cfg(feature = "lang-pl")]
    ("pl", &pl::PL),
#[cfg(feature = "lang-pt")]
    ("pt", &pt::PT),
#[cfg(feature = "lang-ro")]
    ("ro", &ro::RO),
#[cfg(feature = "lang-ru")]
    ("ru", &ru::RU),
#[cfg(feature = "lang-sk")]
    ("sk", &sk::SK),
#[cfg(feature = "lang-sl")]
    ("sl", &sl::SL),
#[cfg(feature = "lang-sr")]
    ("sr", &sr::SR),
#[cfg(feature = "lang-sv")]
    ("sv", &sv::SV),
#[cfg(feature = "lang-tr")]
    ("tr", &tr::TR),
#[cfg(feature = "lang-uk")]
    ("uk", &uk::UK),
#[cfg(feature = "lang-zh")]
    ("zh", &zh::ZH),
];
pub(super) const VARIANTS: &[(&str, Option<&str>, Option<&str>, &LocaleData)] = &[
#[cfg(feature = "lang-de")]
    ("de", None, Some("AT"), &de::DE_AT),
#[cfg(feature = "lang-de")]
    ("de", None, Some("CH"), &de::DE_CH),
    ("en", None, Some("GB"), &en::EN_GB),
#[cfg(feature = "lang-es")]
    ("es", None, Some("MX"), &es::ES_MX),
#[cfg(feature = "lang-es")]
    ("es", None, Some("US"), &es::ES_US),
#[cfg(feature = "lang-fr")]
    ("fr", None, Some("CA"), &fr::FR_CA),
#[cfg(feature = "lang-fr")]
    ("fr", None, Some("CH"), &fr::FR_CH),
#[cfg(feature = "lang-fr")]
    ("fr", None, Some("BE"), &fr::FR_BE),
#[cfg(feature = "lang-it")]
    ("it", None, Some("CH"), &it::IT_CH),
#[cfg(feature = "lang-nl")]
    ("nl", None, Some("BE"), &nl::NL_BE),
#[cfg(feature = "lang-pt")]
    ("pt", None, Some("PT"), &pt::PT_PT),
#[cfg(feature = "lang-sr")]
    ("sr", Some("Latn"), None, &sr::SR_LATN),
#[cfg(feature = "lang-zh")]
    ("zh", Some("Hans"), None, &zh::ZH_HANS),
#[cfg(feature = "lang-zh")]
    ("zh", Some("Hans"), Some("CN"), &zh::ZH_HANS_CN),
#[cfg(feature = "lang-zh")]
    ("zh", Some("Hant"), None, &zh::ZH_HANT),
#[cfg(feature = "lang-zh")]
    ("zh", None, Some("TW"), &zh::ZH_TW),
#[cfg(feature = "lang-zh")]
    ("zh", Some("Hant"), Some("TW"), &zh::ZH_HANT_TW),
#[cfg(feature = "lang-zh")]
    ("zh", None, Some("HK"), &zh::ZH_HK),
#[cfg(feature = "lang-zh")]
    ("zh", Some("Hant"), Some("HK"), &zh::ZH_HANT_HK),
#[cfg(feature = "lang-zh")]
    ("zh", None, Some("MO"), &zh::ZH_MO),
#[cfg(feature = "lang-zh")]
    ("zh", Some("Hant"), Some("MO"), &zh::ZH_HANT_MO),
];
