use crate::message::Message;
use crate::parameter::ModelParameters;
use crate::tool::Tool;
use anyhow::Result;
use bon::Builder;
use serde::Serialize;
use std::collections::VecDeque;
use std::sync::OnceLock;
use tracing::{debug, error};

// TODO: move to config?
const API_URL: &str = "https://openrouter.ai/api/v1/chat/completions";
// TODO: be sent by the caller
static OPENROUTER_API_KEY: OnceLock<String> = OnceLock::new();

#[derive(Builder, Serialize, Clone)]
pub struct OpenRouterRequest {
    pub messages: VecDeque<Message>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<Tool>>,
    #[serde(flatten)]
    pub parameters: ModelParameters,
}

// TODO: build the impl
