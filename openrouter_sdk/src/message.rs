use crate::message::ContentPart::VideoUrl;
use crate::tool::ToolCall;
use bon::Builder;
use serde::{Deserialize, Serialize};

pub type OpenRouterMessage = Message;
pub type OpenRouterMessageContent = MessageContent;
pub type OpenRouterSystemMessage = SystemMessage;
pub type OpenRouterDeveloperMessage = DeveloperMessage;
pub type OpenRouterUserMessage = UserMessage;
pub type OpenRouterAssistantMessage = AssistantMessage;
pub type OpenRouterToolMessage = ToolMessage;
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct SystemMessage {
    pub content: MessageContent,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Eq, PartialEq)]
pub struct DeveloperMessage {
    pub content: MessageContent,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Eq, PartialEq)]
pub struct UserMessage {
    pub content: MessageContent,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Eq, PartialEq)]
pub struct AssistantMessage {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<MessageContent>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ToolCall>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Eq, PartialEq)]
pub struct ToolMessage {
    pub content: MessageContent,
    pub tool_call_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, Eq, PartialEq)]
pub struct Message {
    #[serde(skip_serializing_if = "Option::is_none", flatten)]
    system_message: Option<SystemMessage>,
    #[serde(skip_serializing_if = "Option::is_none", flatten)]
    developer_message: Option<DeveloperMessage>,
    #[serde(skip_serializing_if = "Option::is_none", flatten)]
    user_message: Option<UserMessage>,
    #[serde(skip_serializing_if = "Option::is_none", flatten)]
    assistant_message: Option<AssistantMessage>,
    #[serde(skip_serializing_if = "Option::is_none", flatten)]
    tool_message: Option<ToolMessage>,
}

impl From<Option<SystemMessage>> for Message {
    fn from(system_message: Option<SystemMessage>) -> Self {
        Self {
            system_message,
            ..Self::default()
        }
    }
}

impl From<Option<DeveloperMessage>> for Message {
    fn from(developer_message: Option<DeveloperMessage>) -> Self {
        Self {
            developer_message,
            ..Self::default()
        }
    }
}

impl From<Option<UserMessage>> for Message {
    fn from(user_message: Option<UserMessage>) -> Self {
        Self {
            user_message,
            ..Self::default()
        }
    }
}

impl From<Option<AssistantMessage>> for Message {
    fn from(assistant_message: Option<AssistantMessage>) -> Self {
        Self {
            assistant_message,
            ..Self::default()
        }
    }
}

impl From<Option<ToolMessage>> for Message {
    fn from(tool_message: Option<ToolMessage>) -> Self {
        Self {
            tool_message,
            ..Self::default()
        }
    }
}

impl From<SystemMessage> for Message {
    fn from(system_message: SystemMessage) -> Self {
        let system_message = Option::from(system_message);
        Self {
            system_message,
            ..Self::default()
        }
    }
}

impl From<DeveloperMessage> for Message {
    fn from(developer_message: DeveloperMessage) -> Self {
        let developer_message = Option::from(developer_message);
        Self {
            developer_message,
            ..Self::default()
        }
    }
}

impl From<UserMessage> for Message {
    fn from(user_message: UserMessage) -> Self {
        let user_message = Option::from(user_message);
        Self {
            user_message,
            ..Self::default()
        }
    }
}

impl From<AssistantMessage> for Message {
    fn from(assistant_message: AssistantMessage) -> Self {
        let assistant_message = Option::from(assistant_message);
        Self {
            assistant_message,
            ..Self::default()
        }
    }
}

impl From<ToolMessage> for Message {
    fn from(tool_message: ToolMessage) -> Self {
        let tool_message = Option::from(tool_message);
        Self {
            tool_message,
            ..Self::default()
        }
    }
}

impl Message {
    pub fn system(msg: impl Into<String>) -> Self {
        let system_message = Some(SystemMessage {
            content: MessageContent::from_text(msg.into()),
            name: None,
        });
        Self {
            system_message,
            ..Self::default()
        }
    }
    pub fn user(content: impl Into<MessageContent>, name: impl Into<Option<String>>) -> Self {
        let user_message = Some(UserMessage {
            content: content.into(),
            name: name.into(),
        });
        Self {
            user_message,
            ..Self::default()
        }
    }
    pub fn assistant(
        content: impl Into<MessageContent>,
        tool_calls: Option<Vec<ToolCall>>,
        reasoning: impl Into<Option<String>>,
        name: impl Into<Option<String>>,
    ) -> Self {
        let assistant_message = Some(AssistantMessage {
            content: Some(content.into()),
            tool_calls,
            reasoning: reasoning.into(),
            name: name.into(),
        });

        Self {
            assistant_message,
            ..Self::default()
        }
    }

    pub fn tool(msg: impl Into<String>, call_id: impl Into<String>) -> Self {
        let tool_message = Some(ToolMessage {
            content: MessageContent::from_text(msg.into()),
            tool_call_id: call_id.into(),
        });
        Self {
            tool_message,
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, Eq, PartialEq)]
#[serde(untagged)]
pub enum MessageContent {
    Text(String),
    Parts(Vec<ContentPart>),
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
    use serde_test::{Token, assert_tokens};

    // MessageContent

    #[test]
    fn message_content_text() {
        let content = MessageContent::Text("hello".to_string());
        assert_tokens(&content, &[Token::Str("hello")]);
    }

    #[test]
    fn message_content_parts() {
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
    fn assistant_message_content_only() {
        let msg = AssistantMessage {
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

    // Message constructors — serde_json for these since Message uses #[serde(flatten)]

    #[test]
    fn message_system_constructor() {
        let msg = Message::system("be helpful");
        let json = serde_json::to_value(&msg).unwrap();
        assert_eq!(json["content"], "be helpful");
    }

    #[test]
    fn message_user_constructor() {
        let msg = Message::user(MessageContent::from_text("hi"), None);
        let json = serde_json::to_value(&msg).unwrap();
        assert_eq!(json["content"], "hi");
    }

    #[test]
    fn message_tool_constructor() {
        let msg = Message::tool("tool result", "call_xyz");
        let json = serde_json::to_value(&msg).unwrap();
        assert_eq!(json["content"], "tool result");
        assert_eq!(json["tool_call_id"], "call_xyz");
    }
}
