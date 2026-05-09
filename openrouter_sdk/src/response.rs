use crate::message::AssistantMessage;
use serde::Deserialize;
use strum::{AsRefStr, Display, EnumIs};

pub type OpenRouterResponse = Response;
#[allow(clippy::too_many_arguments)]
#[derive(Deserialize, Clone, Eq, PartialEq)]
pub struct Response {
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
}

/// List of completion choices
#[derive(Deserialize, Clone, Eq, PartialEq)]
pub struct ChatChoice {
    /// "stop" "length" "tool_calls" "content_filter" "error"
    pub finish_reason: FinishReason,
    pub message: AssistantMessage,
}
#[derive(Deserialize, Clone, Debug, Display, PartialEq, AsRefStr, EnumIs, Eq)]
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
