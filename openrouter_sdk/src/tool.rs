use bon::Builder;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use strum::{Display, EnumString, IntoStaticStr};

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(untagged)]
pub enum Tool {
    Function(FunctionToolWrapper),
    OpenRouter(OpenRouterTool),
}

#[derive(Serialize, Deserialize, Clone, Debug, Builder, Eq, PartialEq)]
#[builder(on(String, into))]
pub struct OpenRouterTool {
    #[serde(rename = "type")]
    pub tool_type: String,
    pub parameters: HashMap<String, String>,
}

#[derive(Builder, Serialize, Deserialize, Debug, Clone)]
pub struct FunctionToolWrapper {
    #[serde(rename = "type")]
    #[builder(default = "function".to_string(), setters(vis = ""))]
    tool_type: String,
    pub function: FunctionDefinition,
}

#[derive(Builder, Serialize, Deserialize, Debug, Clone)]
#[builder(on(String, into))]
pub struct FunctionDefinition {
    name: String,
    description: String,
    parameters: FunctionParameters,
}

#[derive(Builder, Serialize, Deserialize, Debug, Clone)]
pub struct FunctionParameters {
    #[serde(rename = "type")]
    #[builder(default = "object".to_string(), setters(vis = ""))]
    parameters_type: String,
    pub properties: HashMap<String, ParameterProperty>,
    #[builder(default = vec![])]
    pub required: Vec<String>,
}

#[derive(Builder, Serialize, Deserialize, Debug, Clone, Eq, PartialEq)]
pub struct ParameterProperty {
    #[serde(rename = "type")]
    pub property_type: PropertyType,
    #[builder(into)]
    pub description: String,
    items: Option<ItemProperty>,
}

#[derive(Builder, Serialize, Deserialize, Clone, Debug, Eq, PartialEq)]
pub struct ItemProperty {
    #[serde(rename = "type")]
    #[builder(into)]
    pub items_type: String,
}

/// Tool calls made by the assistant
#[derive(Serialize, Deserialize, Clone, Debug, Eq, PartialEq)]
pub struct ToolCall {
    pub function: ToolCallFunction,
    pub id: String,
    #[serde(rename = "type")]
    pub tool_call_type: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Eq, PartialEq)]
pub struct ToolCallFunction {
    /// Function arguments as JSON string
    pub arguments: String,
    /// Function name to call
    pub name: String,
}

#[derive(
    Serialize, Deserialize, Clone, Debug, EnumString, Display, IntoStaticStr, Eq, PartialEq, Default,
)]
#[strum(serialize_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum PropertyType {
    #[default]
    String,
    Number,
    Integer,
    Boolean,
    Array,
    Object,
    Null,
}

#[derive(Serialize, Deserialize, Builder, Clone, Debug, Eq, PartialEq)]
pub struct PropertyItems {
    #[serde(rename = "type")]
    pub items_type: String,
}
