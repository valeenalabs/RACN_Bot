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
	async fn handle(interaction: Interaction, data: CommandData, client: Client) -> Result<()> {
        let command = Self::from_interaction(data.into()).context("failed to parse command data")?;

		match command {
			Self::FixEmbed(command) => command.run(interaction, &client).await,
			Self::List(command) => command.run(interaction, &client).await,
			Self::RemoveTracker(command) => command.run(interaction, &client).await,
		}
    }
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "list", desc = "Display random URl(s) from the list of lists")]
#[allow(dead_code)]
pub struct ListCommand;

impl CommandRunner for ListCommand {
	async fn run(&self, interaction: Interaction, client: &Client) -> Result<()> {
        let content = "placeholder content";

		send_response(&interaction, client, content, true).await
    }
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "fixembed", desc = "dia linkdesc")]
pub struct FixEmbedCommand;

impl CommandRunner for FixEmbedCommand {
	async fn run(&self, interaction: Interaction, client: &Client) -> Result<()> {
        let content = "placeholder content";
		
		send_response(&interaction, client, content, false).await
    }
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "remove-tracker", desc = "To remove trackers from a link")]
pub struct RemoveTrackerCommand;

impl CommandRunner for RemoveTrackerCommand {
	async fn run(&self, interaction: Interaction, client: &Client) -> Result<()> {
        let content = "placeholder content";
		
		send_response(&interaction, client, content, false).await
    }
}
