use twilight_cache_inmemory::CacheableUser;
use twilight_model::user::{AvatarDecorationData, UserFlags};
use twilight_model::util::ImageHash;
use twilight_model::{
    id::{Id, marker::UserMarker},
    user::User,
};

#[derive(Clone, Debug, PartialEq)]
pub struct MinimalCachedUser {
    pub accent_color: Option<u32>,
    pub avatar: Option<ImageHash>,
    pub avatar_decoration: Option<ImageHash>,
    pub avatar_decoration_data: Option<AvatarDecorationData>,
    pub banner: Option<ImageHash>,
    pub bot: bool,
    pub flags: Option<UserFlags>,
    pub global_name: Option<String>,
    pub name: String,
    pub id: Id<UserMarker>,
}

impl From<User> for MinimalCachedUser {
    fn from(user: User) -> Self {
        Self {
            accent_color: user.accent_color,
            avatar: user.avatar,
            avatar_decoration: user.avatar_decoration,
            avatar_decoration_data: user.avatar_decoration_data,
            banner: user.banner,
            bot: user.bot,
            flags: user.flags,
            global_name: user.global_name,
            name: user.name,
            id: user.id,
        }
    }
}

impl PartialEq<User> for MinimalCachedUser {
    fn eq(&self, other: &User) -> bool {
        self.id == other.id
    }
}

impl CacheableUser for MinimalCachedUser {}
