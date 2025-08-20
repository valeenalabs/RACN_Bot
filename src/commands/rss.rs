use crate::{
    Context,
    commands::{CommandHandler, CommandRunner, send_response},
};
use anyhow::{Context as AnyhowContext, Result};
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::application::interaction::application_command::CommandData;
use twilight_model::gateway::payload::incoming::InteractionCreate;

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "rss", desc = "RSS commands")]
#[allow(dead_code)]
pub enum RssCommand {
    #[command(name = "add")]
    Add(AddFeedCommand),
    #[command(name = "remove")]
    Remove(RemoveFeedCommand),
}

impl CommandHandler for RssCommand {
    async fn handle(
        interaction: InteractionCreate,
        data: CommandData,
        ctx: Arc<Context>,
    ) -> Result<()> {
        let command =
            Self::from_interaction(data.into()).context("failed to parse command data")?;

        match command {
            Self::Add(command) => command.run(interaction, ctx).await,
            Self::Remove(command) => command.run(interaction, ctx).await,
        }
    }
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "add", desc = "Add an RSS feed to the bot")]
#[allow(dead_code)]
pub struct AddFeedCommand;

impl CommandRunner for AddFeedCommand {
    async fn run(&self, interaction: InteractionCreate, ctx: Arc<Context>) -> Result<()> {
        send_response(interaction, ctx, "rss added", true).await
    }
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "remove", desc = "Remove an RSS feed from the bot")]
#[allow(dead_code)]
pub struct RemoveFeedCommand;

impl CommandRunner for RemoveFeedCommand {
    async fn run(&self, interaction: InteractionCreate, ctx: Arc<Context>) -> Result<()> {
        send_response(interaction, ctx, "rss removed", true).await
    }
}
