use crate::message::ContentPart::VideoUrl;
use crate::tool::ToolCall;
use bon::Builder;
use serde::{Deserialize, Serialize};
use strum::{
    AsRefStr,
    Display,
    EnumCount,
    EnumDiscriminants,
    EnumIs,
    EnumIter,
    EnumString,
    IntoStaticStr,
    VariantNames,
};

pub type OpenRouterMessage = Message;
pub type OpenRouterMessageContent = MessageContent;
pub type OpenRouterSystemMessage = SystemMessage;
pub type OpenRouterDeveloperMessage = DeveloperMessage;
pub type OpenRouterUserMessage = UserMessage;
pub type OpenRouterAssistantMessage = AssistantMessage;
pub type OpenRouterToolMessage = ToolMessage;
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SystemMessage {
    pub content: MessageContent,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DeveloperMessage {
    pub content: MessageContent,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UserMessage {
    pub content: MessageContent,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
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

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ToolMessage {
    pub content: MessageContent,
    pub tool_call_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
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
            content: MessageContent::new(msg.into(), None),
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
            content: MessageContent::new(msg.into(), None),
            tool_call_id: call_id.into(),
        });
        Self {
            tool_message,
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MessageContent {
    pub text: String,
    pub parts: Vec<ContentPart>,
}

impl MessageContent {
    pub fn new(text: impl Into<String>, content_part: Option<Vec<ContentPart>>) -> Self {
        let text = text.into();
        let parts = content_part.unwrap_or_default();
        Self { text, parts }
    }

    pub fn get_text(&self) -> &str {
        self.text.as_str()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, EnumDiscriminants)]
#[strum_discriminants(name(ContentKind))]
#[strum_discriminants(derive(
    Display,
    EnumString,
    AsRefStr,
    IntoStaticStr,
    EnumIter,
    EnumCount,
    VariantNames,
    EnumIs,
    Hash,
    Serialize,
    Deserialize
))]
pub enum ContentPart {
    Text {
        text: String,
        //cache_control: Option<CacheControl>,
    },
    ImageUrl {
        image_url: ImageUrlContent,
    },
    InputAudio {
        input_audio: AudioInputContent,
    },
    VideoUrl {
        video_url: VideoInputContent,
    },
    File {
        file: FileContent,
    },
}

impl ContentPart {
    pub fn image(url: impl Into<String>) -> Self {
        let image_url = ImageUrlContent::new(url, None);
        Self::ImageUrl { image_url }
    }

    pub fn video(url: impl Into<String>) -> Self {
        let video_url = VideoInputContent::new(url);
        VideoUrl { video_url }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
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

#[derive(
    Default,
    Serialize,
    Deserialize,
    Debug,
    Clone,
    PartialEq,
    Eq,
    Display,
    EnumString,
    AsRefStr,
    IntoStaticStr,
    EnumIs,
)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
pub enum ImageDetail {
    #[default]
    Auto,
    Low,
    High,
}

#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
pub struct AudioInputContent {
    pub data: String,
    pub format: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoInputContent {
    pub url: String,
}

impl VideoInputContent {
    fn new(url: impl Into<String>) -> Self {
        let url = url.into();
        Self { url }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
pub struct FileContent {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_data: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
}
