use derive_builder::Builder;
use serde::{Deserialize, Serialize};
use crate::brave_sdk::shared::{Country, Freshness, SearchLang};

#[derive(Debug, Serialize, Builder, Clone)]
pub struct LLMContextRequestBody {
	#[serde(rename = "q")]
	pub query: String,
	#[builder(default = Country::ALL)]
	pub country: Country,
	#[builder(default = SearchLang::EN)]
	pub search_lang: SearchLang,
	#[builder(default = 20)]
	pub count: i32,
	#[builder(default = false)]
	pub spellcheck: bool,
	#[builder(default = 5)]
	pub maximum_number_of_urls: i32,
	#[builder(default = 8192)]
	pub maximum_number_of_tokens: i32,
	#[builder(default = 50)]
	pub maximum_number_of_snippets: i32,
	#[builder(default = ContextThresholdMode::Balanced)]
	pub context_threshold_mode: ContextThresholdMode,
	#[builder(default = 4196)]
	pub maximum_number_of_tokens_per_url: i32,
	#[builder(default = 50)]
	pub maximum_number_of_snippets_per_url: i32,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[builder(default = None)]
	pub goggles: Option<Vec<String>>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[builder(default = None)]
	pub freshness: Option<Freshness>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[builder(default = None)]
	pub enable_local: Option<bool>,
	#[builder(default = false)]
	pub enable_source_metadata: bool,
}

#[derive(Serialize, Debug, Clone)]
pub enum ContextThresholdMode {
	Disabled,
	Strict,
	Lenient,
	Balanced
}

#[derive(Deserialize, Builder, Debug, Clone)]
pub struct LLMContextResponseSources {
	pub sources: String
}

#[derive(Deserialize, Builder, Debug, Clone)]
pub struct LLMContextGroundingResponse {
	pub generic: LLMContextGroundingGeneric,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[builder(setter(strip_option), default = None)]
	pub poi: Option<LLMContextGroundingPOI>,
	pub map: LLMContextGroundingMap,
}


#[derive(Debug, Builder, Deserialize, Clone)]
pub struct LLMContextGroundingGeneric {
	pub url: String,
	pub title: String,
	pub snippets: Vec<String>,
}

#[derive(Debug, Builder, Deserialize, Clone)]
pub struct LLMContextGroundingPOI {
	#[serde(skip_serializing_if = "Option::is_none")]
	#[builder(setter(strip_option), default = None)]
	pub name: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[builder(default = None)]
	pub url: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[builder(default = None)]
	pub title: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[builder(default = None)]
	pub snippets: Option<Vec<String>>
}


#[derive(Debug, Builder, Deserialize, Clone)]
pub struct LLMContextGroundingMap {
	#[serde(skip_serializing_if = "Option::is_none")]
	#[builder(default = None)]
	pub name: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[builder(default = None)]
	pub url: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[builder(default = None)]
	pub title: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[builder(default = None)]
	pub snippets: Option<String>,
}