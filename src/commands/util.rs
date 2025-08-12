use anyhow::Result;
use twilight_http::Client;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::application::interaction::Interaction;
use twilight_model::http::interaction::{InteractionResponse, InteractionResponseType};
use twilight_util::builder::InteractionResponseDataBuilder;

/// Utility commands
#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "util", desc = "Utility commands")]
pub enum UtilCommand {
	#[command(name = "ping")]
	Ping(PingCommand),
	#[command(name = "info")]
	Info(InfoCommand),
}

impl UtilCommand {
	pub async fn run(&self, interaction: Interaction, client: &Client) -> Result<()> {
		match self {
			Self::Ping(cmd) => cmd.run(interaction, client).await,
			Self::Info(cmd) => cmd.run(interaction, client).await,
		}
	}
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "ping", desc = "Check if the bot is responsive")]
pub struct PingCommand;

impl PingCommand {
	pub async fn run(&self, interaction: Interaction, client: &Client) -> Result<()> {
		let start = std::time::Instant::now();
		let latency = start.elapsed();

		let data = InteractionResponseDataBuilder::new()
			.content(format!("Pong! {}ms", latency.as_millis()));

		let client = client.interaction(interaction.application_id);
		let response = InteractionResponse {
			kind: InteractionResponseType::ChannelMessageWithSource,
			data: Some(data.build()),
		};

		client
			.create_response(interaction.id, &interaction.token, &response)
			.await?;

		Ok(())
	}
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "info", desc = "Show bot information")]
pub struct InfoCommand;

impl InfoCommand {
	pub async fn run(&self, interaction: Interaction, client: &Client) -> Result<()> {
		let client = client.interaction(interaction.application_id);
		let data = InteractionResponseDataBuilder::new()
			.content("Bot info: FMBY v0.1.0")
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
