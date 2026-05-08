use crate::error::BraveAPIError;
use crate::llm_context::request::{
    FilterParameters,
    LocationHeaders,
    QueryParameters,
    SizeParameters,
};
use crate::llm_context::response;
use bon::Builder;
use serde::Serialize;

#[derive(Serialize, Builder, Debug)]
pub struct LLMContextRequest {
    #[serde(flatten)]
    pub query: QueryParameters,
    #[serde(flatten)]
    pub size: Option<SizeParameters>,
    #[serde(flatten)]
    pub filter: Option<FilterParameters>,
    #[serde(flatten)]
    pub location: Option<LocationHeaders>,
}

#[derive(Builder, Debug)]
pub struct BraveClient {
    pub reqwest: reqwest::Client,
    pub api_key: String,
    pub brave_request: LLMContextRequest,
}

impl BraveClient {
    pub async fn send(&self) -> anyhow::Result<response::Grounding> {
        // TODO: put the url
        const API_URL: &str = "";

        let response = self
            .reqwest
            .post(API_URL)
            .header("accept", "application/json")
            .header("Accept-Encoding", "gzip")
            .header("x-subscription-token", &self.api_key)
            .header("Content-Type", "application/json")
            .json(&self.brave_request)
            .send()
            .await
            .map_err(BraveAPIError::Request)?;

        let body_text = response.text().await.map_err(BraveAPIError::Request)?;

        Ok(serde_json::from_str::<response::Grounding>(&body_text).map_err(BraveAPIError::Json)?)
    }
}
