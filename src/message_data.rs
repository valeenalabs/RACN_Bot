use twilight_model::id::Id;
use twilight_model::id::marker::{ChannelMarker, GuildMarker, MessageMarker, UserMarker};

pub trait Builder {
    fn set_channel_id(&mut self, channel_id: Id<ChannelMarker>) -> &mut Self;
    fn set_user_id(&mut self, user_id: Id<UserMarker>) -> &mut Self;
    fn set_message_id(&mut self, message_id: Id<MessageMarker>) -> &mut Self;
    fn set_thread_id(&mut self, thread_id: Id<ChannelMarker>) -> &mut Self;
    fn set_guild_id(&mut self, guild_id: Id<GuildMarker>) -> &mut Self;
    fn set_message_content(&mut self, message_content: String) -> &mut Self;
    fn build(self) -> MessageData;
}

#[derive(Default)]
pub struct MessageDataBuilder {
    channel_id: Option<u64>,
    user_id: Option<u64>,
    message_id: Option<u64>,
    thread_id: Option<u64>,
    guild_id: Option<u64>,
    message_content: Option<String>,
}

impl MessageDataBuilder {
    pub fn new() -> Self {
		Self::default()
    }
}

impl Builder for MessageDataBuilder {
    fn set_channel_id(&mut self, channel_id: Id<ChannelMarker>) -> &mut Self {
        self.channel_id = Some(channel_id.get());
        self
    }

    fn set_user_id(&mut self, user_id: Id<UserMarker>) -> &mut Self {
        self.user_id = Some(user_id.get());
        self
    }

    fn set_message_id(&mut self, message_id: Id<MessageMarker>) -> &mut Self {
        self.message_id = Some(message_id.get());
        self
    }

    fn set_thread_id(&mut self, thread_id: Id<ChannelMarker>) -> &mut Self {
        self.thread_id = Some(thread_id.get());
        self
    }

    fn set_guild_id(&mut self, guild_id: Id<GuildMarker>) -> &mut Self {
        self.guild_id = Some(guild_id.get());
        self
    }

    fn set_message_content(&mut self, message_content: String) -> &mut Self {
        self.message_content = Some(message_content);
        self
    }

    fn build(self) -> MessageData {
        MessageData::new()
    }
}

impl Clone for MessageDataBuilder {
    fn clone(&self) -> Self {
        Self {
            channel_id: self.channel_id,
            user_id: self.user_id,
            message_id: self.message_id,
            thread_id: self.thread_id,
            guild_id: self.guild_id,
            message_content: self.message_content.clone(),
        }
    }
}

#[derive(Default)]
pub struct MessageData {
    pub channel_id: u64,
    pub user_id: Option<u64>,
    pub message_id: Option<u64>,
    pub thread_id: Option<u64>,
    pub guild_id: Option<u64>,
    pub message_content: Option<String>,
}

impl MessageData {
    pub fn new() -> Self {
	    Self::default()
    }
}

impl Clone for MessageData {
    fn clone(&self) -> Self {
        Self {
            channel_id: self.channel_id,
            user_id: self.user_id,
            message_id: self.message_id,
            thread_id: self.thread_id,
            guild_id: self.guild_id,
            message_content: self.message_content.clone(),
        }
    }
}
