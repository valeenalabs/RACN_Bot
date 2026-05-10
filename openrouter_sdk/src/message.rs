use crate::message::ContentPart::VideoUrl;
use crate::tool::ToolCall;
use bon::Builder;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Builder)]
#[builder(on(String, into))]
pub struct SystemMessage {
    #[builder(default = "system")]
    role: String,
    pub content: MessageContent,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl SystemMessage {
    pub fn into_message(self) -> Message {
        Message::System(self)
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Eq, PartialEq, Builder)]
#[builder(on(String, into))]
pub struct DeveloperMessage {
    #[builder(default = "developer")]
    role: String,
    pub content: MessageContent,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl DeveloperMessage {
    pub fn into_message(self) -> Message {
        Message::Developer(self)
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Eq, PartialEq, Builder)]
#[builder(on(String, into))]
pub struct UserMessage {
    #[builder(default = "user")]
    role: String,
    pub content: MessageContent,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl UserMessage {
    pub fn into_message(self) -> Message {
        Message::User(self)
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Eq, PartialEq, Builder)]
#[builder(on(String, into))]
pub struct AssistantMessage {
    #[builder(default = "assistant")]
    role: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<MessageContent>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ToolCall>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl AssistantMessage {
    pub fn into_message(self) -> Message {
        Message::Assistant(self)
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Eq, PartialEq, Builder)]
#[builder(on(String, into))]
pub struct ToolMessage {
    #[builder(default = "tool")]
    role: String,
    pub content: MessageContent,
    pub tool_call_id: String,
}

impl ToolMessage {
    pub fn into_message(self) -> Message {
        Message::Tool(self)
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Eq, PartialEq)]
#[serde(untagged)]
pub enum Message {
    System(SystemMessage),
    Developer(DeveloperMessage),
    User(UserMessage),
    Assistant(AssistantMessage),
    Tool(ToolMessage),
}

impl Message {
    pub fn system(msg: impl Into<String>) -> Self {
        let system_message = SystemMessage {
            role: "system".to_string(),
            content: MessageContent::from_text(msg.into()),
            name: None,
        };
        Self::System(system_message)
    }
    pub fn user(content: impl Into<MessageContent>, name: impl Into<Option<String>>) -> Self {
        let user_message = UserMessage {
            role: "user".to_string(),
            content: content.into(),
            name: name.into(),
        };
        Self::User(user_message)
    }
    pub fn assistant(
        content: impl Into<Option<String>>,
        tool_calls: Option<Vec<ToolCall>>,
        reasoning: impl Into<Option<String>>,
        name: impl Into<Option<String>>,
    ) -> Self {
        let message_content = content.into().map(MessageContent::from_text);

        let assistant_message = AssistantMessage {
            role: "assistant".to_string(),
            content: message_content,
            tool_calls,
            reasoning: reasoning.into(),
            name: name.into(),
        };

        Self::Assistant(assistant_message)
    }

    pub fn tool(msg: impl Into<String>, call_id: impl Into<String>) -> Self {
        let tool_message = ToolMessage {
            role: "tool".to_string(),
            content: MessageContent::from_text(msg.into()),
            tool_call_id: call_id.into(),
        };
        Self::Tool(tool_message)
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, Eq, PartialEq)]
#[serde(untagged)]
pub enum MessageContent {
    Text(String),
    Parts(Vec<ContentPart>),
}

impl From<String> for MessageContent {
    fn from(s: String) -> Self {
        Self::Text(s)
    }
}

impl From<Vec<ContentPart>> for MessageContent {
    fn from(p: Vec<ContentPart>) -> Self {
        Self::Parts(p)
    }
}

impl Default for MessageContent {
    fn default() -> Self {
        Self::Text("".to_string())
    }
}

impl MessageContent {
    pub fn get_text(&self) -> &str {
        match self {
            Self::Text(s) => s.as_str(),
            Self::Parts(parts) => parts
                .iter()
                .find_map(|p| match p {
                    ContentPart::Text { text } => Some(text.as_str()),
                    _ => None,
                })
                .unwrap_or(""),
        }
    }

