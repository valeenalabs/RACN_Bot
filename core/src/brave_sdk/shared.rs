use serde::{Deserialize, Serialize};
use std::sync::OnceLock;
use strum::{Display, EnumIter, EnumString};

pub(crate) static BRAVE_API_KEY: OnceLock<String> = OnceLock::new();

#[derive(Serialize, Deserialize, Clone, Debug, EnumIter, EnumString, Display)]
#[serde(rename_all = "lowercase")]
pub enum SearchLang {
    AR,
    EU,
    Bn,
    BG,
    CA,
    #[serde(rename = "zh-hans")]
    #[strum(serialize = "zh-hans")]
    ZhHans,
    #[serde(rename = "zh-hant")]
    #[strum(serialize = "zh-hant")]
    ZhHant,
    HR,
    CS,
    DA,
    NL,
    EN,
    #[serde(rename = "en-gb")]
    #[strum(serialize = "en-gb")]
    EnGB,
    ET,
    FI,
    FR,
    GL,
    DE,
    EL,
    GU,
    HE,
    HI,
    HU,
    IS,
    IT,
    JP,
    KN,
    KO,
    LV,
    LT,
    MS,
    ML,
    MR,
    NB,
    PL,
    #[strum(serialize = "pt-br")]
    #[serde(rename = "pt-br")]
    PtBR,
    #[strum(serialize = "pt-bt")]
    #[serde(rename = "pt-bt")]
    PtBt,
    PA,
    RO,
    RU,
    SR,
    SK,
    SL,
    ES,
    SV,
    TA,
    TE,
    TH,
    TR,
    UK,
    VI,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SearchOperators {
    pub applied: bool,
    pub cleaned_query: String,
    pub sites: Vec<String>,
}
#[derive(Serialize, Deserialize, Clone, Debug, EnumIter, EnumString, Display)]
#[serde(rename_all = "UPPERCASE")]
pub enum Country {
    AR,
    AU,
    AT,
    BE,
    BR,
    CA,
    Cl,
    Dk,
    MX,
    NL,
    NZ,
    NO,
    CN,
    PL,
    PT,
    PH,
    RU,
    SA,
    ZA,
    ES,
    SE,
    CH,
    TW,
    TR,
    GB,
    US,
    ALL,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "lowercase")]
pub enum SearchType {
    Discussion,
    Search,
    Videos,
    FAQ,
    Infobox,
    Locations,
    Mixed,
    News,
    Summarizer,
    Rich,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "lowercase")]
pub enum Units {
    Imperial,
    Metric,
}
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "lowercase")]
pub enum SafeSearch {
    Off,
    Moderate,
    Strict,
}

#[derive(Serialize, Debug, Clone)]
pub enum Freshness {
    #[serde(rename = "lowercase")]
    PD,
    #[serde(rename = "lowercase")]
    PW,
    #[serde(rename = "lowercase")]
    PM,
    #[serde(rename = "lowercase")]
    PY,
    #[serde(untagged)]
    Custom(String),
}
