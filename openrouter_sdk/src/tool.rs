use bon::Builder;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use strum::{
    AsRefStr,
    Display,
    EnumCount,
    EnumDiscriminants,
    EnumIs,
    EnumIter,
    EnumString,
    IntoStaticStr,
    VariantNames,
};
#[derive(Serialize, Deserialize, Clone)]
#[serde(untagged)]
pub enum Tool {
    FunctionTool(FunctionTool),
    OpenRouter {
        tool_type: String,
        parameters: HashMap<String, String>,
    },
}

#[derive(Clone, Debug, Builder, Serialize, Deserialize)]
#[builder(on(String, into))]
pub struct FunctionTool {
    pub name: String,
    pub description: String,
    pub parameters: ToolParameters,
}

#[derive(Serialize, Deserialize, Builder, Clone, Debug)]
pub struct ToolParameters {
    #[serde(rename = "type")]
    #[builder(default = String::from("object"))]
    pub tool_parameters_type: String,
    pub properties: HashMap<String, ParameterProperties>,
    pub required: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Builder, Debug)]
pub struct ParameterProperties {
    #[serde(rename = "type")]
    pub property_type: PropertyType,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<PropertyItems>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, EnumDiscriminants)]
#[strum_discriminants(derive(
    Display,
    EnumString,
    AsRefStr,
    IntoStaticStr,
    EnumIter,
    EnumCount,
    VariantNames,
    EnumIs,
    Hash,
    Serialize,
    Deserialize
))]
#[strum_discriminants(serde(rename_all = "lowercase"))]
#[strum_discriminants(strum(serialize_all = "lowercase"))]
pub enum ToolChoice {
    Any,
    #[default]
    Auto,
    Tool(String),
    None,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "lowercase")]
pub enum PropertyType {
    String,
    Number,
    Integer,
    Boolean,
    Array,
    Object,
    Null,
}

#[derive(Serialize, Deserialize, Builder, Clone, Debug)]
pub struct PropertyItems {
    #[serde(rename = "type")]
    pub items_type: String,
}

/// Tool calls made by the assistant
#[derive(Serialize, Deserialize, Builder, Clone, Debug)]
pub struct ToolCall {
    pub function: ToolCallFunction,
    pub id: String,
    #[serde(rename = "type")]
    #[builder(default = String::from("function"))]
    pub tool_call_type: String,
}

#[derive(Serialize, Deserialize, Builder, Clone, Debug)]
pub struct ToolCallFunction {
    /// Function arguments as JSON string
    pub arguments: String,
    /// Function name to call
    pub name: String,
}
