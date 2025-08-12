use anyhow::Result;
use twilight_http::Client;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::application::interaction::Interaction;
use twilight_model::channel::message::MessageFlags;
use twilight_model::http::interaction::{InteractionResponse, InteractionResponseType};
use twilight_util::builder::InteractionResponseDataBuilder;

/// Development/admin commands
#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "dev", desc = "Development and admin commands")]
pub enum DevCommand {
	#[command(name = "restart")]
	Restart(RestartCommand),
	#[command(name = "refreshdb")]
	RefreshDb(RefreshDbCommand),
}

impl DevCommand {
	pub async fn run(&self, interaction: Interaction, client: &Client) -> Result<()> {
		match self {
			Self::Restart(cmd) => cmd.run(interaction, client).await,
			Self::RefreshDb(cmd) => cmd.run(interaction, client).await,
		}
	}
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "restart", desc = "Restart the bot")]
pub struct RestartCommand;

impl RestartCommand {
	pub async fn run(&self, interaction: Interaction, client: &Client) -> Result<()> {
		if interaction.member.unwrap().user.unwrap().id.get() != 231475499644223489 {
			return Ok(())
		}

		let client = client.interaction(interaction.application_id);
		let data = InteractionResponseDataBuilder::new()
			.content("Restarting...")
			.flags(MessageFlags::EPHEMERAL)
			.build();
		let response = InteractionResponse {
			kind: InteractionResponseType::ChannelMessageWithSource,
			data: Some(data)
		};

		client
			.create_response(interaction.id, &interaction.token, &response)
			.await?;

		Ok(())
	}
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "refreshdb", desc = "Refresh database")]
pub struct RefreshDbCommand;

impl RefreshDbCommand {
	pub async fn run(&self, interaction: Interaction, client: &Client) -> Result<()> {
		let client = client.interaction(interaction.application_id);
		let data = InteractionResponseDataBuilder::new()
			.content("Database refreshed!")
			.flags(MessageFlags::EPHEMERAL)
			.build();
		let response = InteractionResponse {
			kind: InteractionResponseType::ChannelMessageWithSource,
			data: Some(data)
		};

		client
			.create_response(interaction.id, &interaction.token, &response)
			.await?;

		Ok(())
	}
}