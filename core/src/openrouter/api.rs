use anyhow::Result;
use reqwest::{Client, Response};
use serde_json::Value;
use std::sync::OnceLock;

const API_URL: &str = "https://openrouter.ai/api/v1/chat/completions";
static OPENROUTER_API_KEY: OnceLock<String> = OnceLock::new();

pub async fn send_request(bot_name: String, json: Value) -> Result<Response> {
    let client = Client::new();
    let api_key = OPENROUTER_API_KEY
        .get_or_init(|| dotenvy::var("OPENROUTER_API_KEY").expect("OPENROUTER_API_KEY not set"));
    let reqwest = client
        .post(API_URL)
        .bearer_auth(api_key)
        .header("HTTP-Referer", "https://valeena.dev")
        .header("X-Title", bot_name)
        .json(&json)
        .send()
        .await?;
    Ok(reqwest)
}
