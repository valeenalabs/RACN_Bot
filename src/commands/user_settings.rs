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
#[command(name = "user-settings", desc = "User Config")]
#[allow(dead_code)]
pub enum UserSettingscommand {
	#[command(name = "removal-reply")]
	SetRemovalReply(SetRemovalReplyCommand),
}

impl CommandHandler for UserSettingscommand {
	async fn handle(interaction: Interaction, data: CommandData, client: &Client) -> Result<()> {
        let command = Self::from_interaction(data.into()).context("failed to parse command data")?;

		match command {
			Self::SetRemovalReply(command) => command.run(interaction, client).await,
		}
    }
}
#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "removal-reply", desc = "To enable or disable the bot reply in removal \
channels for your messages")]
#[allow(dead_code)]
pub struct SetRemovalReplyCommand;

impl CommandRunner for SetRemovalReplyCommand {
	async fn run(&self, interaction: Interaction, client: &Client) -> Result<()> {
        let content = "here's some placeholder content";

		send_response(&interaction, client, content, true).await
    }
}
