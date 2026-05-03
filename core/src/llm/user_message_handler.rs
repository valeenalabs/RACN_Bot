use crate::openrouter_sdk::messages::{
	AssistantMessage, AssistantMessageBuilder, Content, ContentPart,
	ContentPartBuilder, ImageDetail, ImageUrl, SystemMessage, SystemMessageBuilder, ToolMessage,
	ToolMessageBuilder, UserMessage, UserMessageBuilder, VideoUrl,
};
use crate::openrouter_sdk::tools::ToolCall;
use anyhow::Result;
use regex::Regex;
use twilight_model::channel::Message;

pub fn create_user_message(message: Message) -> Result<UserMessage> {
    Ok(UserMessageBuilder::default()
        .content(Content::new(
            message.content.clone(),
            collect_attachments(message.clone()),
        ))
        .build()?)
}


fn collect_attachments(message: Message) -> Vec<ContentPart> {
    let mut content_part_vec: Vec<ContentPart> = Vec::new();
    if message.attachments.is_empty() {
        return content_part_vec;
    }

    for att in message.attachments.clone() {
        let mut builder = ContentPartBuilder::default();
        if let Some(content_type) = att.content_type {
            if content_type.contains("image") {
                builder.image_url(ImageUrl::new(
                    att.url.clone(),
                    Some(ImageDetail::Auto),
                ));
            } else if content_type.contains("video") {
                let re = Regex::new(r"https?://(?:www\.)?(?:youtube\.com/(?:watch\?(?:.*&)?v=|shorts/|live/|embed/)|youtu\.be/)([a-zA-Z0-9_-]{11})").unwrap();
                if re.is_match(&att.url) {
                    builder.video_url(VideoUrl::new(att.url.clone()));
                }
            }
        }
        content_part_vec.push(builder.build().unwrap());
    }

    for emb in message.embeds.clone() {
        let mut builder = ContentPartBuilder::default();
        if emb.kind == "gifv" {
            builder.image_url(ImageUrl::new(
                emb.thumbnail.unwrap().url,
                Some(ImageDetail::Auto),
            ));
        }
        content_part_vec.push(builder.build().unwrap())
    }

    content_part_vec
}
