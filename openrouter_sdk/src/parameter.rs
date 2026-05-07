use crate::openrouter_sdk::tools::Tool;
use derive_builder::Builder;
use derive_new::new;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[allow(clippy::too_many_arguments)]
#[derive(Builder, Serialize, Clone)]
pub struct ModelParameters {
    /// The model id
    #[builder(setter(into))]
    pub model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(setter(strip_option), default = None)]
    pub parallel_tool_calls: Option<bool>,
    /// Sampling randomness
    /// Range: 0-2
    /// Default: 1
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(setter(into, strip_option), default = None)]
    pub temperature: Option<f64>,
    /// Nucleus sampling cutoff
    /// Range: 0-1
    /// Default: 1
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(setter(into, strip_option), default = None)]
    pub top_p: Option<f64>,
    /// Max tokens in the reply
    /// Range: >= 1
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(setter(into, strip_option), default = None)]
    pub max_completion_tokens: Option<i32>,
    /// Penalizes tokens by frequency in output so far
    /// Range: -2-2
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(setter(into, strip_option), default = None)]
    pub frequency_penalty: Option<f64>,
    /// Penalizes tokens already present in the output
    /// Range: -2-2
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(setter(into, strip_option), default = None)]
    pub presence_penalty: Option<f64>,
    /// Configuration options for reasoning models
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(setter(into, strip_option), default = None)]
    pub reasoning: Option<Reasoning>,
    /// For deterministic outputs when possible
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(setter(into, strip_option), default = None)]
    pub seed: Option<i32>,
    /// Up to 4 stop sequences
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(setter(into, strip_option), default = None)]
    pub stop: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(setter(strip_option), default = None)]
    pub stream: Option<bool>,
    /// Limits token choices at each step.
    /// 1 = always pick most likely token.
    /// 0 = disabled (consider all tokens).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(setter(into, strip_option), default = None)]
    pub top_k: Option<i32>,
    /// Penalizes token repetition based on original probability.
    /// >1 discourages repetition, <1 encourages it.
    /// Too high can cause incoherence.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(setter(into, strip_option), default = None)]
    pub repetition_penalty: Option<f64>,
    /// Minimum probability for a token relative to the most likely token.
    /// e.g. 0.1 = only tokens at least 1/10th as probable as the top token.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(setter(into, strip_option), default = None)]
    pub min_p: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(setter(into, strip_option), default = None)]
    pub top_a: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(setter(strip_option), default = None)]
    pub structured_outputs: Option<bool>,
    /// Constrains response length/detail.
    /// Maps to Anthropic output_config.effort. "max" requires Claude Opus 4.6+.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(setter(into, strip_option), default = None)]
    pub verbosity: Option<String>,
    /// Per-token probability bias adjustments
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(setter(strip_option), default = None)]
    pub logit_bias: Option<HashMap<String, f64>>,
    /// Include log probabilities in response
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(setter(strip_option), default = None)]
    pub logprobs: Option<bool>,
    /// How many top-token logprobs to return per position
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(setter(into, strip_option), default = None)]
    pub top_logprobs: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(setter(strip_option), default = None)]
    pub tools: Option<Vec<Tool>>,
}

#[derive(Serialize, new, Clone, Debug)]
pub struct Reasoning {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effort: Option<ReasoningEffort>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<ReasoningSummary>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "lowercase", untagged)]
pub enum ReasoningEffort {
    None,
    Minimal,
    Low,
    Medium,
    High,
    XHigh,
}

#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "lowercase", untagged)]
pub enum ReasoningSummary {
    Auto,
    Concise,
    Detailed,
}
