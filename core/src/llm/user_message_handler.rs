use crate::openrouter_sdk::messages::{
    Content,
    ContentPart,
    ContentPartBuilder,
    ImageDetail,
    ImageUrl,
    UserMessage,
    UserMessageBuilder,
    VideoUrl,
};
use anyhow::Result;
use regex::Regex;
use twilight_model::channel::Message;

pub fn create_user_message(message: Message) -> Result<UserMessage> {
    let name = message
        .member
        .clone()
        .and_then(|m| m.nick)
        .or(message.author.global_name.clone())
        .unwrap_or(message.author.name.clone());
    let user_id = message.author.id;
    let content = format!("{} (ID: {}): {}", name, user_id, message.content);
    Ok(UserMessageBuilder::default()
        .content(Content::new(content, collect_attachments(message.clone())))
        .name(name)
        .build()?)
}

fn collect_attachments(message: Message) -> Vec<ContentPart> {
    let mut content_part_vec: Vec<ContentPart> = Vec::new();
    if message.attachments.is_empty() {
        return content_part_vec;
    }

    let re = Regex::new(r"https?://(?:www\.)?(?:youtube\.com/(?:watch\?(?:.*&)?v=|shorts/|live/|embed/)|youtu\.be/)([a-zA-Z0-9_-]{11})").unwrap();

    for att in message.attachments.clone() {
        let mut builder = ContentPartBuilder::default();
        if let Some(content_type) = att.content_type {
            #[allow(clippy::collapsible_if)]
            if content_type.contains("image") {
                builder.image_url(ImageUrl::new(att.url.clone(), Some(ImageDetail::Auto)));
            } else if content_type.contains("video") {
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
