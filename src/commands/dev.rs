use crate::Context;
use crate::commands::{CommandHandler, CommandRunner, send_response};
use anyhow::{Context as AnyhowContext, Result};
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::application::interaction::application_command::CommandData;
use twilight_model::gateway::payload::incoming::InteractionCreate;

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "dev", desc = "dev commands")]
pub enum DevCommand {
    #[command(name = "refreshdb")]
    RefreshDb(RefreshDbCommand),
}

impl CommandHandler for DevCommand {
    async fn handle(
        interaction: InteractionCreate,
        data: CommandData,
        ctx: std::sync::Arc<crate::Context>,
    ) -> Result<()> {
        let command =
            Self::from_interaction(data.into()).with_context(|| "failed to parse command data")?;

        match command {
            Self::RefreshDb(command) => command.run(interaction, ctx).await,
        }
    }
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "refreshdb", desc = "Manually trigger the wiki urls fetching")]
#[allow(dead_code)]
pub struct RefreshDbCommand;

impl CommandRunner for RefreshDbCommand {
    async fn run(
        &self,
        interaction: InteractionCreate,
        ctx: std::sync::Arc<Context>,
    ) -> Result<()> {
        // Send initial response
        send_response(
            &interaction,
            &ctx.http,
            "🔄 Starting wiki URLs refresh...",
            true,
        )
        .await?;

        // Call the actual wiki URL fetching function in the background
        let ctx_clone = std::sync::Arc::clone(&ctx);
        tokio::spawn(async move { todo!() });

        Ok(())
    }
}
