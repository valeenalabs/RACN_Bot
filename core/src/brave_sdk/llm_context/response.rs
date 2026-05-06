use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum BraveContextResult {
	Success(LLMContextResponse),
	Error(ErrorResponse)
}

#[derive(Debug, Deserialize)]
pub struct LLMContextResponse {
	pub grounding: Option<Grounding>,
	pub sources: Option<HashMap<String, serde_json::Value>>
}
pub type POIItem = GroundingItem;
pub type MapItem = GroundingItem;
#[derive(Debug, Deserialize)]
pub struct Grounding {
	pub generic: Option<Vec<GroundingItem>>,
	pub poi: Option<POIItem>,
	pub map: Option<Vec<MapItem>>
}

#[derive(Debug, Deserialize)]
pub struct GroundingItem {
	pub url: Option<String>,
	pub title: Option<String>,
	pub name: Option<String>,
	pub snippets: Option<Vec<String>>
}

#[derive(Debug, Deserialize)]
pub struct ErrorResponse {
	#[serde(rename = "type")]
	pub error_type: Option<String>,
	pub error: BraveAPIError,
	pub time: Option<i64>
}

#[derive(Debug, Deserialize)]
pub struct BraveAPIError {
	pub id: String,
	pub status: u16,
	pub detail: Option<String>,
	pub meta: Option<serde_json::Value>,
	pub code: String
}

