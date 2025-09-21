use twilight_cache_inmemory::CacheableRole;
use twilight_model::guild::{RoleFlags, RoleTags};
use twilight_model::{
    guild::{Permissions, Role},
    id::{Id, marker::RoleMarker},
};

#[derive(Clone, Debug, PartialEq)]
pub struct MinimalCachedRole {
    pub id: Id<RoleMarker>,
    pub permissions: Permissions,
    pub position: i64,
    pub name: String,
    pub color: u32,
    pub managed: bool,
    pub mentionable: bool,
    pub flags: RoleFlags,
    pub tags: Option<RoleTags>,
    pub unicode_emoji: Option<String>,
}

impl From<Role> for MinimalCachedRole {
    fn from(role: Role) -> Self {
        Self {
            id: role.id,
            permissions: role.permissions,
            position: role.position,
            name: role.name,
            color: role.color,
            managed: role.managed,
            mentionable: role.mentionable,
            flags: role.flags,
            tags: role.tags,
            unicode_emoji: role.unicode_emoji,
        }
    }
}

impl PartialEq<Role> for MinimalCachedRole {
    fn eq(&self, other: &Role) -> bool {
        self.id == other.id
            && self.permissions == other.permissions
            && self.position == other.position
    }
}

impl CacheableRole for MinimalCachedRole {
    fn position(&self) -> i64 {
        self.position
    }

    fn id(&self) -> Id<RoleMarker> {
        self.id
    }
}
