use crate::openrouter_sdk::error::Error;
use crate::openrouter_sdk::messages::ChatMessage;
use crate::openrouter_sdk::observability::Observability;
use crate::openrouter_sdk::parameters::Parameters;
use crate::openrouter_sdk::responses::OpenRouterResponse;
use crate::openrouter_sdk::tools::Tool;
use anyhow::Result;
use derive_builder::Builder;
use serde::Serialize;
use serde_inline_default::serde_inline_default;
use std::collections::VecDeque;
use std::sync::OnceLock;
use tracing::{debug, error};

const API_URL: &str = "https://openrouter.ai/api/v1/chat/completions";
static OPENROUTER_API_KEY: OnceLock<String> = OnceLock::new();

#[serde_inline_default]
#[derive(Builder, Serialize, Clone)]
pub struct OpenRouterRequest {
    pub messages: VecDeque<ChatMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(setter(strip_option), default = None)]
    pub tools: Option<Vec<Tool>>,
    #[serde(flatten)]
    pub parameters: Parameters,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(setter(strip_option), default = None)]
    pub observability: Option<Observability>,
}

impl OpenRouterRequest {
    pub async fn send(&self, client: reqwest::Client) -> Result<OpenRouterResponse, Error> {
        let api_key = OPENROUTER_API_KEY.get_or_init(|| {
            dotenvy::var("OPENROUTER_API_KEY").expect("OPENROUTER_API_KEY not set!")
        });
        let response = client
            .post(API_URL)
            .bearer_auth(api_key)
            .header("X-Title", "Valeenaland")
            .json(&self)
            .send()
            .await?;

        self.handle_response(response).await
    }

    async fn handle_response(&self, res: reqwest::Response) -> Result<OpenRouterResponse, Error> {
        let status = res.status();
        let body_text = res
            .text()
            .await
            .unwrap_or_else(|_| "(failed to read body)".to_string());

        debug!("OpenRouter response: status={}, body={}", status, body_text);

        if status.is_success() {
            serde_json::from_str::<OpenRouterResponse>(&body_text).map_err(|e| {
                error!("Failed to deserialize Response! BodyText: {body_text}\nError: {e}");
                Error::new(
                    Some(status.as_u16()),
                    format!("Response deserialization failed: {}", e),
                    None,
                )
            })
        } else {
            match serde_json::from_str::<Error>(&body_text) {
                Ok(err) => Err(err),
                Err(parse_err) => {
                    error!(
                        "Failed to deserialize Error from response: {} (body: {})",
                        parse_err, body_text
                    );
                    Err(Error::new(
                        Some(status.as_u16()),
                        format!("Error response deserialization failed: {}", parse_err),
                        None,
                    ))
                }
            }
        }
    }
}
