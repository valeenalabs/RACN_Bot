use crate::openrouter_sdk::messages::AssistantMessage;
use derive_new::new;
use serde::{Deserialize, Serialize};

#[allow(clippy::too_many_arguments)]
#[derive(new, Serialize, Deserialize, Clone)]
pub struct OpenRouterResponse {
    /// Unique completion identifier
    pub id: String,
    /// "chat.completion"
    pub object: String,
    /// Unix timestamp
    pub created: i64,
    /// Model actually used
    pub model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_fingerprint: Option<String>,
    /// Tier used by upstream provider
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_tier: Option<String>,
    pub choices: Vec<ChatChoice>,
    pub usage: ChatUsage,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ChatChoice {
    /// "stop" "length" "tool_calls" "content_filter" "error"
    pub finish_reason: String,
    pub message: AssistantMessage,
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
pub struct ChatUsage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}
