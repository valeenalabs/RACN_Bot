use crate::Bot;
use crate::util::interaction;
use chrono::Utc;
use std::sync::Arc;
use tracing::error;
use twilight_model::id::Id;
use twilight_util::builder::embed::{EmbedAuthorBuilder, EmbedBuilder, EmbedFieldBuilder};

/// Sends a direct message containing the message a user reacted to with the
/// :bookmark: emoji
pub async fn send_bookmark(
    bot: Arc<Bot>,
    user_id: u64,
    message_id: u64,
    channel_id: u64,
    guild_id: u64,
    author_id: u64,
) -> anyhow::Result<()> {
    // only the message object
    let message = bot
        .http
        .message(Id::new(channel_id), Id::new(message_id))
        .await?
        .model()
        .await?;

    // message content
    let content = message.content;

    // message attachment url. empty string if no attachment
    let attachment_text = message
        .attachments // Empty vector
        .iter()
        .map(|att| att.url.as_str())
        .collect::<Vec<_>>()
        .join("\n");

    // Create the private channel (DM channel) to send the user a DM
    let dm_channel = bot
        .http
        .create_private_channel(Id::new(user_id))
        .await?
        .model()
        .await?
        .id;

    // Build the author field, containing author name & avatar
    let embed_author = EmbedAuthorBuilder::new(message.author.name)
        .icon_url(interaction::get_avatar_url(&bot, author_id).await);

    // Build the field containing the message link
    let embed_field = EmbedFieldBuilder::new(
        "Message:",
        format!("https://discord.com/channels/{guild_id}/{channel_id}/{message_id}"),
    )
    .build();

    // Build the embed
    let embed = EmbedBuilder::new()
        .author(embed_author)
        .color(0x2B2D31)
        .description(content)
        .field(embed_field)
        .timestamp(Utc::now().to_rfc3339().parse()?)
        .build();

    // Now send the DM
    if let Err(e) = bot
        .http
        .create_message(dm_channel)
        .content(attachment_text.as_str())
        .embeds(&[embed])
        .await
    {
        error!("Error while sending bookmark DM: {e}");
    }
    Ok(())
}
