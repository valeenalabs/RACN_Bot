use crate::commands::CommandRunner;
use crate::{Context, commands::CommandHandler};
use anyhow::{Context as AnyhowContext, Result};
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::application::interaction::application_command::CommandData;
use twilight_model::gateway::payload::incoming::InteractionCreate;

pub mod search;
pub mod url_count;
pub mod verify_link;

use search::SearchWikiCommand;
use url_count::LinkCounterCommand;
use verify_link::VerifyLinkCommand;

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "wiki", desc = "Wiki Commands")]
#[allow(dead_code)]
pub enum WikiCommand {
    #[command(name = "verify-link")]
    VerifyLink(VerifyLinkCommand),
    #[command(name = "search")]
    SearchWiki(SearchWikiCommand),
    #[command(name = "url-count")]
    LinkCounter(LinkCounterCommand),
}

impl CommandHandler for WikiCommand {
    async fn handle(
        interaction: InteractionCreate,
        data: CommandData,
        ctx: Arc<Context>,
    ) -> Result<()> {
        let command =
            Self::from_interaction(data.into()).context("failed to parse command data")?;

        match command {
            Self::VerifyLink(command) => command.run(interaction, ctx).await,
            Self::SearchWiki(command) => command.run(interaction, ctx).await,
            Self::LinkCounter(command) => command.run(interaction, ctx).await,
        }
    }
}

