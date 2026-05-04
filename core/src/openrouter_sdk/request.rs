use crate::openrouter_sdk::error::Error;
use crate::openrouter_sdk::messages::ChatMessage;
use crate::openrouter_sdk::observability::Observability;
use crate::openrouter_sdk::responses::{OpenRouterResponse};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::sync::OnceLock;
use derive_builder::Builder;
use serde_inline_default::serde_inline_default;
use tracing::{error, debug};
use crate::openrouter_sdk::tools::Tool;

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
        let body_text = res.text().await.unwrap_or_else(|_| "(failed to read body)".to_string());

        debug!("OpenRouter response: status={}, body={}", status, body_text);

        if status.is_success() {
            serde_json::from_str::<OpenRouterResponse>(&body_text)
                .map_err(|e| {
                    error!("Failed to deserialize Response! BodyText: {body_text}\nError: {e}");
                    Error::new(Some(status.as_u16()), format!("Response deserialization failed: {}", e), None)
                })
        } else {
            match serde_json::from_str::<Error>(&body_text) {
                Ok(err) => Err(err),
                Err(parse_err) => {
                    error!("Failed to deserialize Error from response: {} (body: {})", parse_err, body_text);
                    Err(Error::new(
                        Some(status.as_u16()),
                        format!("Error response deserialization failed: {}", parse_err),
                        None
                    ))
                }
            }
        }
    }
}


#[allow(clippy::too_many_arguments)]
#[serde_inline_default]
#[derive(Builder, Serialize, Deserialize, Clone)]
pub struct Parameters {
    /// The model id
    #[builder(setter(into))]
    pub model: String,
    /// Sampling randomness
    /// Range: 0-2
    /// Default: 1
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde_inline_default(None)]
    pub temperature: Option<f64>,
    /// Nucleus sampling cutoff
    /// Range: 0-1
    /// Default: 1
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde_inline_default(None)]
    pub top_p: Option<f64>,
    /// Max tokens in the reply
    /// Range: >= 1
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde_inline_default(None)]
    pub max_completion_tokens: Option<i32>,
    /// Penalizes tokens by frequency in output so far
    /// Range: -2-2
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde_inline_default(None)]
    pub frequency_penalty: Option<f64>,
    /// Penalizes tokens already present in the output
    /// Range: -2-2
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde_inline_default(None)]
    pub presence_penalty: Option<f64>,
    /// For deterministic outputs when possible
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde_inline_default(None)]
    pub seed: Option<i32>,
    /// Up to 4 stop sequences
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde_inline_default(None)]
    pub stop: Option<String>,
	/// Limits token choices at each step.
	/// 1 = always pick most likely token.
	/// 0 = disabled (consider all tokens).
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
    pub top_k: Option<i32>,
	/// Penalizes token repetition based on original probability.
	/// >1 discourages repetition, <1 encourages it.
	/// Too high can cause incoherence.
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub repetition_penalty: Option<f64>,
	/// Minimum probability for a token relative to the most likely token.
	/// e.g. 0.1 = only tokens at least 1/10th as probable as the top token.
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub min_p: Option<f64>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub top_a: Option<f64>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub structured_outputs: Option<bool>,
	/// Constrains response length/detail.
	/// Maps to Anthropic output_config.effort. "max" requires Claude Opus 4.6+.
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub verbosity: Option<String>,
    /// Per-token probability bias adjustments
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde_inline_default(None)]
    pub logit_bias: Option<HashMap<String, f64>>,
    /// Include log probabilities in response
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde_inline_default(None)]
    pub logprobs: Option<bool>,
    /// How many top-token logprobs to return per position
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde_inline_default(None)]
    pub top_logprobs: Option<f64>,
}

