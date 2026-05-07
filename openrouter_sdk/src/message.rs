#[derive(Debug, Clone, Serialize, Deserialize, EnumDiscriminants)]
pub enum ContentPart {
    Text {
        text: String,
        cache_control: Option<CacheControl>,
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
