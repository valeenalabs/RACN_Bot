use std::sync::Arc;
use super::operations;

use serde::{Deserialize, Serialize};
use sqlx::{Pool, Sqlite};
use twilight_model::channel::{Attachment, Message};
use twilight_model::channel::message::{Embed, MessageReference, MessageSticker, MessageType};
use twilight_model::guild::PartialMember;
use twilight_model::id::Id;
use twilight_model::id::marker::{ChannelMarker, MessageMarker, UserMarker};
use twilight_model::util::Timestamp;
use crate::cache::custom_cache::CacheableMessage;
use crate::cache::custom_cache::message::operations::CachedMessageRow;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CachedMessage {
	pub attachments: Vec<Attachment>,
	author: Id<UserMarker>,
	channel_id: Id<ChannelMarker>,
	pub content: String,
	pub embeds: Vec<Embed>,
	id: Id<MessageMarker>,
	kind: MessageType,
	member: Option<PartialMember>,
	pub mentions: Vec<Id<UserMarker>>,
	reference: Option<MessageReference>,
	sticker_items: Vec<MessageSticker>,
	pub timestamp: Timestamp,
}

impl CacheableMessage for CachedMessage {}

impl CachedMessage {
	pub fn attachments(&self) -> &[Attachment] {
		&self.attachments
	}

	pub const fn author(&self) -> Id<UserMarker> {
		self.author
	}

	pub const fn channel_id(&self) -> Id<ChannelMarker> {
		self.channel_id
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

	pub fn mentions(&self) -> &[Id<UserMarker>] {
		&self.mentions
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
			interaction: _interaction,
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
			author: author.id,
			channel_id,
			content,
			embeds,
			id,
			kind,
			member,
			mentions: mentions.into_iter().map(|mention| mention.id).collect(),
			reference,
			sticker_items,
			timestamp,
		}
	}
}

pub async fn get(db_pool: &Arc<Pool<Sqlite>>, id: Id<MessageMarker>) ->
anyhow::Result<CachedMessage> {
	operations::get_message_by_id(db_pool, id).await
}

pub async fn insert(pool: &Arc<Pool<Sqlite>>, message: Message) -> anyhow::Result<()> {
	operations::cache_message(pool, message).await
}