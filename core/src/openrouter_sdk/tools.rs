use anyhow::Result;
use derive_builder::Builder;
use serde::{Deserialize, Serialize};
use serde_inline_default::serde_inline_default;
use std::collections::HashMap;
use strum::IntoEnumIterator;
use crate::brave_sdk::search::{Country, SearchLang};

#[derive(Serialize, Deserialize, Builder, Clone)]
pub struct Tool {
	#[serde(rename = "type")]
	#[builder(default = "function".to_string())]
	pub tool_type: String,
	pub function: ToolFunction,
}

#[derive(Serialize, Deserialize, Builder, Clone)]
pub struct ToolFunction {
	pub name: String,
	pub description: String,
	pub parameters: ToolParameters,
}

#[serde_inline_default]
#[derive(Serialize, Deserialize, Builder, Clone)]
pub struct ToolParameters {
	#[serde(rename = "type")]
	#[builder(default = String::from("object"))]
	pub tool_parameters_type: String,
	pub properties: HashMap<String, ParameterProperties>,
	pub required: Vec<String>
}

#[serde_inline_default]
#[derive(Serialize, Deserialize, Clone, Builder)]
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

impl Default for SearchToolArgs {
	fn default() -> Self {
        Self {
	        query: String::new(),
	        country: None,
	        search_lang: None,
        }
    }
}

pub fn get_search_tool() -> Result<Tool> {
	let tool_parameters = ToolParametersBuilder::default()
		.properties(search_tool_parameters_properties()?)
		.required(vec!["query".to_string()])
		.build()?;
	let tool_function = ToolFunctionBuilder::default()
		.name(String::from("web_search"))
		.description(String::from("Make a web search"))
		.parameters(tool_parameters)
		.build()?;

	Ok(ToolBuilder::default()
		.function(tool_function)
		.build()?)
}

pub fn search_tool_parameters_properties() -> Result<HashMap<String, ParameterProperties>> {
	let mut properties: HashMap<String, ParameterProperties> = HashMap::new();
	properties.insert("query".to_string(), query_property()?);
	properties.insert("country".to_string(), country_property()?);
	properties.insert("search_lang".to_string(), search_lang_property()?);

	Ok(properties)

}

fn search_lang_property() -> Result<ParameterProperties> {
	let lang: Vec<String> = SearchLang::iter()
		.map(|c| c.to_string().to_lowercase())
		.collect::<Vec<String>>();

	Ok(ParameterPropertiesBuilder::default()
		.property_type(PropertyType::String)
		.description(format!("The 2 or more character language code for which the search results \
		are provided. Available options: {}", lang.join(",")))
		   .build()?)

}

fn country_property() -> Result<ParameterProperties> {
	let countries: Vec<String> = Country::iter()
		.map(|c| c.to_string())
		.collect::<Vec<String>>();

	Ok(
		ParameterPropertiesBuilder::default()
		.property_type(PropertyType::String)
		.description(format!("The 2 character country code where the search results come from. \
		Must be in uppercase. \
		Available options: {}", countries.join(", ").to_uppercase()))
		.build()?)
}

fn query_property() -> Result<ParameterProperties> {
	Ok(ParameterPropertiesBuilder::default()
		.property_type(PropertyType::String)
		.description(String::from("The search query term. Maximum of 400 characters and 50 words \
		in the query."))
		.build()?)
}
