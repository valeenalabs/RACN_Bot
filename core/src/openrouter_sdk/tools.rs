use serde::{Deserialize, Serialize};

/// Tool calls made by the assistant
#[derive(Serialize, Deserialize)]
pub struct ToolCalls {
	function: ToolCallFunction,
	id: String,
	#[serde(rename = "type")]
	tool_call_type: ToolCallType
}

#[derive(Serialize, Deserialize)]
pub struct ToolCallFunction {
	/// Function arguments as JSON string
	pub arguments: String,
	/// Function name to call
	pub name: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ToolCallType {
	Function
}