use twilight_cache_inmemory::CacheableMessage;
use twilight_model::application::interaction::InteractionMetadata;
use twilight_model::channel::message::{
    Component,
    Embed,
    Mention,
    MessageActivity,
    MessageApplication,
    MessageCall,
    MessageFlags,
    MessageReference,
    MessageSnapshot,
    MessageSticker,
    MessageType,
    RoleSubscriptionData,
};
use twilight_model::channel::{Attachment, Channel, ChannelMention};
use twilight_model::guild::PartialMember;
use twilight_model::id::marker::{
    ApplicationMarker,
    ChannelMarker,
    GuildMarker,
    RoleMarker,
    WebhookMarker,
};
use twilight_model::user::User;
use twilight_model::util::Timestamp;
use twilight_model::{
    channel::{Message, message::Reaction},
    id::{Id, marker::MessageMarker},
};

#[derive(Clone, Debug, PartialEq)]
pub struct TwilightCachedMessage {
    /// Present with Rich Presence-related chat embeds.
    pub activity: Option<MessageActivity>,
    /// Present with Rich Presence-related chat embeds.
    pub application: Option<MessageApplication>,
    /// Associated application’s ID.
    pub application_id: Option<Id<ApplicationMarker>>,
    /// List of attachments.
    //
    // Receiving the attachments of messages requires that the Message Content Intent be enabled for the application. In the case of receiving messages over the Gateway, the intent must also be enabled for the session.
    //
    // Message attachments will be empty unless the Message Content Intent is enabled, the message was sent by the current user, or the message is in a direct message channel.
    pub attachments: Vec<Attachment>,
    /// Author of the message.
    pub author: User,
    /// The call associated with the message.
    pub call: Option<MessageCall>,
    /// ID of the Channel the message was sent in.
    pub channel_id: Id<ChannelMarker>,
    /// List of provided components, such as buttons.
    //
    // Receiving the components of messages requires that the Message Content Intent be enabled for the application. In the case of receiving messages over the Gateway, the intent must also be enabled for the session.
    //
    // Message components will be empty unless the Message Content Intent is enabled, the message was sent by the current user, or the message is in a direct message channel.
    pub components: Vec<Component>,
    /// Content of the message.
    //
    // Receiving the content of messages requires that the Message Content Intent be enabled for the application. In the case of receiving messages over the Gateway, the intent must also be enabled for the session.
    //
    // Message content will be empty unless the Message Content Intent is enabled, the message was sent by the current user, or the message is in a direct message channel.
    pub content: String,
    /// When the message was last edited.
    pub edited_timestamp: Option<Timestamp>,
    /// t of embeds.
    //
    // Receiving the embeds of messages requires that the Message Content Intent be enabled for the application. In the case of receiving messages over the Gateway, the intent must also be enabled for the session.
    //
    // Message embeds will be empty unless the Message Content Intent is enabled, the message was sent by the current user, or the message is in a direct message channel.
    pub embeds: Vec<Embed>,
    /// Flags of the message.
    pub flags: Option<MessageFlags>,
    /// ID of the Guild the message was sent in.
    pub guild_id: Option<Id<GuildMarker>>,
    /// Id of the message.
    pub id: Id<MessageMarker>,
    /// Contains metadata related to the interacting if the message is sent as a result of an interaction.
    pub interaction_metadata: Option<Box<InteractionMetadata>>,
    /// Type of message.
    pub kind: MessageType,
    /// Member properties of the author.
    pub member: Option<PartialMember>,
    /// Channels mentioned in the message.
    // Note: only textual channels visible to everyone mentioned in crossposted
    // messages (via channel following) will be included.
    pub mention_channels: Vec<ChannelMention>,
    /// Whether the message mentions @everyone.
    pub mention_everyone: bool,
    /// Roles mentioned in the message.
    pub mention_roles: Vec<Id<RoleMarker>>,
    /// Users mentioned in the message.
    pub mentions: Vec<Mention>,
    /// The message associated with the MessageReference. This is a minimal subset of fields in a message (e.g. author is excluded.).
    pub message_snapshots: Vec<MessageSnapshot>,
    /// Whether the message is pinned.
    pub pinned: bool,
    /// List of reactions to the message.
    pub reactions: Vec<Reaction>,
    /// Crosspost, channel follow add, pin and reply source message data.
    pub reference: Option<MessageReference>,
    /// The message associated with the reference.
    pub referenced_message: Option<Box<Message>>,
    /// Information about the role subscription purchase or renewal that prompted this message.
    //
    // Applies to RoleSubscriptionPurchase messages.
    pub role_subscription_data: Option<RoleSubscriptionData>,
    /// Stickers within the message.
    pub sticker_items: Vec<MessageSticker>,
    /// Timestamp of when the message was created.
    pub timestamp: Timestamp,
    /// Thread started from this message, includes Channel::member.
    pub thread: Option<Channel>,
    /// Whether the message was a TTS message.
    pub tts: bool,
    /// ID of the webhook that generated the message.
    pub webhook_id: Option<Id<WebhookMarker>>,
}

