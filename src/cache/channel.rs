use twilight_cache_inmemory::CacheableChannel;
use twilight_model::channel::forum::ForumTag;
use twilight_model::channel::thread::ThreadMember;
use twilight_model::id::marker::{ApplicationMarker, GenericMarker, TagMarker};
use twilight_model::{
    channel::{Channel, ChannelType, permission_overwrite::PermissionOverwrite},
    id::{
        Id,
        marker::{ChannelMarker, GuildMarker},
    },
    util::Timestamp,
};

#[derive(Clone, Debug, PartialEq)]
pub struct MinimalCachedChannel {
    /// ID of the application that created the channel
    pub application_id: Option<Id<ApplicationMarker>>,
    pub applied_tags: Option<Vec<Id<TagMarker>>>,
    pub available_tags: Option<Vec<ForumTag>>,
    /// Bitrate (in bits) setting of audio channels
    pub bitrate: Option<u32>,
    /// For text channels, this is the ID of the last message sent in the channel.
    // For forum channels, this is the ID of the last created thread in the forum.
    pub last_message_id: Option<Id<GenericMarker>>,
    /// Member that created the channel
    pub member: Option<ThreadMember>,
    pub id: Id<ChannelMarker>,
    pub guild_id: Option<Id<GuildMarker>>,
    pub kind: ChannelType,
    pub parent_id: Option<Id<ChannelMarker>>,
}

impl From<Channel> for MinimalCachedChannel {
    fn from(channel: Channel) -> Self {
        Self {
            application_id: channel.application_id,
            applied_tags: channel.applied_tags,
            available_tags: channel.available_tags,
            bitrate: channel.bitrate,
            last_message_id: channel.last_message_id,
            member: channel.member,
            id: channel.id,
            guild_id: channel.guild_id,
            kind: channel.kind,
            parent_id: channel.parent_id,
        }
    }
}

impl PartialEq<Channel> for MinimalCachedChannel {
    fn eq(&self, other: &Channel) -> bool {
        self.id == other.id
            && self.guild_id == other.guild_id
            && self.kind == other.kind
            && self.parent_id == other.parent_id
    }
}

impl CacheableChannel for MinimalCachedChannel {
    fn guild_id(&self) -> Option<Id<GuildMarker>> {
        self.guild_id
    }

    fn kind(&self) -> ChannelType {
        self.kind
    }

    fn id(&self) -> Id<ChannelMarker> {
        self.id
    }

    fn set_last_pin_timestamp(&mut self, _timestamp: Option<Timestamp>) {
        // We don't store this information, so this is a no-op
    }
}
