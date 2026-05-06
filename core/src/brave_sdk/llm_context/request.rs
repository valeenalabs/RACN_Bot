use crate::brave_sdk::llm_context::response::LLMContextResponse;
use crate::brave_sdk::shared::{Country, Freshness, SearchLang};
use derive_builder::Builder;
use derive_new::new;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_inline_default::serde_inline_default;

#[derive(Serialize, Debug, Clone)]
pub enum ContextThresholdMode {
    Disabled,
    Strict,
    Lenient,
    Balanced,
}

#[derive(Debug, Serialize, Builder, Clone)]
pub struct LLMContextRequestBody {
    #[serde(rename = "q")]
    pub query: String,
    #[builder(default = Some(Country::ALL))]
    pub country: Option<Country>,
    #[builder(default = Some(SearchLang::EN))]
    pub search_lang: Option<SearchLang>,
    #[builder(default = 20)]
    pub count: i32,
    #[builder(default = false)]
    pub spellcheck: bool,
    #[builder(default = 5)]
    pub maximum_number_of_urls: i32,
    #[builder(default = 8192)]
    pub maximum_number_of_tokens: i32,
    #[builder(default = 50)]
    pub maximum_number_of_snippets: i32,
    #[builder(default = ContextThresholdMode::Balanced)]
    pub context_threshold_mode: ContextThresholdMode,
    #[builder(default = 4196)]
    pub maximum_number_of_tokens_per_url: i32,
    #[builder(default = 50)]
    pub maximum_number_of_snippets_per_url: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(default = None)]
    pub goggles: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(default = None)]
    pub freshness: Option<Freshness>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(default = None)]
    pub enable_local: Option<bool>,
    #[builder(default = false)]
    pub enable_source_metadata: bool,
}

#[serde_inline_default]
#[derive(Debug, new, Clone, Serialize, Deserialize)]
pub struct LLMContextRequest {
    #[serde(rename = "q", default)]
    pub query: Option<String>,
    #[serde(default)]
    pub queries: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde_inline_default(None)]
    pub country: Option<Country>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde_inline_default(None)]
    pub search_lang: Option<SearchLang>,
}

impl LLMContextRequest {
    pub fn into_queries(self) -> Vec<String> {
        if let Some(q) = self.query {
            vec![q]
        } else {
            self.queries.unwrap_or_default()
        }
    }
}

const API_URL: &str = "https://api.search.brave.com/res/v1/llm/context";

impl LLMContextRequestBody {
    pub async fn send(&self, client: Client) -> anyhow::Result<LLMContextResponse> {
        tracing::debug!("Entering LLMContextRequest::send!");
        let api_key = super::super::shared::BRAVE_API_KEY
            .get_or_init(|| dotenvy::var("BRAVE_API_KEY").expect("BRAVE_API_KEY not set!"));

        let response = client
            .post(API_URL)
            .header("accept", "application/json")
            .header("Accept-Encoding", "gzip")
            .header("x-subscription-token", api_key)
            .header("Content-Type", "application/json")
            .json(&self)
            .send()
            .await?;

        let body_text = response.text().await?;

        let result = serde_json::from_str::<LLMContextResponse>(&body_text).inspect_err(|e| {
            tracing::error!(
                "there was an error while deserializing the LLm \
		    Context \
		    response: \
		    {e}"
            )
        })?;

        Ok(result)
    }
}
