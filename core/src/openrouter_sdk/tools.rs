use anyhow::Result;
use derive_builder::Builder;
use serde::{Deserialize, Serialize};
use serde_inline_default::serde_inline_default;
use std::collections::HashMap;
use derive_new::new;
use strum::IntoEnumIterator;
use crate::brave_sdk::shared::{Country, SearchLang};

#[derive(Serialize, Deserialize, Clone)]
#[serde(untagged)]
pub enum Tool {
	Function(FunctionTool),
	OpenRouter(OpenRouterTool)
}

#[derive(Clone, Serialize, Deserialize, new)]
pub struct OpenRouterTool {
	#[serde(rename = "type")]
	pub tool_type: String,
	pub parameters: HashMap<String, String>
}

#[derive(Serialize, Deserialize, Builder, Clone, new)]
pub struct FunctionTool {
	#[builder(setter(into))]
	pub name: String,
	#[builder(setter(into))]
	pub description: String,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub parameters: Option<ToolParameters>,
}

#[serde_inline_default]
#[derive(Serialize, Deserialize, Builder, Clone, new)]
pub struct ToolParameters {
	#[serde(rename = "type")]
	#[builder(default = String::from("object"))]
	pub tool_parameters_type: String,
	pub properties: HashMap<String, ParameterProperties>,
	pub required: Vec<String>
}

#[serde_inline_default]
#[derive(Serialize, Deserialize, Clone, Builder, new)]
pub struct ParameterProperties {
	#[serde(rename = "type")]
	pub property_type: PropertyType,
	pub description: String,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[builder(default = None)]
	pub items: Option<PropertyItems>,
}

#[derive(Serialize, Deserialize, Clone)]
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

#[derive(Serialize, Deserialize, Builder, Clone)]
pub struct PropertyItems {
	#[serde(rename = "type")]
	pub items_type: String,
}


/// Tool calls made by the assistant
#[serde_inline_default]
#[derive(Serialize, Deserialize, Builder, Clone)]
pub struct ToolCall {
	pub function: ToolCallFunction,
	pub id: String,
	#[serde(rename = "type")]
	#[builder(default = String::from("function"))]
	pub tool_call_type: String,
}

#[derive(Serialize, Deserialize, Builder, Clone)]
pub struct ToolCallFunction {
	/// Function arguments as JSON string
	pub arguments: String,
	/// Function name to call
	pub name: String,
}

#[serde_inline_default]
#[derive(Serialize, Deserialize, Debug)]
pub struct SearchToolArgs {
	pub query: String,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub country: Option<Country>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub search_lang: Option<SearchLang>,
}




