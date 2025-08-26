pub use crate::Context;
use crate::commands::entertainment::drama::DramaCommand;
use crate::commands::entertainment::wordcloud::WordCloudCommand;
use crate::commands::{CommandHandler, CommandRunner, send_response};
use anyhow::{Context as AnyhowContext, Result};
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::{
    application::interaction::application_command::CommandData,
    gateway::payload::incoming::InteractionCreate,
};

pub mod drama;
pub mod wordcloud;

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "fun", desc = "Fun commands", contexts = "guild")]
#[allow(dead_code)]
pub enum EntertainmentCommand {
    #[command(name = "drama")]
    Drama(DramaCommand),
    #[command(name = "comic")]
    Comic(ComicCommand),
    #[command(name = "wordcloud")]
    WordCloud(WordCloudCommand),
}

impl CommandHandler for EntertainmentCommand {
    async fn handle(
        interaction: InteractionCreate,
        data: CommandData,
        ctx: Arc<Context>,
    ) -> Result<()> {
        let command = Self::from_interaction(data.into()).with_context(|| {
            "failed to parse command \
		data"
        })?;

        match command {
            Self::Drama(command) => command.run(interaction, ctx).await,
            Self::Comic(command) => command.run(interaction, ctx).await,
            Self::WordCloud(command) => command.run(interaction, ctx).await,
        }
    }
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "comic", desc = "desc")]
#[allow(dead_code)]
pub struct ComicCommand;

impl CommandRunner for ComicCommand {
    async fn run(&self, interaction: InteractionCreate, ctx: Arc<Context>) -> Result<()> {
        let content = "go away, i have nothing for you now";
        send_response(interaction, ctx, content, false).await
    }
}
