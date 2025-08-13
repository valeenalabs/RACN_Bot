use anyhow::{Context, Result};
use twilight_http::Client;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::{
	application::{
		interaction::{
			application_command::CommandData,
			Interaction
		}
	}
};
use crate::commands::{send_response, CommandHandler, CommandRunner};

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "wiki", desc = "Wiki Commands")]
#[allow(dead_code)]
pub enum WikiCommand {
	#[command(name = "verify-link")]
	VerifyLink(VerifyLinkCommand),
	#[command(name = "search")]
	SearchWiki(SearchWikiCommand),
	#[command(name = "counter")]
	LinkCounter(LinkCounterCommand)
}

impl CommandHandler for WikiCommand {
	async fn handle(interaction: Interaction, data: CommandData, client: Client) -> Result<()> {
        let command = Self::from_interaction(data.into()).context("failed to parse command data")?;

		match command {
			Self::VerifyLink(command) => command.run(interaction, &client).await,
			Self::SearchWiki(command) => command.run(interaction, &client).await,
			Self::LinkCounter(command ) => command.run(interaction, &client).await
		}
    }
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "validate", desc = "Check the validity of a link with an ephemeral answer")]
#[allow(dead_code)]
pub struct VerifyLinkCommand;

impl CommandRunner for VerifyLinkCommand {
	async fn run(&self, interaction: Interaction, client: &Client) -> Result<()> {
        let content = "placeholder content";

		send_response(&interaction, client, content, true).await
    }
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "search", desc = "desc")]
#[allow(dead_code)]
pub struct SearchWikiCommand;

impl CommandRunner for SearchWikiCommand {
	async fn run(&self, interaction: Interaction, client: &Client) -> Result<()> {
        let content = "placeholder content";

		send_response(&interaction, client, content, false).await
    }
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "name", desc = "desc")]
#[allow(dead_code)]
pub struct LinkCounterCommand;

impl CommandRunner for LinkCounterCommand {
	async fn run(&self, interaction: Interaction, client: &Client) -> Result<()> {
        let content = "placeholder content";

		send_response(&interaction, client, content, false).await
    }
}