    pub fn from_text(text: impl Into<String>) -> Self {
        Self::Text(text.into())
    }

    pub fn from_parts(parts: Vec<ContentPart>) -> Self {
        Self::Parts(parts)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type")]
pub enum ContentPart {
    #[serde(rename = "text")]
    Text {
        text: String,
        //cache_control: Option<CacheControl>,
    },
    #[serde(rename = "image_url")]
    ImageUrl { image_url: ImageUrlContent },
    #[serde(rename = "input_audio")]
    InputAudio { input_audio: AudioInputContent },
    #[serde(rename = "video_url")]
    VideoUrl { video_url: VideoInputContent },
    #[serde(rename = "file")]
    File { file: FileContent },
}

impl ContentPart {
    pub fn from_text(text: impl Into<String>) -> Self {
        let text = text.into();
        Self::Text { text }
    }
    pub fn from_image(url: impl Into<String>) -> Self {
        let image_url = ImageUrlContent::new(url, None);
        Self::ImageUrl { image_url }
    }

    pub fn from_video(url: impl Into<String>) -> Self {
        let video_url = VideoInputContent::new(url);
        VideoUrl { video_url }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Builder, Eq, PartialEq)]
pub struct ImageUrlContent {
    pub url: String,
    pub detail: ImageDetail,
}

impl ImageUrlContent {
    fn new(url: impl Into<String>, detail: Option<ImageDetail>) -> Self {
        let url = url.into();
        let detail = detail.unwrap_or_default();

        Self { url, detail }
    }
}

#[derive(Eq, PartialEq, Default, Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "lowercase")]
pub enum ImageDetail {
    #[default]
    Auto,
    Low,
    High,
}

#[derive(Debug, Clone, Serialize, Deserialize, Builder, Eq, PartialEq)]
pub struct AudioInputContent {
    pub data: String,
    pub format: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Eq, PartialEq)]
pub struct VideoInputContent {
    pub url: String,
}

impl VideoInputContent {
    fn new(url: impl Into<String>) -> Self {
        let url = url.into();
        Self { url }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Builder, Eq, PartialEq)]
pub struct FileContent {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_data: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_test::{Token, assert_ser_tokens, assert_tokens};

    // MessageContent

    #[test]
    fn message_content_text() {
        let content = MessageContent::Text("hello".to_string());
        assert_tokens(&content, &[Token::Str("hello")]);
    }

    #[test]
    fn message_content_parts_empty() {
        let content = MessageContent::Parts(vec![]);
        assert_tokens(&content, &[Token::Seq { len: Some(0) }, Token::SeqEnd]);
    }

    #[test]
    fn message_content_parts_with_item() {
        let content = MessageContent::Parts(vec![ContentPart::Text {
            text: "hello".to_string(),
        }]);
        assert_tokens(
            &content,
            &[
                Token::Seq { len: Some(1) },
                Token::Struct {
                    name: "ContentPart",
                    len: 2,
                },
                Token::Str("type"),
                Token::Str("text"),
                Token::Str("text"),
                Token::Str("hello"),
                Token::StructEnd,
                Token::SeqEnd,
            ],
        );
    }

    #[test]
    fn get_text_from_text_variant() {
        let content = MessageContent::from_text("hello");
        assert_eq!(content.get_text(), "hello");
    }

    #[test]
    fn get_text_from_parts_with_text() {
        let content = MessageContent::from_parts(vec![
            ContentPart::from_image("https://example.com/img.png"),
            ContentPart::from_text("describe this"),
        ]);
        assert_eq!(content.get_text(), "describe this");
    }

    #[test]
    fn get_text_from_parts_no_text() {
        let content = MessageContent::from_parts(vec![ContentPart::from_image(
            "https://example.com/img.png",
        )]);
        assert_eq!(content.get_text(), "");
    }

    // ContentPart

