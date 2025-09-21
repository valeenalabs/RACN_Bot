use anyhow::Result;
use twilight_model::guild::Guild;
use twilight_model::id::Id;
use twilight_model::id::marker::{RoleMarker, UserMarker};

pub trait GuildExt {
    fn get_user_roles(&self, user: Id<UserMarker>) -> Result<Vec<RoleMarker>>;
}

impl GuildExt for Guild {
    fn get_user_roles(&self, user: Id<UserMarker>) -> Result<Vec<RoleMarker>> {
        todo!()
    }
}
