use crate::Context;
use fastrand::u64;
use std::sync::Arc;
use strum::{EnumIter, EnumProperty, IntoEnumIterator};
use tracing::info;
use twilight_model::id::marker::{GuildMarker, RoleMarker};
use twilight_model::{id::Id, id::marker::UserMarker};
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
    Privateer = 1,
    Atlantean = 2,
    Pirate = 3,
    FirstMate = 4,
    ChatMod = 5,
    Celestial = 6,
    Captain = 7,
    Tester = 8,
}

impl RoleLevel {
    pub fn get_role_id(&self) -> Option<u64> {
        match self {
            RoleLevel::None => None,
            RoleLevel::Privateer => Some(1166287715524943912),
            RoleLevel::Atlantean => Some(956006107564879876),
            RoleLevel::Pirate => Some(956006107564879878),
            RoleLevel::FirstMate => Some(956006107564879880),
            RoleLevel::ChatMod => Some(1250583645631156285),
            RoleLevel::Celestial => Some(1195383987347140658),
            RoleLevel::Captain => Some(1195383987347140658),
            RoleLevel::Tester => Some(1395464219679526924),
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

    async fn get_roles(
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