impl From<TwilightCachedMessage> for Message {
    fn from(message: TwilightCachedMessage) -> Self {
        Self {
            activity: message.activity,
            application: message.application,
            application_id: message.application_id,
            attachments: message.attachments,
            author: message.author,
            call: message.call,
            channel_id: message.channel_id,
            components: message.components,
            content: message.content,
            edited_timestamp: message.edited_timestamp,
            embeds: message.embeds,
            flags: message.flags,
            guild_id: message.guild_id,
            id: message.id,
            #[allow(deprecated)]
            interaction: None,
            interaction_metadata: message.interaction_metadata,
            kind: message.kind,
            member: message.member,
            mention_channels: message.mention_channels,
            mention_everyone: message.mention_everyone,
            mention_roles: message.mention_roles,
            mentions: message.mentions,
            message_snapshots: message.message_snapshots,
            pinned: message.pinned,
            poll: None,
            reactions: message.reactions,
            reference: message.reference,
            referenced_message: message.referenced_message,
            role_subscription_data: message.role_subscription_data,
            sticker_items: message.sticker_items,
            timestamp: message.timestamp,
            thread: message.thread,
            tts: message.tts,
            webhook_id: message.webhook_id,
        }
    }
}

impl From<&TwilightCachedMessage> for Message {
    fn from(message: &TwilightCachedMessage) -> Self {
        let message = message.clone();
        Self {
            activity: message.activity,
            application: message.application,
            application_id: message.application_id,
            attachments: message.attachments,
            author: message.author,
            call: message.call,
            channel_id: message.channel_id,
            components: message.components,
            content: message.content,
            edited_timestamp: message.edited_timestamp,
            embeds: message.embeds,
            flags: message.flags,
            guild_id: message.guild_id,
            id: message.id,
            #[allow(deprecated)]
            interaction: None,
            interaction_metadata: message.interaction_metadata,
            kind: message.kind,
            member: message.member,
            mention_channels: message.mention_channels,
            mention_everyone: message.mention_everyone,
            mention_roles: message.mention_roles,
            mentions: message.mentions,
            message_snapshots: message.message_snapshots,
            pinned: message.pinned,
            poll: None,
            reactions: message.reactions,
            reference: message.reference,
            referenced_message: message.referenced_message,
            role_subscription_data: message.role_subscription_data,
            sticker_items: message.sticker_items,
            timestamp: message.timestamp,
            thread: message.thread,
            tts: message.tts,
            webhook_id: message.webhook_id,
        }
    }
}

impl From<Message> for TwilightCachedMessage {
    fn from(message: Message) -> Self {
        Self {
            activity: message.activity,
            application: message.application,
            application_id: message.application_id,
            attachments: message.attachments,
            author: message.author,
            call: message.call,
            channel_id: message.channel_id,
            components: message.components,
            content: message.content,
            edited_timestamp: message.edited_timestamp,
            embeds: message.embeds,
            flags: message.flags,
            guild_id: message.guild_id,
            id: message.id,
            interaction_metadata: message.interaction_metadata,
            kind: message.kind,
            member: message.member,
            mention_channels: message.mention_channels,
            mention_everyone: message.mention_everyone,
            mention_roles: message.mention_roles,
            mentions: message.mentions,
            message_snapshots: message.message_snapshots,
            pinned: message.pinned,
            reactions: message.reactions,
            reference: message.reference,
            referenced_message: message.referenced_message,
            role_subscription_data: message.role_subscription_data,
            sticker_items: message.sticker_items,
            timestamp: message.timestamp,
            thread: message.thread,
            tts: message.tts,
            webhook_id: message.webhook_id,
        }
    }
}

impl PartialEq<Message> for TwilightCachedMessage {
    fn eq(&self, other: &Message) -> bool {
        self.id == other.id && self.content == other.content
    }
}

impl CacheableMessage for TwilightCachedMessage {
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
