use derive_new::new;
use serde::{Deserialize, Serialize};
use serde_inline_default::serde_inline_default;

#[derive(Serialize)]
#[serde(untagged)]
pub enum ChatMessage {
	User(UserMessage),
	Assistant(AssistantMessage),
	Tool(ToolMessage),
	System(SystemMessage)
}

#[derive(new, Serialize)]
pub struct UserMessage {
    pub role: Role,
    pub content: Content,
	#[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[serde_inline_default]
#[derive(new, Serialize, Deserialize)]
pub struct AssistantMessage {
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
}

#[derive(new, Serialize)]
pub struct ToolMessage {
    pub role: Role,
    pub content: String,
    pub tool_call_id: String,
}

#[derive(new, Serialize)]
pub struct SystemMessage {
    pub role: Role,
    pub content: String,
	#[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}



#[derive(Copy, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Assistant,
    User,
    System,
    Tool,
}

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
pub enum Content {
    Text(String),
    Parts(Vec<ContentPart>),
}

impl Content {
	pub fn text(&self) -> &str {
		match self {
			Content::Text(t) => t,
			_ => ""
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

#[derive(Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ContentPart {
    Text { text: String },
    ImageUrl { image_url: ImageUrl },
    VideoUrl { video_url: VideoUrl },
}

#[derive(Serialize, Deserialize)]
pub struct ImageUrl {
    pub url: String,
    pub detail: Option<ImageDetail>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ImageDetail {
    Auto,
    Low,
    High,
}

#[derive(Serialize, Deserialize)]
pub struct VideoUrl {
    pub url: String,
}
