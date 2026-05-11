#![allow(clippy::duplicated_attributes)]

use bon::Builder;
use serde::{Deserialize, Serialize};
use strum::{Display, EnumIs, EnumIter, EnumString};

// REQUEST TYPES
pub type BraveQueryParameters = request::QueryParameters;
pub type BraveSizeParameters = request::SizeParameters;
pub type BraveFilterParameters = request::FilterParameters;
pub type BraveLocationHeaders = request::LocationHeaders;

// RESPONSE TYPES
pub type BraveResponse = response::Response;

pub mod request {
    /// Context Size Guidelines
    /// Adjust context parameters based on your task complexity.
    /// For agent tool calls, smaller budgets keep responses fast; for deep research, increase them:
    /// Examples:
    /// ```text
    /// Preset           count  max_tokens
    /// ───────────────────────────────────
    /// SimpleFactual       5     2048
    /// StandardQueries    20     8192
    /// ComplexResearch    50    16384
    /// ```
    use super::*;

    #[derive(Serialize, Deserialize, Builder, Debug)]
    #[builder(on(String, into), on(f32, into))]
    pub struct QueryParameters {
        #[serde(rename = "q")]
        pub query: String,
        /// [`Country`] for search results
        #[builder(default)]
        pub country: Country,
        /// [`Language`] preference for results
        #[builder(default)]
        pub search_lang: SearchLang,
        /// Maximum number of search results to consider
        #[serde(skip_serializing_if = "Option::is_none")]
        pub count: Option<i8>,
        /// Filter results by their [`Freshness`]
        #[serde(skip_serializing_if = "Option::is_none")]
        pub freshness: Option<Freshness>,
    }

    #[derive(Serialize, Deserialize, Builder, Debug)]
    #[builder(on(i8, into), on(i16, into))]
    pub struct SizeParameters {
        /// Maximum URLs in the response
        #[serde(skip_serializing_if = "Option::is_none")]
        pub maximum_number_of_urls: Option<i8>,
        /// Approximate maximum tokens in context
        #[serde(skip_serializing_if = "Option::is_none")]
        pub maximum_number_of_tokens: Option<i16>,
        /// Maximum snippets across all URLs
        #[serde(skip_serializing_if = "Option::is_none")]
        pub maximum_number_of_snippets: Option<i8>,
        /// Maximum tokens per individual URL
        #[serde(skip_serializing_if = "Option::is_none")]
        pub maximum_number_of_tokens_per_url: Option<i16>,
        /// Maximum snippets per individual URL
        #[serde(skip_serializing_if = "Option::is_none")]
        pub maximum_number_of_snippets_per_url: Option<i8>,
    }

    #[derive(Builder, Deserialize, Serialize, Debug)]
    pub struct FilterParameters {
        /// Relevance threshold for including content
        /// [`ContextThresholdMode`]
        #[builder(default)]
        pub context_threshold_mode: ContextThresholdMode,
        /// Enable local recall for location-aware queries.
        /// ```text
        /// VALUE               BEHAVIOR
        /// ───────────────────────────────────
        /// null (not set)      Auto-detect — default, local recall is enabled automatically when any location header is provided
        /// true                Force local — always use local recall, even without location headers
        /// false               Force standard — always use standard web ranking, even when location headers are present
        /// ```
        #[serde(skip_serializing_if = "Option::is_none")]
        #[builder(into)]
        pub enable_local: Option<bool>,
        /// Goggle URL or inline definition for custom re-ranking
        /// https://api-dashboard.search.brave.com/documentation/resources/goggles
        #[serde(skip_serializing_if = "Option::is_none")]
        pub goggles: Option<Vec<String>>,
    }

    #[derive(Serialize, Deserialize, Builder, Debug)]
    #[builder(on(String, into), on(f32, into))]
    pub struct LocationHeaders {
        #[serde(skip_serializing_if = "Option::is_none", rename = "X-Loc-Lat")]
        pub x_loc_cat: Option<f32>,
        #[serde(skip_serializing_if = "Option::is_none", rename = "X-Loc-Long")]
        pub x_loc_long: Option<f32>,
        #[serde(skip_serializing_if = "Option::is_none", rename = "X-LoC-City")]
        pub x_loc_city: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none", rename = "X-Loc-State")]
        pub x_loc_state: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none", rename = "X-Loc-State-Name")]
        pub x_loc_state_name: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none", rename = "X-Loc-Country")]
        pub x_loc_country: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none", rename = "X-Loc-Postal-Code")]
        pub x_loc_postal_code: Option<String>,
    }
}

pub mod response {
    use super::*;
    /// Point of interest data (only with local recall enabled)
    pub type POIItem = GroundingItem;
    /// Map/place results (only with local recall enabled)
    pub type MapItem = GroundingItem;

    #[derive(Debug, Deserialize)]
    pub struct Response {
        pub grounding: Grounding,
        pub sources: Option<Sources>,
    }

    /// Container for all grounding content by type
    #[derive(Debug, Deserialize, PartialEq, Eq)]
    pub struct Grounding {
        /// Array of URL objects with extracted content (main grounding data)
        pub generic: Option<Vec<GroundingItem>>,
        /// Point of interest data (only with local recall enabled)
        pub poi: Option<POIItem>,
        /// Map/place results (only with local recall enabled)
        pub map: Option<Vec<MapItem>>,
    }

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    pub struct GroundingItem {
        pub name: Option<String>,
        /// Source URL
        pub url: Option<String>,
        /// Page title
        pub title: Option<String>,
        /// Extracted text chunks from the page relevant to the query
        pub snippets: Option<Vec<String>>,
    }

    /// Metadata for all referenced URLs, keyed by URL
    pub type Sources = std::collections::HashMap<String, Source>;
    /// Metadata for all referenced URLs, keyed by URL
    #[derive(Debug, Deserialize, PartialEq, Eq)]
    pub struct Source {
        /// Page title
        pub title: String,
        /// Page title
        pub hostname: String,
        /// Page modification dates (when available)
        pub age: Option<Vec<String>>,
    }
}

/// ```text
/// Mode       Behavior
/// ───────────────────────────────────
/// strict    Higher threshold — fewer but more relevant results
/// balanced  Default — good balance between coverage and relevance
/// lenient   Lower threshold — more results, may include less relevant content
/// disabled  No threshold filtering — return all extracted content
/// ```
#[derive(Default, Debug, PartialEq, Eq, Serialize, Deserialize, EnumString, EnumIs, Display)]
#[serde(rename_all = "lowercase")]
pub enum ContextThresholdMode {
    /// Higher threshold — fewer but more relevant results
    #[default]
    Strict,
    /// Default — good balance between coverage and relevance
    Balanced,
    /// Lower threshold — more results, may include less relevant content
    Lenient,
    /// No threshold filtering — return all extracted content
    Disabled,
}
#[derive(Serialize, Deserialize, Clone, Debug, EnumIter, EnumString, Display, Default)]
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
    #[default]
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

#[derive(Serialize, Deserialize, Clone, Debug, EnumIter, EnumString, Display, Default)]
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
    #[default]
    ALL,
}

/// The freshness parameter filters results used for context by their freshness.
/// The freshness of a page is determined by the most relevant date reported by the content, such as its published or last modified date.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(untagged, rename_all = "lowercase")]
pub enum Freshness {
    /// Pages aged 24 hours or less
    PD,
    /// Pages aged 7 days or less
    PW,
    /// Pages aged 31 days or less
    PM,
    /// Pages aged 365 days or less
    PY,
    /// Custom date range, e.g. 2022-04-01to2022-07-30
    Custom(String),
}
