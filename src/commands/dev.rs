use crate::Context;
use crate::commands::{CommandHandler, CommandRunner, send_response};
use crate::user::{RoleLevel, User};
use anyhow::{Context as AnyhowContext, Result};
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::application::interaction::application_command::CommandData;
use twilight_model::gateway::payload::incoming::InteractionCreate;

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "dev", desc = "dev commands")]
pub enum DevCommand {
    #[command(name = "restart")]
    Restart(RestartCommand),
}

impl CommandHandler for DevCommand {
    async fn handle(
        interaction: InteractionCreate,
        data: CommandData,
        ctx: Arc<Context>,
    ) -> Result<()> {
        let command =
            Self::from_interaction(data.into()).with_context(|| "failed to parse command data")?;

        match command {
            Self::Restart(command) => command.run(interaction, ctx).await,
        }
    }
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "restart", desc = "Restart the bot")]
pub struct RestartCommand;

impl CommandRunner for RestartCommand {
    async fn run(&self, interaction: InteractionCreate, ctx: Arc<Context>) -> Result<()> {
        let user_id = interaction
            .member
            .as_ref()
            .and_then(|member| member.user.as_ref())
            .map(|user| user.id.get())
            .unwrap_or(0);

        if User::get_role_level(ctx.clone(), user_id, interaction.guild_id.unwrap().get()).await?
            != RoleLevel::Dev
        {
            return Ok(());
        }

        send_response(interaction, ctx.clone(), "Restarting the bot!", true).await?;

        Ok(())
    }
}
