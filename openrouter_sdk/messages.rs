use crate::openrouter_sdk::tools::ToolCall;
use derive_builder::Builder;
use derive_new::new;
use serde::{Deserialize, Serialize, Serializer};

#[derive(Serialize, Clone)]
#[serde(untagged)]
pub enum ChatMessage {
    User(UserMessage),
    Assistant(AssistantMessage),
    Tool(ToolMessage),
    System(SystemMessage),
}

#[derive(Builder, Serialize, Clone)]
pub struct UserMessage {
    #[builder(default = "Role::User")]
    pub role: Role,
    pub content: Content,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(setter(into, strip_option), default = "None")]
    pub name: Option<String>,
}

// TODO: Audio, Images, Reasoning, ReasoningDetails
#[derive(Builder, Serialize, Deserialize, Clone)]
pub struct AssistantMessage {
    #[builder(default = "Role::Assistant")]
    pub role: Role,
    #[builder(setter(into, strip_option), default = None)]
    pub content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(setter(into, strip_option), default = None)]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(default = None)]
    pub refusal: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(default = None)]
    pub reasoning: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(setter(strip_option), default = "None")]
    pub tool_calls: Option<Vec<ToolCall>>,
}

pub struct AssistantMessageContent {}

#[derive(Builder, Serialize, Clone)]
pub struct ToolMessage {
    #[builder(default = Role::Tool)]
    pub role: Role,
    pub content: String,
    pub tool_call_id: String,
}

#[derive(Builder, Serialize, Clone)]
pub struct SystemMessage {
    #[builder(default = Role::System)]
    pub role: Role,
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(default = None)]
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

#[derive(new, Deserialize, PartialEq, Clone, Debug)]
pub struct Content {
    text: String,
    parts: Vec<ContentPart>,
}

impl Serialize for Content {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        if self.parts.is_empty() {
            s.serialize_str(&self.text)
        } else {
            let mut parts = vec![ContentPart::text(self.text.clone())];
            parts.extend(self.parts.clone());
            parts.serialize(s)
        }
    }
}

#[derive(Builder, Serialize, Deserialize, PartialEq, Debug, Clone)]
pub struct ContentPart {
    #[builder(setter(strip_option, into), default = None)]
    pub text: Option<String>,
    #[builder(setter(strip_option, into), default = None)]
    pub image_url: Option<ImageUrl>,
    #[builder(setter(strip_option, into), default = None)]
    pub video_url: Option<VideoUrl>,
}

impl ContentPart {
    pub fn text(text: String) -> Self {
        ContentPartBuilder::default().text(text).build().unwrap()
    }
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
