use crate::openrouter_sdk::messages::AssistantMessage;
use derive_new::new;
use serde::{Deserialize, Serialize};
use strum::{AsRefStr, Display, EnumIs};

#[allow(clippy::too_many_arguments)]
#[derive(new, Deserialize, Clone)]
pub struct OpenRouterResponse {
    /// List of completion choices
    pub choices: Vec<ChatChoice>,
    /// Unix timestamp of creation
    pub created: i64,
    /// Unique completion identifier
    pub id: String,
    /// Model actually used
    pub model: String,
    /// "chat.completion"
    pub object: serde_json::Value,
    pub system_fingerprint: Option<String>,
    /// Tier used by upstream provider
    pub service_tier: Option<String>,
    pub usage: ChatUsage,
}

/// List of completion choices
#[derive(Deserialize, Clone)]
pub struct ChatChoice {
    /// "stop" "length" "tool_calls" "content_filter" "error"
    pub finish_reason: FinishReason,
    pub message: AssistantMessage,
}

#[derive(Deserialize, Clone, Debug, Display, PartialEq, AsRefStr, EnumIs)]
#[serde(rename_all = "lowercase")]
pub enum FinishReason {
    #[serde(rename = "tool_calls")]
    ToolCalls,
    Stop,
    Length,
    #[serde(rename = "content_filter")]
    ContentFilter,
    Error,
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
pub struct ChatUsage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}
