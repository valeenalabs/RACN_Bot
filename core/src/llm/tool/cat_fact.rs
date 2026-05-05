use crate::openrouter_sdk::tools::{FunctionTool, Tool};
use anyhow::{anyhow, Result};
use serde::Deserialize;
use tracing::error;

const API_URL: &str = "https://meowfacts.herokuapp.com/";

#[derive(Debug, Deserialize)]
pub struct CatFactResponse {
	data: String,
}

pub fn cat_fact_tool() -> Tool {
	Tool::Function(FunctionTool::new(
		String::from("catfacts"),
		String::from("Get a random cat fact"),
		None,
	))
}

pub async fn request_cat_fact(client: reqwest::Client) -> Result<String> {
	let response = client
		.get(API_URL)
		.send()
		.await
		.inspect_err(|e| error!("There was en error with the cat fact API: {e}"))?;
	let body_text = response
		.text()
		.await
		.unwrap_or_else(|_| anyhow!("failed to read body text for cat fact!").to_string());
	Ok(serde_json::from_str::<CatFactResponse>(&body_text)?.data)
}
