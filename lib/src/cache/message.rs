use twilight_cache_inmemory::CacheableMessage;
use twilight_model::application::interaction::InteractionMetadata;
use twilight_model::channel::message::{Component, Embed, MessageFlags};
use twilight_model::channel::{Attachment, Channel};
use twilight_model::guild::PartialMember;
use twilight_model::id::marker::{ChannelMarker, UserMarker};
use twilight_model::user::User;
use twilight_model::util::Timestamp;
use twilight_model::{
    channel::{Message, message::Reaction},
    id::{Id, marker::MessageMarker},
};

#[derive(Clone, Debug, PartialEq)]
pub struct MinimalCachedMessage {
    pub id: Id<MessageMarker>,
    pub content: String,
    pub attachments: Vec<Attachment>,
    pub author: User,
    pub author_id: Id<UserMarker>,
    pub channel_id: Id<ChannelMarker>,
    //pub channel: Channel,
    pub components: Vec<Component>,
    pub edited_timestamp: Option<Timestamp>,
    pub flags: Option<MessageFlags>,
    //pub interaction_metadata: InteractionMetadata,
    pub member: Option<PartialMember>,
    pub embed: Option<Vec<Embed>>,
}

impl From<Message> for MinimalCachedMessage {
    fn from(message: Message) -> Self {
        let author = message.author;
        let author_id = author.id;
        Self {
            id: message.id,
            content: message.content,
            attachments: message.attachments,
            author,
            author_id,
            channel_id: message.channel_id,
            components: message.components,
            edited_timestamp: Some(message.timestamp),
            flags: message.flags,
            member: message.member,
            embed: Option::from(message.embeds),
        }
    }
}

impl PartialEq<Message> for MinimalCachedMessage {
    fn eq(&self, other: &Message) -> bool {
        self.id == other.id && self.content == other.content
    }
}

impl CacheableMessage for MinimalCachedMessage {
    fn reactions(&self) -> &[Reaction] {
        &[]
    }

    fn reactions_mut(&mut self) -> &mut [Reaction] {
        &mut []
    }

    fn retain_reactions(&mut self, _f: impl FnMut(&Reaction) -> bool) {
        // No-op
    }

    fn clear_reactions(&mut self) {
        // No-op
    }

    fn add_reaction(&mut self, _reaction: Reaction) {
        // No-op
    }

    fn remove_reaction(&mut self, _idx: usize) {
        // No-op
    }
}
