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

#[derive(Debug, Clone, Serialize, Deserialize, EnumDiscriminants)]
#[strum_discriminants(name(MessageRole))]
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
#[strum_discriminants(serde(rename_all = "lowercase"))]
#[strum_discriminants(strum(serialize_all = "lowercase"))]
#[serde(tag = "role", rename_all = "lowercase")]
pub enum Message {
    System {
        content: MessageContent,
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
    Developer {
        content: MessageContent,
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
    User {
        content: MessageContent,
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
    Assistant {
        #[serde(skip_serializing_if = "Option::is_none")]
        content: Option<MessageContent>,
        #[serde(skip_serializing_if = "Option::is_none")]
        tool_calls: Option<Vec<ToolCall>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        reasoning: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
    Tool {
        content: MessageContent,
        tool_call_id: String,
    },
}

impl Message {
    pub fn role(&self) -> MessageRole {
        self.into()
    }
    pub fn system(content: impl Into<MessageContent>) -> Self {
        Self::System {
            content: content.into(),
            name: None,
        }
    }
    pub fn user(content: impl Into<MessageContent>) -> Self {
        Self::User {
            content: content.into(),
            name: None,
        }
    }
    pub fn assistant(content: impl Into<MessageContent>) -> Self {
        Self::Assistant {
            content: Some(content.into()),
            tool_calls: None,
            reasoning: None,
            name: None,
        }
    }
    pub fn tool_result(call_id: impl Into<String>, content: impl Into<MessageContent>) -> Self {
        Self::Tool {
            content: content.into(),
            tool_call_id: call_id.into(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MessageContent {
    text: String,
    parts: Vec<ContentPart>,
}

impl MessageContent {
    pub fn new(text: impl Into<String>, parts: Vec<ContentPart>) -> Self {
        let text = text.into();
        Self { text, parts }
    }
}

impl From<&str> for MessageContent {
    fn from(s: &str) -> Self {
        Self::Text(s.to_owned())
    }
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
