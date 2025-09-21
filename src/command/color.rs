// File: src/interaction/color.rs

use crate::{
    Bot, GuildMember, GuildOperations, UserOperations, command,
    util::interaction_ext::InteractionExt,
};
use anyhow::{Context as AnyhowContext, Result};
use std::sync::Arc;
use strum::{EnumIter, EnumProperty};
use tracing::info;
use twilight_interactions::command::{
    CommandModel, CommandOption, CreateCommand, CreateOption, DescLocalizations, NameLocalizations,
};
use twilight_model::{
    application::interaction::application_command::CommandData,
    gateway::payload::incoming::InteractionCreate,
    id::{
        Id,
        marker::{GuildMarker, RoleMarker, UserMarker},
    },
};
use twilight_util::snowflake::Snowflake;
// ============================================================================
// Color Role Configuration
// ============================================================================

#[derive(CommandOption, CreateOption, Debug, EnumIter, PartialEq)]
pub enum ColorRole {
    #[option(name = "Red", value = 1408546253314326609)]
    Red,
    #[option(name = "Yellow", value = 1408549086537322606)]
    Yellow,
    #[option(name = "Green", value = 1408549153503580161)]
    Green,
    #[option(name = "Pink", value = 1408549189134323935)]
    Pink,
    #[option(name = "Blue", value = 1408549321737109585)]
    Blue,
    #[option(name = "Black", value = 1408554368655032403)]
    Black,
    #[option(name = "White", value = 1408554602114056294)]
    White,
    #[option(name = "Lime", value = 1408554676751962122)]
    Lime,
    #[option(name = "Cyan", value = 1408554769932357762)]
    Cyan,
    #[option(name = "Magenta", value = 1408554850115125381)]
    Magenta,
    #[option(name = "Navy", value = 1408555035058770070)]
    Navy,
    #[option(name = "Teal", value = 1408554942616309861)]
    Teal,
    #[option(name = "Brown", value = 1408867128060284948)]
    Brown,
    #[option(name = "Purple Catppuccin", value = 1409257672926302322)]
    PurpleCatppuccin,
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

impl ColorCommand {
    pub async fn handle(
        data: CommandData,
        interaction: InteractionCreate,
        bot: Arc<Bot>,
    ) -> Result<()> {
        info!("Processing color command");

        let command =
            Self::from_interaction(data.into()).with_context(|| "Failed to parse command data")?;

        let user_id = interaction.user_id()?;
        let guild_id = interaction.guild_id()?;
	    let bot_guild = bot.clone().guild(guild_id).user(user_id);

	    let user_roles = bot_guild.clone().get_roles_id().await?;

	    for role in user_roles {
		    let cache_role = bot.cache.role(role).unwrap();
		    let role_name = &cache_role.name;

		    if role_name.contains("color") {
				bot_guild.clone().remove_role(role).await?;
		    }
	    }

	    bot_guild.clone().add_role(Id::<RoleMarker>::new(command.color.value() as u64)).await?;

	    Ok(())
    }
}
