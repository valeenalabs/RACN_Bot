use derive_new::new;
use serde::{Deserialize, Serialize};
use serde_inline_default::serde_inline_default;
use crate::openrouter_sdk::tools::ToolCalls;

#[derive(Serialize)]
#[serde(untagged)]
pub enum ChatMessage {
	User(UserMessage),
	Assistant(AssistantMessage),
	Tool(ToolMessage),
	System(SystemMessage),
}

#[serde_inline_default]
#[derive(new, Serialize)]
pub struct UserMessage {
	#[serde_inline_default(Role::User)]
	pub role: Role,
	pub content: Content,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub name: Option<String>,
}

// TODO: Audio, Images, Reasoning, ReasoningDetails
#[serde_inline_default]
#[derive(new, Serialize, Deserialize)]
pub struct AssistantMessage {
	#[serde_inline_default(Role::Assistant)]
	pub role: Role,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub content: Option<Content>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub name: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub refusal: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub reasoning: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub tool_calls: Option<Vec<ToolCalls>>
}

#[derive(new, Serialize)]
pub struct ToolMessage {
	pub role: Role,
	pub content: String,
	pub tool_call_id: String,
}

#[serde_inline_default]
#[derive(new, Serialize)]
pub struct SystemMessage {
	#[serde_inline_default(Role::System)]
	pub role: Role,
	pub content: String,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub name: Option<String>,
}

#[derive(Copy, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[derive(Debug, PartialEq)]
pub enum Role {
	Assistant,
	User,
	System,
	Tool,
}

#[derive(Serialize, Deserialize, PartialEq, Clone, Debug)]
#[serde(untagged)]
pub enum Content {
	Text(String),
	Parts(Vec<ContentPart>),
}

impl Content {
	pub fn text(&self) -> &str {
		match self {
			Content::Text(t) => t,
			_ => "",
		}
	}

	pub fn parts(self) -> Vec<ContentPart> {
		match self {
			Content::Parts(p) => p,
			_ => {
				let vec: Vec<ContentPart> = Vec::new();
				vec
			}
		}
	}
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ContentPart {
	Text { text: String },
	ImageUrl { image_url: ImageUrl },
	VideoUrl { video_url: VideoUrl },
}

#[derive(new, Serialize, Deserialize, PartialEq, Debug, Clone)]
pub struct ImageUrl {
	pub url: String,
	pub detail: Option<ImageDetail>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone)]
#[serde(rename_all = "lowercase")]
pub enum ImageDetail {
	Auto,
	Low,
	High,
}

#[derive(new, Serialize, Deserialize, PartialEq, Clone, Debug)]
pub struct VideoUrl {
	pub url: String,
}