use crate::error::BraveAPIError;
use crate::llm_context::request::{
    FilterParameters,
    LocationHeaders,
    QueryParameters,
    SizeParameters,
};
use crate::llm_context::response;
use anyhow::bail;
use bon::Builder;
use serde::{Deserialize, Serialize};
use tracing::error;

#[derive(Serialize, Deserialize, Builder, Debug)]
pub struct BraveRequest {
    #[serde(flatten)]
    pub query: QueryParameters,
    #[serde(flatten)]
    pub size: Option<SizeParameters>,
    #[serde(flatten)]
    pub filter: Option<FilterParameters>,
    #[serde(flatten)]
    pub location: Option<LocationHeaders>,
}

#[derive(Debug)]
pub struct BraveClient {
    pub reqwest: reqwest::Client,
    pub api_key: String,
}

impl BraveClient {
    pub fn new(reqwest: reqwest::Client, api_key: impl Into<String>) -> Self {
        let api_key = api_key.into();
        Self { reqwest, api_key }
    }
    pub async fn search(&self, req: &BraveRequest) -> anyhow::Result<response::Response> {
        const API_URL: &str = "https://api.search.brave.com/res/v1/llm/context";

        let response = self
            .reqwest
            .post(API_URL)
            .header("accept", "application/json")
            .header("Accept-Encoding", "gzip")
            .header("x-subscription-token", &self.api_key)
            .header("Content-Type", "application/json")
            .json(req)
            .send()
            .await
            .map_err(BraveAPIError::Request)?;

        let body_text = response
            .text()
            .await
            .map_err(BraveAPIError::Request)
            .inspect_err(|e| error!("BRAVE ERROR: {e}"))?;

        //debug!(body_text);

        let ser = serde_json::from_str::<response::Response>(&body_text);

        //debug!("***BRAVE_CLIENT RESPONSE***: {ser:?}");

        match ser {
            Ok(res) => Ok(res),
            Err(e) => bail!("Error with the Brave Response deserializing: {e}"),
        }
    }
}
