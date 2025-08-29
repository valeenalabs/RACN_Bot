use crate::Context;
use crate::commands::send_response;
use crate::user::User;
use anyhow::Context as anyhowContext;
use std::sync::Arc;
use strum::{EnumIter, IntoEnumIterator};
use tracing::{error, info};
use twilight_interactions::command::{
    CommandModel, CommandOption, CreateCommand, CreateOption, DescLocalizations, NameLocalizations,
};
use twilight_model::application::interaction::application_command::CommandData;
use twilight_model::gateway::payload::incoming::InteractionCreate;
use twilight_model::id::Id;
use twilight_model::id::marker::{GuildMarker, RoleMarker, UserMarker};
use twilight_util::snowflake::Snowflake;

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
    pub fn get_role_id(&self) -> Option<u64> {
        match self {
            ColorRole::Red => Some(1408546253314326609),
            ColorRole::Yellow => Some(1408549086537322606),
            ColorRole::Green => Some(1408549153503580161),
            ColorRole::Pink => Some(1408549189134323935),
            ColorRole::Blue => Some(1408549321737109585),
            ColorRole::Black => Some(1408554368655032403),
            ColorRole::White => Some(1408554602114056294),
            ColorRole::Lime => Some(1408554676751962122),
            ColorRole::Cyan => Some(1408554769932357762),
            ColorRole::Magenta => Some(1408554850115125381),
            ColorRole::Navy => Some(1408555035058770070),
            ColorRole::Teal => Some(1408554942616309861),
            ColorRole::Brown => Some(1408867128060284948),
            ColorRole::PurpleCatppuccin => Some(1409257672926302322),
        }
    }
    pub fn get_all_roles_id() -> Vec<u64> {
        ColorRole::iter()
            .filter_map(|color_role| color_role.get_role_id())
            .collect()
    }
}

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

impl ColorCommand {
    pub(crate) async fn handle(
        interaction: InteractionCreate,
        data: CommandData,
        ctx: Arc<Context>,
    ) -> anyhow::Result<()> {
        info!("role command");
        let command = Self::from_interaction(data.into()).with_context(|| {
            "failed to parse \
		command data!"
        })?;

        let user_id = interaction.member.clone().unwrap().user.unwrap().id;
        let guild_id = interaction.guild_id.unwrap();

        let user_roles = User::get_roles(Arc::clone(&ctx), user_id.get(), guild_id.get()).await?;

        let user_color_roles: Vec<_> = user_roles
            .into_iter()
            .filter(|role| ColorRole::get_all_roles_id().contains(&role.id()))
            .collect();

        remove_roles(Arc::clone(&ctx), guild_id, user_id, user_color_roles).await;

        let color = command.color.get_role_id().unwrap();

        add_role(Arc::clone(&ctx), guild_id, user_id, color).await;

        send_response(interaction, ctx, "Here's your color!", true).await?;

        Ok(())
    }
}

async fn remove_roles(
    ctx: Arc<Context>,
    guild_id: Id<GuildMarker>,
    user_id: Id<UserMarker>,
    roles: Vec<Id<RoleMarker>>,
) {
    for role in roles {
        if let Err(e) = ctx
            .http
            .remove_guild_member_role(guild_id, user_id, role)
            .await
        {
            error!("Error while trying to remove role: {e}");
        }
    }
}

async fn add_role(
    ctx: Arc<Context>,
    guild_id: Id<GuildMarker>,
    user_id: Id<UserMarker>,
    role: u64,
) {
    if let Err(e) = ctx
        .http
        .add_guild_member_role(guild_id, user_id, Id::new(role))
        .await
    {
        error!("Error while trying to add role: {e}");
    }
}
