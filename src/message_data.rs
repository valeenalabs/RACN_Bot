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

pub struct MessageDataBuilder {
    channel_id: Option<i64>,
    user_id: Option<i64>,
    message_id: Option<i64>,
    thread_id: Option<i64>,
    guild_id: Option<i64>,
    message_content: Option<String>,
}

impl MessageDataBuilder {
    pub fn new() -> Self {
        Self {
            channel_id: None,
            user_id: None,
            message_id: None,
            thread_id: None,
            guild_id: None,
            message_content: None,
        }
    }
}

impl Builder for MessageDataBuilder {
    fn set_channel_id(&mut self, channel_id: Id<ChannelMarker>) -> &mut Self {
        self.channel_id = Some(channel_id.get() as i64);
        self
    }

    fn set_user_id(&mut self, user_id: Id<UserMarker>) -> &mut Self {
        self.user_id = Some(user_id.get() as i64);
        self
    }

    fn set_message_id(&mut self, message_id: Id<MessageMarker>) -> &mut Self {
        self.message_id = Some(message_id.get() as i64);
        self
    }

    fn set_thread_id(&mut self, thread_id: Id<ChannelMarker>) -> &mut Self {
        self.thread_id = Some(thread_id.get() as i64);
        self
    }

    fn set_guild_id(&mut self, guild_id: Id<GuildMarker>) -> &mut Self {
        self.guild_id = Some(guild_id.get() as i64);
        self
    }

    fn set_message_content(&mut self, message_content: String) -> &mut Self {
        self.message_content = Some(message_content);
        self
    }

    fn build(self) -> MessageData {
        MessageData::new(
            self.channel_id.expect("channel_id is required"),
            self.user_id,
            self.message_id,
            self.thread_id,
            self.guild_id,
            self.message_content,
        )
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
pub struct MessageData {
    pub channel_id: i64,
    pub user_id: Option<i64>,
    pub message_id: Option<i64>,
    pub thread_id: Option<i64>,
    pub guild_id: Option<i64>,
    pub message_content: Option<String>,
}

impl MessageData {
    pub fn new(
        channel_id: i64,
        user_id: Option<i64>,
        message_id: Option<i64>,
        thread_id: Option<i64>,
        guild_id: Option<i64>,
        message_content: Option<String>,
    ) -> Self {
        Self {
            channel_id,
            user_id,
            thread_id,
            message_id,
            guild_id,
            message_content,
        }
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
