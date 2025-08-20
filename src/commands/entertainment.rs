use crate::Context;
use crate::commands::{CommandHandler, CommandRunner, send_response};
use crate::config::PiracyDrama;
use anyhow::{Context as AnyhowContext, Result};
use std::sync::Arc;
use tracing::info;
use twilight_interactions::command::{CommandModel, CommandOption, CreateCommand, CreateOption};
use twilight_model::application::interaction::application_command::CommandData;
use twilight_model::gateway::payload::incoming::InteractionCreate;

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "fun", desc = "Fun commands")]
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

#[derive(Debug, PartialEq, Default, CommandOption, CreateOption)]
enum DramaType {
    #[option(name = "fmhy", value = "fmhy")]
    Fmhy,
    #[default]
    #[option(name = "piracy", value = "piracy")]
    Piracy,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "drama", desc = "drama command")]
#[allow(dead_code)]
pub struct DramaCommand {
    /// Type of drama
    drama_type: DramaType,
}

impl CommandRunner for DramaCommand {
    async fn run(&self, interaction: InteractionCreate, ctx: Arc<Context>) -> Result<()> {
        let data = interaction.data.clone().unwrap();
        info!("{data:?}");
        if self.drama_type == DramaType::Piracy {
            send_response(
                interaction,
                ctx,
                PiracyDrama::generate_drama().as_str(),
                false,
            )
            .await?
        } else if self.drama_type == DramaType::Fmhy {
            send_response(interaction, ctx, "drama", false).await?
        }

        Ok(())
    }
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "comic", desc = "desc")]
#[allow(dead_code)]
pub struct ComicCommand;

impl CommandRunner for ComicCommand {
    async fn run(&self, interaction: InteractionCreate, ctx: Arc<Context>) -> Result<()> {
        let content = "here's your comic";
        send_response(interaction, ctx, content, false).await
    }
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(
    name = "wordcloud",
    desc = "Generate word cloud from channel's message history"
)]
#[allow(dead_code)]
pub struct WordCloudCommand;

impl CommandRunner for WordCloudCommand {
    async fn run(&self, interaction: InteractionCreate, ctx: Arc<Context>) -> Result<()> {
        let content = "heres a wordcloud :D";
        send_response(interaction, ctx, content, false).await
    }
}
