use anyhow::Result;
use openrouter_sdk::message::{ContentPart, ImageDetail, ImageUrlContent, MessageContent, VideoInputContent};
use regex::Regex;
use twilight_model::channel::Message;

pub fn create_user_message(message: Message) -> Result<MessageContent> {
    let name = message
        .member
        .clone()
        .and_then(|m| m.nick)
        .or(message.author.global_name.clone())
        .unwrap_or(message.author.name.clone());
    let user_id = message.author.id;
    let content = format!("{} (ID: {}): {}", name, user_id, message.content);

    let mut parts: Vec<ContentPart> = vec![ContentPart::Text { text: content }];
    parts.extend(collect_attachments(message));

    Ok(MessageContent::Parts(parts))
}

fn collect_attachments(message: Message) -> Vec<ContentPart> {
    let mut content_part_vec: Vec<ContentPart> = Vec::new();
    if message.attachments.is_empty() {
        return content_part_vec;
    }

    let re = Regex::new(r"https?://(?:www\.)?(?:youtube\.com/(?:watch\?(?:.*&)?v=|shorts/|live/|embed/)|youtu\.be/)([a-zA-Z0-9_-]{11})").unwrap();

    for att in message.attachments.clone() {
        if let Some(content_type) = att.content_type {
            if content_type.contains("image") {
                content_part_vec.push(ContentPart::ImageUrl {
                    image_url: ImageUrlContent::builder()
                        .url(att.url)
                        .detail(ImageDetail::Auto)
                        .build(),
                });
            } else if content_type.contains("video") {
                if re.is_match(&att.url) {
                    content_part_vec.push(ContentPart::VideoUrl {
                        video_url: VideoInputContent { url: att.url },
                    });
                }
            }
        }
    }

    for emb in message.embeds.clone() {
        if emb.kind == "gifv" {
            content_part_vec.push(ContentPart::ImageUrl {
                image_url: ImageUrlContent::builder()
                    .url(emb.thumbnail.unwrap().url)
                    .detail(ImageDetail::Auto)
                    .build(),
            });
        }
    }

    content_part_vec
}
