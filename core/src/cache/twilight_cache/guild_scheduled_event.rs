use std::fmt::{Debug, Formatter};
use twilight_cache_inmemory::traits::CacheableGuildScheduledEvent;
use twilight_model::id::marker::UserMarker;
use twilight_model::{
    guild::scheduled_event::GuildScheduledEvent,
    id::{
        Id,
        marker::{GuildMarker, ScheduledEventMarker},
    },
};

#[allow(unused)]
pub struct MinimalGuildScheduledEvent {
    guild_id: Id<GuildMarker>,
    id: Id<ScheduledEventMarker>,
    user_count: Option<u64>,
}

impl From<GuildScheduledEvent> for MinimalGuildScheduledEvent {
    fn from(event: GuildScheduledEvent) -> Self {
        Self {
            guild_id: event.guild_id,
            id: event.id,
            user_count: event.user_count,
        }
    }
}

impl PartialEq<GuildScheduledEvent> for MinimalGuildScheduledEvent {
    fn eq(&self, other: &GuildScheduledEvent) -> bool {
        self.id == other.id
    }
}

impl PartialEq<Self> for MinimalGuildScheduledEvent {
    fn eq(&self, _other: &Self) -> bool {
        todo!()
    }
}

impl Clone for MinimalGuildScheduledEvent {
    fn clone(&self) -> Self {
        todo!()
    }
}

impl Debug for MinimalGuildScheduledEvent {
    fn fmt(&self, _f: &mut Formatter<'_>) -> std::fmt::Result {
        todo!()
    }
}

#[allow(unused)]
impl CacheableGuildScheduledEvent for MinimalGuildScheduledEvent {
    fn add_user(
        &mut self,
        guild_id: Id<GuildMarker>,
        event_id: Id<ScheduledEventMarker>,
        user_id: Id<UserMarker>,
    ) {
        self.user_count = self.user_count.map(|c| c.saturating_add(1))
    }

    fn remove_user(
        &mut self,
        guild_id: Id<GuildMarker>,
        event_id: Id<ScheduledEventMarker>,
        user_id: Id<UserMarker>,
    ) {
        self.user_count = self.user_count.map(|c| c.saturating_sub(1))
    }
}
