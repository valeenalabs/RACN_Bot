use crate::Bot;
use std::sync::Arc;
use strum::{EnumIter, IntoEnumIterator};
use twilight_model::id::Id;
use twilight_model::id::marker::{GuildMarker, RoleMarker, UserMarker};
#[derive(Default, EnumIter, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
#[non_exhaustive]
pub enum RoleLevel {
    #[default]
    None = 0,
    Citizen = 1,
    Team = 2,
    Dev = 3,
}
impl RoleLevel {
    pub fn get_role_id(&self) -> Option<u64> {
        match self {
            RoleLevel::None => None,
            RoleLevel::Citizen => Some(1393735982481801236),
            RoleLevel::Team => Some(1390351559233245306),
            RoleLevel::Dev => Some(1400604989658759190),
        }
    }
}


pub async fn get_role_level(
    bot: Arc<Bot>,
    user_id: Id<UserMarker>,
    guild_id: Id<GuildMarker>,
) -> anyhow::Result<RoleLevel> {
    let user_roles = get_roles(bot, user_id, guild_id).await?;
    let user_role_ids: Vec<u64> = user_roles.iter().map(|r| r.get()).collect();

    let highest_role = RoleLevel::iter()
        .filter(|role| {
            if let Some(role_id) = role.get_role_id() {
                user_role_ids.contains(&role_id)
            } else {
                false
            }
        })
        .max()
        .unwrap_or(RoleLevel::None);

    Ok(highest_role)
}

pub async fn get_roles(
    bot: Arc<Bot>,
    user_id: Id<UserMarker>,
    guild_id: Id<GuildMarker>,
) -> anyhow::Result<Vec<Id<RoleMarker>>> {
    let guild_member = bot
        .http
        .guild_member(guild_id, user_id)
        .await?
        .model()
        .await?;
    let roles = guild_member.roles;
    Ok(roles)
}

pub async fn is_staff(bot: Arc<Bot>, user: Id<UserMarker>, guild: Id<GuildMarker>) -> bool {
    let role_level = get_role_level(bot, user, guild).await.unwrap();
    role_level >= RoleLevel::Team
}
