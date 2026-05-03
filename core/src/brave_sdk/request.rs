use crate::brave_sdk::search::{SearchRequest, SearchResponse};
use anyhow::{anyhow, bail, Result};
use serde::Deserialize;
use std::sync::OnceLock;
use thiserror::Error;

const API_URL: &str = "https://api.search.brave.com/res/v1/web/search";
static BRAVE_API_KEY: OnceLock<String> = OnceLock::new();

#[derive(Error, Debug, Deserialize)]
pub enum SearchError {
	#[error("SearchResponse deserialization failed with code {status:?}: {err:?}")]
	DeserializeError {
		status: Option<u16>,
		err: String
	},
	#[error("Failed to deserialzie Error from response: {parse_err:?} (body: {body_text:?})")]
	ParseError {
		parse_err: String,
		body_text: String
	}
}

impl SearchRequest {
    pub async fn send(
        &self,
        client: reqwest::Client,
    ) -> Result<SearchResponse, anyhow::Error> {
	    let api_key = BRAVE_API_KEY.get_or_init(|| {
		    dotenvy::var("BRAVE_API_KEY").expect("BRAVE_API_KEY not set!")
	    });

	    let response = client
		    .post(API_URL)
		    .header("Accept", "application/json")
		    .header("Accept-Encoding", "gzip")
		    .header("X-Subscription-Token", api_key)
		    .header("Content-Type", "application/json")
		    .json(&self)
		    .send()
		    .await?;

        self.handle_response(response).await
    }

	pub async fn handle_response(&self, res: reqwest::Response) -> Result<SearchResponse,
		anyhow::Error> {
		let status = res.status();
		let body_text = res.text().await.unwrap_or_else(|_| "(failed to read body".to_string());

		if status.is_success() {
			serde_json::from_str::<SearchResponse>(&body_text)
				.map_err(|err| {
					anyhow!(SearchError::DeserializeError { status: Some(status.as_u16()), err:
						err.to_string()})
				})
	 	} else {
			match serde_json::from_str::<SearchError>(&body_text) {
				Ok(err) => bail!(err),
				Err(parse_err) => bail!(SearchError::ParseError { parse_err: parse_err.to_string(),
					body_text })
			}
		}


	}
}
