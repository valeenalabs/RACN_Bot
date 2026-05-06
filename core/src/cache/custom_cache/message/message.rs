use super::operations;
use std::sync::Arc;

use crate::cache::custom_cache::CacheableMessage;
use crate::cache::custom_cache::message::operations::CachedMessageRow;
use serde::{Deserialize, Serialize};
use sqlx::{Pool, Sqlite};
use twilight_model::channel::message::{
    Embed,
    Mention,
    MessageReference,
    MessageSticker,
    MessageType,
};
use twilight_model::channel::{Attachment, Message};
use twilight_model::guild::PartialMember;
use twilight_model::id::Id;
use twilight_model::id::marker::{ChannelMarker, MessageMarker, UserMarker};
use twilight_model::user::User;
use twilight_model::util::Timestamp;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CachedMessage {
    pub attachments: Vec<Attachment>,
    pub author: User,
    pub channel_id: Id<ChannelMarker>,
    pub content: String,
    pub embeds: Vec<Embed>,
    pub id: Id<MessageMarker>,
    #[serde(rename = "type")]
    pub kind: MessageType,
    pub member: Option<PartialMember>,
    pub mentions: Vec<Mention>,
    pub reference: Option<MessageReference>,
    pub referenced_message: Option<Box<Message>>,
    pub sticker_items: Vec<MessageSticker>,
    pub timestamp: Timestamp,
}

impl CacheableMessage for CachedMessage {}

impl CachedMessage {
    pub fn attachments(&self) -> &[Attachment] {
        &self.attachments
    }

    pub const fn author_id(&self) -> Id<UserMarker> {
        self.author.id
    }

    pub fn content(&self) -> &str {
        &self.content
    }

    pub fn embeds(&self) -> &[Embed] {
        &self.embeds
    }

    pub const fn id(&self) -> Id<MessageMarker> {
        self.id
    }

    pub const fn kind(&self) -> MessageType {
        self.kind
    }

    pub const fn member(&self) -> Option<&PartialMember> {
        self.member.as_ref()
    }

    pub const fn reference(&self) -> Option<&MessageReference> {
        self.reference.as_ref()
    }

    pub fn sticker_items(&self) -> &[MessageSticker] {
        &self.sticker_items
    }

    pub const fn timestamp(&self) -> Timestamp {
        self.timestamp
    }
}

impl From<Option<CachedMessageRow>> for CachedMessage {
    fn from(message: Option<CachedMessageRow>) -> Self {
        let message = message.unwrap();
        serde_json::from_str(&message.data).unwrap()
    }
}

impl From<CachedMessageRow> for CachedMessage {
    fn from(message: CachedMessageRow) -> Self {
        serde_json::from_str(&message.data).unwrap()
    }
}

impl From<Message> for CachedMessage {
    fn from(message: Message) -> Self {
        #[allow(unused_variables)]
        let Message {
            activity,
            application,
            application_id,
            attachments,
            author,
            call: _call,
            channel_id,
            components,
            content,
            edited_timestamp,
            embeds,
            flags,
            guild_id,
            id,
            #[allow(deprecated)]
            interaction,
            interaction_metadata,
            kind,
            member,
            mention_channels,
            mention_everyone,
            mention_roles,
            mentions,
            message_snapshots,
            pinned,
            poll,
            reactions,
            reference,
            referenced_message,
            role_subscription_data,
            sticker_items,
            timestamp,
            thread,
            tts,
            webhook_id,
        } = message;

        Self {
            attachments,
            author,
            channel_id,
            content,
            embeds,
            id,
            kind,
            member,
            mentions,
            reference,
            referenced_message,
            sticker_items,
            timestamp,
        }
    }
}

impl From<CachedMessage> for Message {
    fn from(message: CachedMessage) -> Self {
        Self {
            activity: None,
            application: None,
            application_id: None,
            attachments: vec![],
            author: message.author,
            call: None,
            channel_id: message.channel_id,
            components: vec![],
            content: message.content,
            edited_timestamp: None,
            embeds: message.embeds,
            flags: None,
            guild_id: None,
            id: message.id,
            #[allow(deprecated)]
            interaction: None,
            interaction_metadata: None,
            kind: message.kind,
            member: message.member,
            mention_channels: vec![],
            mention_everyone: false,
            mention_roles: vec![],
            mentions: message.mentions,
            message_snapshots: vec![],
            pinned: false,
            poll: None,
            reactions: vec![],
            reference: message.reference,
            referenced_message: message.referenced_message,
            role_subscription_data: None,
            sticker_items: vec![],
            timestamp: message.timestamp,
            thread: None,
            tts: false,
            webhook_id: None,
        }
    }
}

pub async fn get(db_pool: &Arc<Pool<Sqlite>>, id: Id<MessageMarker>) -> Option<CachedMessage> {
    operations::get_message_by_id(db_pool, id).await.unwrap()
}

pub async fn insert(pool: &Arc<Pool<Sqlite>>, message: Message) -> anyhow::Result<()> {
    operations::cache_message(pool, message).await
}

pub async fn bulk_insert(pool: &Arc<Pool<Sqlite>>, messages: Vec<Message>) -> anyhow::Result<()> {
    operations::bulk_insert(pool, messages).await
}
