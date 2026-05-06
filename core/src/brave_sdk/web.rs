use serde::{Deserialize, Serialize};
use serde_inline_default::serde_inline_default;

#[serde_inline_default]
#[derive(Serialize, Debug, Deserialize, Clone, Default)]
pub struct WebResult {
    #[serde(rename = "type")]
    #[serde_inline_default(String::from("search"))]
    pub result_type: String,
    pub results: Vec<Result>,
}

#[serde_inline_default]
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Result {
    pub title: String,
    pub url: String,
    pub is_source_local: bool,
    pub is_source_both: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_age: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_fetched: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fetched_content_timestamp: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<Profile>,
    pub language: String,
    pub family_friendly: bool,
    #[serde(rename = "type")]
    #[serde_inline_default(String::from("search_result"))]
    pub result_type: String,
    pub subtype: String,
    pub is_live: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Profile {
    pub name: String,
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub long_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub img: Option<String>,
}
