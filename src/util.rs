use crate::Context;
use chrono::Utc;
use std::sync::Arc;
use tracing::error;
use twilight_model::{
    id::marker::{ChannelMarker, MessageMarker},
    id::{Id as TwilightID, Id},
};
use twilight_util::builder::embed::{
    EmbedAuthorBuilder, EmbedBuilder, EmbedFieldBuilder, ImageSource,
};
pub struct Util;

impl Util {
    /// Util method to delete message easily
    pub async fn delete_message(
        ctx: Arc<Context>,
        channel_id: impl Into<TwilightID<ChannelMarker>>,
        message_id: impl Into<TwilightID<MessageMarker>>,
    ) {
        let channel_id = channel_id.into();
        let message_id = message_id.into();

        if let Err(e) = ctx.http.delete_message(channel_id, message_id).await {
            tracing::error!("Error while deleting message {message_id} in {channel_id}!\n{e}")
        }
    }

    /// Helper method to get an ImageSource from a user avatar
    pub async fn get_avatar_url(ctx: &Arc<Context>, user_id: u64) -> ImageSource {
        let user = ctx
            .http
            .user(TwilightID::new(user_id))
            .await
            .unwrap()
            .model()
            .await
            .expect(
                "Error \
		while creating \
	user reference!",
            );
        let image_hash = user.avatar.expect("Error while creating the image hash!");
        let image_url = format!(
            "https://cdn.discordapp.com/avatars/{}/{image_hash}.png",
            user_id
        );
        ImageSource::url(image_url).unwrap()
    }

    /// Helper method to get the display name of a user
    pub async fn get_display_name(ctx: Arc<Context>, user_id: u64) -> String {
        let user = ctx
            .http
            .user(TwilightID::new(user_id))
            .await
            .unwrap()
            .model()
            .await
            .unwrap();
        if let Some(name) = user.global_name {
            name
        } else {
            "undefined".to_string()
        }
    }

    /// Sends a direct message containing the message a user reacted to with the
    /// :bookmark: emoji
    pub async fn send_bookmark(
        ctx: Arc<Context>,
        user_id: u64,
        message_id: u64,
        channel_id: u64,
        guild_id: u64,
        author_id: u64,
    ) -> anyhow::Result<()> {
        // only the message object
        let message = ctx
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
        let dm_channel = ctx
            .http
            .create_private_channel(Id::new(user_id))
            .await?
            .model()
            .await?
            .id;

        // Build the author field, containing author name & avatar
        let embed_author = EmbedAuthorBuilder::new(message.author.name)
            .icon_url(Self::get_avatar_url(&ctx, author_id).await);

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
        if let Err(e) = ctx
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
}
