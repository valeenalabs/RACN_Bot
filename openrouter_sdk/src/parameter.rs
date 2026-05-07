use crate::tool::Tool;
use bon::Builder;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[allow(clippy::too_many_arguments)]
#[derive(Builder, Serialize, Clone)]
#[builder(on(String, into))]
pub struct ModelParameters {
    /// The model id
    pub model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parallel_tool_calls: Option<bool>,
    /// Sampling randomness
    /// Range: 0-2
    /// Default: 1
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    /// Nucleus sampling cutoff
    /// Range: 0-1
    /// Default: 1
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f64>,
    /// Max tokens in the reply
    /// Range: >= 1
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_completion_tokens: Option<i32>,
    /// Penalizes tokens by frequency in output so far
    /// Range: -2-2
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frequency_penalty: Option<f64>,
    /// Penalizes tokens already present in the output
    /// Range: -2-2
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presence_penalty: Option<f64>,
    /// Configuration options for reasoning models
    //#[serde(skip_serializing_if = "Option::is_none")]
    //pub reasoning: Option<Reasoning>,
    /// For deterministic outputs when possible
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<i32>,
    /// Up to 4 stop sequences
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream: Option<bool>,
    /// Limits token choices at each step.
    /// 1 = always pick most likely token.
    /// 0 = disabled (consider all tokens).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_k: Option<i32>,
    /// Penalizes token repetition based on original probability.
    /// >1 discourages repetition, <1 encourages it.
    /// Too high can cause incoherence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repetition_penalty: Option<f64>,
    /// Minimum probability for a token relative to the most likely token.
    /// e.g. 0.1 = only tokens at least 1/10th as probable as the top token.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_p: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_a: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub structured_outputs: Option<bool>,
    /// Constrains response length/detail.
    /// Maps to Anthropic output_config.effort. "max" requires Claude Opus 4.6+.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verbosity: Option<String>,
    /// Per-token probability bias adjustments
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logit_bias: Option<HashMap<String, f64>>,
    /// Include log probabilities in response
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logprobs: Option<bool>,
    /// How many top-token logprobs to return per position
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_logprobs: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<Tool>>,
}
