use twilight_cache::{
    cached_message,
    channel,
    current_user,
    emoji,
    guild,
    guild_integration,
    guild_scheduled_event,
    member,
    presence,
    role,
    stage_instance,
    sticker,
    user,
    voice_state,
};
use twilight_cache_inmemory::CacheableModels;
use twilight_cache_inmemory::InMemoryCache;

pub mod custom_cache;
pub mod twilight_cache;

#[derive(Copy, Clone, Debug)]
pub struct CustomCacheModels;

impl CacheableModels for CustomCacheModels {
    type Channel = channel::CachedChannel;
    type CurrentUser = current_user::MinimalCachedCurrentUser;
    type Emoji = emoji::MinimalCachedEmoji;
    type Guild = guild::MinimalCachedGuild;
    type GuildIntegration = guild_integration::MinimalCachedGuildIntegration;
    type GuildScheduledEvent = guild_scheduled_event::MinimalGuildScheduledEvent;
    type Member = member::MinimalCachedMember;
    type Message = cached_message::TwilightCachedMessage;
    type Presence = presence::MinimalCachedPresence;
    type Role = role::MinimalCachedRole;
    type StageInstance = stage_instance::MinimalCachedStageInstance;
    type Sticker = sticker::MinimalCachedSticker;
    type User = user::MinimalCachedUser;
    type VoiceState = voice_state::MinimalCachedVoiceState;
}

pub type CustomInMemoryCache = InMemoryCache<CustomCacheModels>;
