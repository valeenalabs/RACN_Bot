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
#[command(name = "rss", desc = "RSS commands")]
#[allow(dead_code)]
pub enum RssCommand {
	#[command(name = "add")]
	Add(AddFeedCommand),
	#[command(name = "remove")]
	Remove(RemoveFeedCommand),
}

impl CommandHandler for RssCommand {
	async fn handle(interaction: Interaction, data: CommandData, client: Client) -> Result<()> {
        let command = Self::from_interaction(data.into()).context("failed to parse command data")?;

		match command {
			Self::Add(command) => command.run(interaction, &client).await,
			Self::Remove(command) => command.run(interaction, &client).await,
		}
    }
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "add", desc = "Add an RSS feed to the bot")]
#[allow(dead_code)]
pub struct AddFeedCommand;

impl CommandRunner for AddFeedCommand {
	async fn run(&self, interaction: Interaction, client: &Client) -> Result<()> {
        send_response(&interaction, client, "rss added", true).await
    }
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "remove", desc = "Remove an RSS feed from the bot")]
#[allow(dead_code)]
pub struct RemoveFeedCommand;

impl CommandRunner for RemoveFeedCommand {
	async fn run(&self, interaction: Interaction, client: &Client) -> Result<()> {
        send_response(&interaction, client, "rss removed", true).await
    }
}
