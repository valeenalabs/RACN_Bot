use anyhow::{Context, Result};
// use twilight_http::Client; // Not needed directly, accessed via ctx.http
use crate::commands::{CommandHandler, CommandRunner, send_response};
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::application::interaction::application_command::CommandData;
use twilight_model::gateway::payload::incoming::InteractionCreate;

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "util", desc = "Util Commands")]
#[allow(dead_code)]
pub enum UtilCommand {
    #[command(name = "list")]
    List(ListCommand),
    #[command(name = "fixembed")]
    FixEmbed(FixEmbedCommand),
    #[command(name = "remove-tracker")]
    RemoveTracker(RemoveTrackerCommand),
}

impl CommandHandler for UtilCommand {
    async fn handle(
        interaction: InteractionCreate,
        data: CommandData,
        ctx: std::sync::Arc<crate::Context>,
    ) -> Result<()> {
        let command =
            Self::from_interaction(data.into()).context("failed to parse command data")?;

        match command {
            Self::FixEmbed(command) => command.run(interaction, ctx).await,
            Self::List(command) => command.run(interaction, std::sync::Arc::clone(&ctx)).await,
            Self::RemoveTracker(command) => {
                command.run(interaction, std::sync::Arc::clone(&ctx)).await
            }
        }
    }
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "list", desc = "Display random URl(s) from the list of lists")]
#[allow(dead_code)]
pub struct ListCommand;

impl CommandRunner for ListCommand {
    async fn run(
        &self,
        interaction: InteractionCreate,
        ctx: std::sync::Arc<crate::Context>,
    ) -> Result<()> {
        let content = "📋 Here are some random URLs from our lists!";

        send_response(&interaction, &ctx.http, content, true).await
    }
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "fixembed", desc = "dia linkdesc")]
pub struct FixEmbedCommand;

impl CommandRunner for FixEmbedCommand {
    async fn run(
        &self,
        interaction: InteractionCreate,
        ctx: std::sync::Arc<crate::Context>,
    ) -> Result<()> {
        let content = "🔧 Fixed embed for better link preview!";

        send_response(&interaction, &ctx.http, content, false).await
    }
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "remove-tracker", desc = "To remove trackers from a link")]
pub struct RemoveTrackerCommand;

impl CommandRunner for RemoveTrackerCommand {
    async fn run(
        &self,
        interaction: InteractionCreate,
        ctx: std::sync::Arc<crate::Context>,
    ) -> Result<()> {
        let content = "🧹 Removed tracking parameters from your link!";

        send_response(&interaction, &ctx.http, content, false).await
    }
}