    #[test]
    fn content_part_text() {
        let part = ContentPart::Text {
            text: "hi".to_string(),
        };
        assert_tokens(
            &part,
            &[
                Token::Struct {
                    name: "ContentPart",
                    len: 2,
                },
                Token::Str("type"),
                Token::Str("text"),
                Token::Str("text"),
                Token::Str("hi"),
                Token::StructEnd,
            ],
        );
    }

    #[test]
    fn content_part_image_url() {
        let part = ContentPart::from_image("https://example.com/img.png");
        assert_tokens(
            &part,
            &[
                Token::Struct {
                    name: "ContentPart",
                    len: 2,
                },
                Token::Str("type"),
                Token::Str("image_url"),
                Token::Str("image_url"),
                Token::Struct {
                    name: "ImageUrlContent",
                    len: 2,
                },
                Token::Str("url"),
                Token::Str("https://example.com/img.png"),
                Token::Str("detail"),
                Token::UnitVariant {
                    name: "ImageDetail",
                    variant: "auto",
                },
                Token::StructEnd,
                Token::StructEnd,
            ],
        );
    }

    #[test]
    fn content_part_video_url() {
        let part = ContentPart::from_video("https://example.com/vid.mp4");
        assert_tokens(
            &part,
            &[
                Token::Struct {
                    name: "ContentPart",
                    len: 2,
                },
                Token::Str("type"),
                Token::Str("video_url"),
                Token::Str("video_url"),
                Token::Struct {
                    name: "VideoInputContent",
                    len: 1,
                },
                Token::Str("url"),
                Token::Str("https://example.com/vid.mp4"),
                Token::StructEnd,
                Token::StructEnd,
            ],
        );
    }

    // ImageDetail

    #[test]
    fn image_detail_lowercase() {
        assert_tokens(
            &ImageDetail::Auto,
            &[Token::UnitVariant {
                name: "ImageDetail",
                variant: "auto",
            }],
        );
        assert_tokens(
            &ImageDetail::Low,
            &[Token::UnitVariant {
                name: "ImageDetail",
                variant: "low",
            }],
        );
        assert_tokens(
            &ImageDetail::High,
            &[Token::UnitVariant {
                name: "ImageDetail",
                variant: "high",
            }],
        );
    }

    // SystemMessage

    #[test]
    fn system_message_no_name() {
        let msg = SystemMessage {
            role: "system".to_string(),
            content: MessageContent::from_text("be helpful"),
            name: None,
        };
        assert_tokens(
            &msg,
            &[
                Token::Struct {
                    name: "SystemMessage",
                    len: 1,
                },
                Token::Str("content"),
                Token::Str("be helpful"),
                Token::StructEnd,
            ],
        );
    }

    #[test]
    fn system_message_with_name() {
        let msg = SystemMessage {
            role: "system".to_string(),
            content: MessageContent::from_text("be helpful"),
            name: Some("sys".to_string()),
        };
        assert_tokens(
            &msg,
            &[
                Token::Struct {
                    name: "SystemMessage",
                    len: 2,
                },
                Token::Str("content"),
                Token::Str("be helpful"),
                Token::Str("name"),
                Token::Some,
                Token::Str("sys"),
                Token::StructEnd,
            ],
        );
    }

    // UserMessage

    #[test]
    fn user_message_no_name() {
        let msg = UserMessage {
            role: "user".to_string(),
            content: MessageContent::from_text("hello!"),
            name: None,
        };
        assert_tokens(
            &msg,
            &[
                Token::Struct {
                    name: "UserMessage",
                    len: 1,
                },
                Token::Str("content"),
                Token::Str("hello!"),
                Token::StructEnd,
            ],
        );
    }

    // DeveloperMessage

    #[test]
    fn developer_message_no_name() {
        let msg = DeveloperMessage {
            role: "developer".to_string(),
            content: MessageContent::from_text("dev instructions"),
            name: None,
        };
        assert_tokens(
            &msg,
            &[
                Token::Struct {
                    name: "DeveloperMessage",
                    len: 1,
                },
                Token::Str("content"),
                Token::Str("dev instructions"),
                Token::StructEnd,
            ],
        );
    }

    // AssistantMessage

