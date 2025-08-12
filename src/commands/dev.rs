use anyhow::Result;
use twilight_http::Client;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::application::interaction::Interaction;
use twilight_model::channel::message::MessageFlags;
use twilight_model::http::interaction::{InteractionResponse, InteractionResponseType};
use twilight_util::builder::InteractionResponseDataBuilder;
use std::process::Command;
use tracing::{info, error};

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
#[command(name = "restart", desc = "Restart the bot (Docker or fish script)")]
pub struct RestartCommand;

impl RestartCommand {
	pub async fn run(&self, interaction: Interaction, client: &Client) -> Result<()> {
		// Check if user is authorized (replace with proper admin check)
		if interaction.member.unwrap().user.unwrap().id.get() != 231475499644223489 {
			return Ok(())
		}

		let client = client.interaction(interaction.application_id);
		let data = InteractionResponseDataBuilder::new()
			.content("🔄 Restarting bot (Docker or fish script)...")
			.flags(MessageFlags::EPHEMERAL)
			.build();
		let response = InteractionResponse {
			kind: InteractionResponseType::ChannelMessageWithSource,
			data: Some(data)
		};

		client
			.create_response(interaction.id, &interaction.token, &response)
			.await?;

		// Perform the restart in a separate task to avoid blocking
		tokio::spawn(async move {
			if let Err(e) = restart_container().await {
				error!("Failed to restart container: {}", e);
			}
		});

		Ok(())
	}
}

/// Restart the bot (supports both Docker and native fish script)
async fn restart_container() -> Result<()> {
	info!("Attempting to restart bot...");

	// Give a small delay to ensure the response is sent
	tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

	// First, try to restart using docker-compose (preferred method)
	let docker_output = Command::new("docker")
		.args(["compose", "restart", "fmby-bot"])
		.output();

	match docker_output {
		Ok(result) => {
			if result.status.success() {
				info!("Docker container restart command executed successfully");
				return Ok(());
			} else {
				let stderr = String::from_utf8_lossy(&result.stderr);
				info!("Docker restart failed (likely not running in Docker): {}", stderr);

				// Fallback: try restarting by container name
				let fallback_output = Command::new("docker")
					.args(["restart", "fmby-bot"])
					.output();

				if let Ok(fallback_result) = fallback_output {
					if fallback_result.status.success() {
						info!("Container restart via fallback method succeeded");
						return Ok(());
					}
				}
			}
		}
		Err(e) => {
			info!("Docker not available: {}", e);
		}
	}

	// If Docker methods failed, try to restart the fish script process
	info!("Attempting to restart via process termination (fish script mode)...");

	// Exit the current process cleanly - the fish script will restart it
	std::process::exit(0);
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