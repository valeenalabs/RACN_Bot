use anyhow::Result;
use twilight_http::Client;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::application::interaction::Interaction;
use twilight_model::http::interaction::{InteractionResponse, InteractionResponseType};
use twilight_util::builder::InteractionResponseDataBuilder;
use crate::drama::DramaConfig;
use std::sync::Arc;

/// Fun/entertainment commands
#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "fun", desc = "Fun and entertainment commands")]
pub enum FunCommand {
	#[command(name = "drama")]
	Drama(DramaCommand),
	#[command(name = "meme")]
	Meme(MemeCommand),
}

impl FunCommand {
	pub async fn run(&self, interaction: Interaction, client: &Client, ctx: Arc<crate::context::Context>) -> Result<()> {
		match self {
			Self::Drama(cmd) => cmd.run(interaction, client, ctx).await,
			Self::Meme(cmd) => cmd.run(interaction, client, ctx).await,
		}
	}
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "drama", desc = "Generate some community drama")]
pub struct DramaCommand;

impl DramaCommand {
	pub async fn run(&self, interaction: Interaction, client: &Client, _ctx: Arc<crate::context::Context>) -> Result<()> {
		let client = client.interaction(interaction.application_id);

		let drama_text = match DramaConfig::load() {
			Ok(config) => {
				match config.generate_drama() {
					Ok(drama) => format!("🎭 **Drama Alert!**\n\n{}", drama),
					Err(e) => {
						tracing::error!("Failed to generate drama: {}", e);
						"🎭 Failed to generate drama! The drama machine is broken.".to_string()
					}
				}
			},
			Err(e) => {
				tracing::error!("Failed to load drama config: {}", e);
				"🎭 Drama config not found! No drama to report.".to_string()
			}
		};

		let data = InteractionResponseDataBuilder::new()
			.content(drama_text)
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
#[command(name = "meme", desc = "Get a random meme")]
pub struct MemeCommand;

impl MemeCommand {
	pub async fn run(&self, interaction: Interaction, client: &Client, _ctx: Arc<crate::context::Context>) -> Result<()> {
		let client = client.interaction(interaction.application_id);
		let data = InteractionResponseDataBuilder::new()
			.content("😂 Here's your meme! (placeholder)")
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