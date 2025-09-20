use std::ops::Deref;
use twilight_cache_inmemory::CacheableModels;
use twilight_cache_inmemory::InMemoryCache;

pub mod channel;
pub mod current_user;
pub mod emoji;
pub mod guild;
pub mod guild_integration;
pub mod guild_scheduled_event;
pub mod member;
pub mod message;
pub mod presence;
pub mod role;
pub mod stage_instance;
pub mod sticker;
pub mod user;
pub mod voice_state;

#[derive(Copy, Clone, Debug)]
pub struct CustomCacheModels;

impl CacheableModels for CustomCacheModels {
    type Channel = channel::MinimalCachedChannel;
    type CurrentUser = current_user::MinimalCachedCurrentUser;
    type Emoji = emoji::MinimalCachedEmoji;
    type Guild = guild::MinimalCachedGuild;
    type GuildIntegration = guild_integration::MinimalCachedGuildIntegration;
    type GuildScheduledEvent = guild_scheduled_event::MinimalGuildScheduledEvent;
    type Member = member::MinimalCachedMember;
    type Message = message::MinimalCachedMessage;
    type Presence = presence::MinimalCachedPresence;
    type Role = role::MinimalCachedRole;
    type StageInstance = stage_instance::MinimalCachedStageInstance;
    type Sticker = sticker::MinimalCachedSticker;
    type User = user::MinimalCachedUser;
    type VoiceState = voice_state::MinimalCachedVoiceState;
}

pub type CustomInMemoryCache = InMemoryCache<CustomCacheModels>;
