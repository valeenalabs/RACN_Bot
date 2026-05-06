use serde::{Deserialize, Serialize};
use serde_inline_default::serde_inline_default;
use std::collections::HashMap;

#[derive(Clone, Serialize, Deserialize)]
#[serde_inline_default]
pub struct Observability {
    /// Unique identifier for the end user
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde_inline_default(None)]
    pub user: Option<String>,
    /// Max 256 chars. Groups related requests. Body value overrides x-session-id header.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde_inline_default(None)]
    pub session_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde_inline_default(None)]
    pub trace: Option<Trace>,
    /// Max 16 pairs. Keys ≤ 64 chars. Values ≤ 512 chars.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde_inline_default(None)]
    pub metadata: Option<HashMap<String, String>>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde_inline_default]
pub struct Trace {
    /// Trace identifier for distributed tracing
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde_inline_default(None)]
    pub trace_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde_inline_default(None)]
    pub trace_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde_inline_default(None)]
    pub span_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde_inline_default(None)]
    pub generation_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde_inline_default(None)]
    pub parent_span_id: Option<String>,
}
