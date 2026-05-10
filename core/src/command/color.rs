// File: src/interaction/color.rs

use crate::Bot;
use crate::command::Handle;
use crate::util::interaction::InteractionExt;
use anyhow::{Context, Result, bail};
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CommandOption, CreateCommand, CreateOption};
use twilight_model::{
    application::interaction::application_command::CommandData,
    gateway::payload::incoming::InteractionCreate,
    id::{Id, marker::RoleMarker},
};

#[non_exhaustive]
#[derive(CommandOption, CreateOption, Debug)]
pub enum ColorRole {
    #[option(name = "Red", value = "red")]
    Red,
    #[option(name = "Yellow", value = "yellow")]
    Yellow,
    #[option(name = "Green", value = "green")]
    Green,
    #[option(name = "Pink", value = "pink")]
    Pink,
    #[option(name = "Blue", value = "blue")]
    Blue,
    #[option(name = "Black", value = "black")]
    Black,
    #[option(name = "White", value = "white")]
    White,
    #[option(name = "Lime", value = "lime")]
    Lime,
    #[option(name = "Cyan", value = "cyan")]
    Cyan,
    #[option(name = "Magenta", value = "magenta")]
    Magenta,
    #[option(name = "Navy", value = "navy")]
    Navy,
    #[option(name = "Teal", value = "teal")]
    Teal,
    #[option(name = "Brown", value = "brown")]
    Brown,
    #[option(name = "Purple Catppuccin", value = "purple_catppuccin")]
    PurpleCatppuccin,
}

impl ColorRole {
    fn role_id(role: &str) -> Id<RoleMarker> {
        match role {
            "red" => Id::<RoleMarker>::new(1408546253314326609),
            "yellow" => Id::<RoleMarker>::new(1408549086537322606),
            "green" => Id::<RoleMarker>::new(1408549153503580161),
            "pink" => Id::<RoleMarker>::new(1408549189134323935),
            "blue" => Id::<RoleMarker>::new(1408549321737109585),
            "black" => Id::<RoleMarker>::new(1408554368655032403),
            "white" => Id::<RoleMarker>::new(1408554602114056294),
            "lime" => Id::<RoleMarker>::new(1408554676751962122),
            "cyan" => Id::<RoleMarker>::new(1408554769932357762),
            "magenta" => Id::<RoleMarker>::new(1408554850115125381),
            "navy" => Id::<RoleMarker>::new(1408555035058770070),
            "teal" => Id::<RoleMarker>::new(1408554942616309861),
            "brown" => Id::<RoleMarker>::new(1408867128060284948),
            "purple_catppuccin" => Id::<RoleMarker>::new(1409257672926302322),
            _ => Id::<RoleMarker>::new(1408867128060284948),
        }
    }
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "color", desc = "Grab a color! See #check-me-mf for info")]
pub struct ColorCommand {
    /// Color to get
    color: ColorRole,
}

// ============================================================================
// Command Handler
// =============================================
// 		    }===============================

impl Handle for ColorCommand {
    async fn handle(
        data: CommandData,
        interaction: &InteractionCreate,
        bot: &Arc<Bot>,
    ) -> Result<()> {
        let command =
            Self::from_interaction(data.into()).with_context(|| "Failed to parse command data")?;

        let user_id = &interaction.user_id().await?;
        let guild_id = &interaction.guild_id().await?;

        // Fetch the guild member roles from the cache
        let user_roles = &bot
            .twilight_cache
            .member(*guild_id, *user_id)
            .unwrap()
            .roles;

        // If the guild member has any color roles, let's remove them first
        for role in user_roles {
            let c_role = &bot.twilight_cache.role(*role).unwrap().name;
            if c_role.to_lowercase().contains("color") {
                bot.http
                    .remove_guild_member_role(*guild_id, *user_id, *role)
                    .await?;
            }
        }

        // Get the role id
        let color_role = ColorRole::role_id(command.color.value());

        // Add the color role to the guild member
        match bot
            .http
            .add_guild_member_role(*guild_id, *user_id, color_role)
            .await
        {
            Ok(_) => Ok(()),
            Err(e) => bail!("There was an error while adding the color role to the member: {e}"),
        }
    }
}
