use bon::{Builder, bon};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use strum::{Display, EnumString, IntoStaticStr};

#[derive(Serialize, Deserialize, Clone, Debug, Eq, PartialEq)]
#[serde(untagged)]
pub enum Tool {
    Function(FunctionTool),
    OpenRouter(OpenRouterTool),
}

#[derive(Serialize, Deserialize, Clone, Debug, Builder, Eq, PartialEq)]
#[builder(on(String, into))]
pub struct OpenRouterTool {
    #[serde(rename = "type")]
    pub tool_type: String,
    pub parameters: HashMap<String, String>,
}

#[derive(Builder, Serialize, Deserialize, Debug, Clone, Eq, PartialEq)]
#[builder(on(String, into))]
pub struct FunctionTool {
    pub name: String,
    pub description: String,
    pub required: Vec<String>,
    #[builder(setters(vis = ""))]
    pub properties: HashMap<String, ParameterProperty>,
}

#[bon]
impl FunctionTool {
    #[builder]
    fn property(
        mut self,
        name: impl Into<String>,
        description: impl Into<String>,
        property_type: PropertyType,
    ) -> Self {
        let parameter_property = ParameterProperty::builder()
            .property_type(property_type)
            .description(description)
            .build();
        self.properties.insert(name.into(), parameter_property);
        self
    }
}

#[derive(Builder, Serialize, Deserialize, Debug, Clone, Eq, PartialEq)]
#[builder(on(String, into))]
pub struct ParameterProperty {
    #[serde(rename = "type")]
    pub property_type: PropertyType,
    pub description: String,
    pub items: Option<ItemProperty>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Eq, PartialEq)]
pub struct ItemProperty {
    #[serde(rename = "type")]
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
    Serialize, Deserialize, Clone, Debug, EnumString, Display, IntoStaticStr, Eq, PartialEq,
)]
#[strum(serialize_all = "lowercase")]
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

#[derive(Serialize, Deserialize, Builder, Clone, Debug, Eq, PartialEq)]
pub struct PropertyItems {
    #[serde(rename = "type")]
    pub items_type: String,
}
