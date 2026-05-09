use crate::Bot;
use crate::cache::custom_cache::cache::Cacheable;
use tracing::error;
use twilight_model::channel::Message;
use twilight_model::id::Id;
use twilight_model::id::marker::{ChannelMarker, MessageMarker};

impl Bot {
    pub(crate) async fn send_message(
        &self,
        content: impl Into<String>,
        channel_id: Id<ChannelMarker>,
    ) -> anyhow::Result<Id<MessageMarker>> {
        let msg = self
            .http
            .create_message(channel_id)
            .content(&content.into())
            .await?
            .model()
            .await
            .inspect_err(|e| error!("There was an error sending the message: {e}"))?;

        Ok(msg.id)
    }

    pub(crate) async fn send_response(
        &self,
        content: impl Into<String>,
        message_id: Id<MessageMarker>,
        channel_id: Id<ChannelMarker>,
    ) -> anyhow::Result<Id<MessageMarker>> {
        let msg = self
            .http
            .create_message(channel_id)
            .content(&content.into())
            .reply(message_id)
            .await?
            .model()
            .await
            .inspect_err(|e| error!("There was an error sending the reply: {e}"))?;

        Ok(msg.id)
    }

    pub(crate) async fn get_message(
        &self,
        message_id: Id<MessageMarker>,
        channel_id: Id<ChannelMarker>,
    ) -> anyhow::Result<Message> {
        if let Some(cached_message) = self.custom_cache.get_message(message_id).await {
            Ok(cached_message.into())
        } else {
            let message = self
                .http
                .message(channel_id, message_id)
                .await?
                .model()
                .await?;
            self.custom_cache.cache_message(message.clone()).await?;
            let bulk_messages = self
                .http
                .channel_messages(channel_id)
                .limit(10)
                .await?
                .model()
                .await?;
            self.custom_cache.bulk_cache_messages(bulk_messages).await?;
            Ok(message.clone())
        }
    }

    pub(crate) async fn edit_message(
        &self,
        content: impl Into<String>,
        message_id: Id<MessageMarker>,
        channel_id: Id<ChannelMarker>,
    ) -> anyhow::Result<()> {
        self.http
            .update_message(channel_id, message_id)
            .content(Some(&content.into()))
            .await
            .inspect_err(|e| error!("there was an error while editing the message: {e}"))?;

        Ok(())
    }
}
