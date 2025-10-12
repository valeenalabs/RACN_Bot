use crate::Bot;
use anyhow::Result;
use std::sync::Arc;
use twilight_model::channel::Message;
use crate::cache::cached_message::CachedMessage;

const PLACEHOLDER_MESSAGE: &str = "*currently cooking your answer*";

pub async fn send_placeholder_response(bot: &Arc<Bot>, message: &CachedMessage) -> Result<CachedMessage> {
    let response_message = bot
        .http
        .create_message(message.channel_id)
        .reply(message.id)
        .content(PLACEHOLDER_MESSAGE)
        .await?
        .model()
        .await?;

	let cached_message = bot.cache.message(response_message.id).unwrap().to_owned();
    Ok(cached_message)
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
pub async fn update_response(bot: &Arc<Bot>, message: &CachedMessage, content: &str) -> Result<()> {
    let channel_id = message.channel_id;
    let message_id = message.id;

    bot.http
        .update_message(channel_id, message_id)
        .content(Some(content))
        .await?;

    Ok(())
}
