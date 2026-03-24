use crate::cache::cached_message::CachedMessage;
use crate::Bot;
use anyhow::Result;
use std::sync::Arc;
use twilight_model::id::marker::{ChannelMarker, MessageMarker};
use twilight_model::id::Id;

const PLACEHOLDER_MESSAGE: &str = "*currently cooking your answer*";

pub struct DiscordResponse {
	pub message_id: Id<MessageMarker>,
	pub channel_id: Id<ChannelMarker>
}

pub async fn send_placeholder_response(
    bot: &Arc<Bot>,
    message: &CachedMessage,
) -> Result<DiscordResponse> {
    let response_message = bot
        .http
        .create_message(message.channel_id)
        .reply(message.id)
        .content(PLACEHOLDER_MESSAGE)
        .await?
        .model()
        .await?;

    Ok(DiscordResponse {
	    message_id: response_message.id,
	    channel_id: response_message.channel_id
    })
}

pub async fn send_complete_response_as_reply(
    bot: &Arc<Bot>,
    text: &str,
    message: &CachedMessage,
) -> Result<()> {
    bot.http
        .create_message(message.channel_id)
        .reply(message.id)
        .content(text)
        .await?
        .model()
        .await?;

    Ok(())
}
pub async fn update_response(bot: &Arc<Bot>, response: &DiscordResponse, content:
&str)	-> Result<()> {
    bot.http
        .update_message(response.channel_id, response.message_id)
        .content(Some(content))
        .await?;

    Ok(())
}
