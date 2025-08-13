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
#[command(name = "dev", desc = "dev commands")]
pub enum DevCommand {
	#[command(name = "refreshdb")]
	RefreshDb(RefreshDbCommand)
}

impl CommandHandler for DevCommand {
	async fn handle(interaction: Interaction, data: CommandData, client: Client) -> Result<()> {
		let command = Self::from_interaction(data.into()).context("failed to parase command data")?;

		match command {
			Self::RefreshDb(command) => command.run(interaction, &client).await,
		}
	}
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "refreshdb", desc = "Manually trigger the wiki urls fetching")]
#[allow(dead_code)]
pub struct RefreshDbCommand;

impl CommandRunner for RefreshDbCommand {
	async fn run(&self, interaction: Interaction, client: &Client) -> Result<()> {
        let content = "refresh db";
		send_response(&interaction, client, content, true).await
    }
}
