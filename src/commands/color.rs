// File: src/commands/color.rs

use crate::{Bot, commands::send_response, user::User};
use anyhow::{Context as AnyhowContext, Result};
use std::sync::Arc;
use strum::EnumIter;
use tracing::{error, info};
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
    const ROLE_MAPPINGS: &'static [(ColorRole, u64)] = &[
        (ColorRole::Red, 1408546253314326609),
        (ColorRole::Yellow, 1408549086537322606),
        (ColorRole::Green, 1408549153503580161),
        (ColorRole::Pink, 1408549189134323935),
        (ColorRole::Blue, 1408549321737109585),
        (ColorRole::Black, 1408554368655032403),
        (ColorRole::White, 1408554602114056294),
        (ColorRole::Lime, 1408554676751962122),
        (ColorRole::Cyan, 1408554769932357762),
        (ColorRole::Magenta, 1408554850115125381),
        (ColorRole::Navy, 1408555035058770070),
        (ColorRole::Teal, 1408554942616309861),
        (ColorRole::Brown, 1408867128060284948),
        (ColorRole::PurpleCatppuccin, 1409257672926302322),
    ];

    pub fn get_role_id(&self) -> Option<u64> {
        Self::ROLE_MAPPINGS
            .iter()
            .find(|(role, _)| role == self)
            .map(|(_, id)| *id)
    }

    pub fn get_all_role_ids() -> Vec<u64> {
        Self::ROLE_MAPPINGS.iter().map(|(_, id)| *id).collect()
    }
}

// ============================================================================
// Command Definition
// ============================================================================

#[derive(CommandModel, CreateCommand, Debug)]
#[command(
    name = "color",
    name_localizations = "color_command_name",
    desc_localizations = "color_command_desc"
)]
pub struct ColorCommand {
    /// Color to get
    color: ColorRole,
}

pub fn color_command_name() -> NameLocalizations {
    NameLocalizations::new([("fr", "couleur")])
}

pub fn color_command_desc() -> DescLocalizations {
    DescLocalizations::new(
        "Grab a shiny color!",
        [("fr", "Pour s'attribuer une jolie couleur")],
    )
}

// ============================================================================
// Command Handler
// ============================================================================

impl ColorCommand {
    pub async fn handle(
        data: CommandData,
        interaction: InteractionCreate,
        bot: Arc<Bot>,
    ) -> Result<()> {
        info!("Processing color command");

        let command =
            Self::from_interaction(data.into()).with_context(|| "Failed to parse command data")?;

        let (user_id, guild_id) = extract_ids(&interaction)?;

        // Remove existing color roles
        let current_color_roles = get_user_color_roles(&bot, user_id, guild_id).await?;
        if !current_color_roles.is_empty() {
            remove_roles(&bot, guild_id, user_id, current_color_roles).await?;
        }

        // Add new color role
        let new_role_id = command
            .color
            .get_role_id()
            .with_context(|| "Invalid color role selected")?;
        add_role(&bot, guild_id, user_id, new_role_id).await?;

        send_response(interaction, bot, "Here's your color!", true).await?;
        Ok(())
    }
}

// ============================================================================
// Helper Functions
// ============================================================================

fn extract_ids(interaction: &InteractionCreate) -> Result<(Id<UserMarker>, Id<GuildMarker>)> {
    let user_id = interaction
        .member
        .as_ref()
        .and_then(|m| m.user.as_ref())
        .map(|u| u.id)
        .with_context(|| "Missing user information")?;

    let guild_id = interaction
        .guild_id
        .with_context(|| "Command must be used in a guild")?;

    Ok((user_id, guild_id))
}

async fn get_user_color_roles(
    ctx: &Arc<Bot>,
    user_id: Id<UserMarker>,
    guild_id: Id<GuildMarker>,
) -> Result<Vec<Id<RoleMarker>>> {
    let user_roles = User::get_roles(Arc::clone(ctx), user_id.get(), guild_id.get()).await?;
    let color_role_ids = ColorRole::get_all_role_ids();

    Ok(user_roles
        .into_iter()
        .filter(|role| color_role_ids.contains(&role.id()))
        .collect())
}

async fn remove_roles(
    ctx: &Arc<Bot>,
    guild_id: Id<GuildMarker>,
    user_id: Id<UserMarker>,
    roles: Vec<Id<RoleMarker>>,
) -> Result<()> {
    for role in roles {
        if let Err(e) = ctx
            .http
            .remove_guild_member_role(guild_id, user_id, role)
            .await
        {
            error!("Failed to remove role {}: {}", role, e);
        }
    }
    Ok(())
}

async fn add_role(
    ctx: &Arc<Bot>,
    guild_id: Id<GuildMarker>,
    user_id: Id<UserMarker>,
    role_id: u64,
) -> Result<()> {
    ctx.http
        .add_guild_member_role(guild_id, user_id, Id::new(role_id))
        .await
        .with_context(|| format!("Failed to add role {}", role_id))?;
    Ok(())
}