    #[test]
    fn assistant_message_all_none() {
        let msg = AssistantMessage::builder().build();
        // All fields None means nothing serializes — empty struct
        let json = serde_json::to_value(&msg).unwrap();
        assert_eq!(json, serde_json::json!({}));
    }

    #[test]
    fn assistant_message_content_only() {
        let msg = AssistantMessage {
            role: "assistant".to_string(),
            content: Some(MessageContent::from_text("here is my answer")),
            tool_calls: None,
            reasoning: None,
            name: None,
        };
        assert_tokens(
            &msg,
            &[
                Token::Struct {
                    name: "AssistantMessage",
                    len: 1,
                },
                Token::Str("content"),
                Token::Some,
                Token::Str("here is my answer"),
                Token::StructEnd,
            ],
        );
    }

    // ToolMessage

    #[test]
    fn tool_message_roundtrip() {
        let msg = ToolMessage {
            role: "tool".to_string(),
            content: MessageContent::from_text("result"),
            tool_call_id: "call_abc123".to_string(),
        };
        assert_tokens(
            &msg,
            &[
                Token::Struct {
                    name: "ToolMessage",
                    len: 2,
                },
                Token::Str("content"),
                Token::Str("result"),
                Token::Str("tool_call_id"),
                Token::Str("call_abc123"),
                Token::StructEnd,
            ],
        );
    }

    // Message — untagged enum so variants serialize transparently

    #[test]
    fn message_system_serializes_flat() {
        let msg = Message::system("be helpful");
        assert_tokens(
            &msg,
            &[
                Token::Struct {
                    name: "SystemMessage",
                    len: 1,
                },
                Token::Str("content"),
                Token::Str("be helpful"),
                Token::StructEnd,
            ],
        );
    }

    #[test]
    fn message_user_serializes_flat() {
        let msg = Message::user(MessageContent::from_text("hi"), None);
        assert_ser_tokens(
            &msg,
            &[
                Token::Struct {
                    name: "UserMessage",
                    len: 1,
                },
                Token::Str("content"),
                Token::Str("hi"),
                Token::StructEnd,
            ],
        );
    }

    #[test]
    fn message_tool_serializes_flat() {
        let msg = Message::tool("tool result", "call_xyz");
        assert_ser_tokens(
            &msg,
            &[
                Token::Struct {
                    name: "ToolMessage",
                    len: 2,
                },
                Token::Str("content"),
                Token::Str("tool result"),
                Token::Str("tool_call_id"),
                Token::Str("call_xyz"),
                Token::StructEnd,
            ],
        );
    }

    #[test]
    fn message_assistant_serializes_flat() {
        let msg = Message::assistant("my answer".to_string(), None, None, None);
        assert_tokens(
            &msg,
            &[
                Token::Struct {
                    name: "AssistantMessage",
                    len: 1,
                },
                Token::Str("content"),
                Token::Some,
                Token::Str("my answer"),
                Token::StructEnd,
            ],
        );
    }

    #[test]
    fn assistant_message_deserialize_from_api() {
        let json = serde_json::json!({
            "content": "here is my answer",
            "reasoning": "I thought about it"
        });
        let msg: AssistantMessage = serde_json::from_value(json).unwrap();
        assert_eq!(
            msg.content,
            Some(MessageContent::from_text("here is my answer"))
        );
        assert_eq!(msg.reasoning, Some("I thought about it".to_string()));
        assert_eq!(msg.tool_calls, None);
    }

    #[test]
    fn assistant_message_deserialize_tool_calls() {
        let json = serde_json::json!({
            "tool_calls": [{
                "id": "call_abc",
                "type": "function",
                "function": {
                    "name": "my_tool",
                    "arguments": "{\"key\": \"value\"}"
                }
            }]
        });
        let msg: AssistantMessage = serde_json::from_value(json).unwrap();
        assert!(msg.tool_calls.is_some());
        let calls = msg.tool_calls.unwrap();
        assert_eq!(calls[0].id, "call_abc");
        assert_eq!(calls[0].function.name, "my_tool");
    }
}
