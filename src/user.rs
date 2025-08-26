use crate::Context;
use std::sync::Arc;
use strum::{EnumIter, IntoEnumIterator};
use twilight_model::id::Id;
use twilight_model::id::marker::RoleMarker;
/*
    This module is a wild idea I have to create my own user structure to better regroup all
    things related to the user in the code. WIP.
*/

pub struct User;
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

impl User {
    pub async fn get_role_level(
        ctx: Arc<Context>,
        user_id: u64,
        guild_id: u64,
    ) -> anyhow::Result<RoleLevel> {
        let user_roles = Self::get_roles(ctx, user_id, guild_id).await?;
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
        ctx: Arc<Context>,
        user_id: u64,
        guild_id: u64,
    ) -> anyhow::Result<Vec<Id<RoleMarker>>> {
        let guild_member = ctx
            .http
            .guild_member(Id::new(guild_id), Id::new(user_id))
            .await?
            .model()
            .await?;
        let roles = guild_member.roles;
        Ok(roles)
    }
}
