use crate::Context;
use crate::commands::{send_response};
use crate::config::PiracyDrama;
use anyhow::Result;
use std::sync::Arc;
use confique::Config;
#[allow(unused_imports)]
use tracing::info;
use twilight_interactions::command::{
    CommandModel, CreateCommand
};
use twilight_model::gateway::payload::incoming::InteractionCreate;
use crate::drama_generator::{BoringDrama};


#[derive(CommandModel, CreateCommand)]
#[command(name = "drama", desc = "Some juicy drama...")]
pub struct DramaCommand;

impl DramaCommand {
	pub async fn handle(interaction: InteractionCreate, ctx: Arc<Context>) -> Result<()> {
		let drama = BoringDrama::generate_drama();

		send_response(interaction, ctx, drama.as_str(), false).await?;
		Ok(())
	}
}

#[derive(CommandModel, CreateCommand)]
#[command(name = "piracy", desc = "The good old original piracy drama!")]
pub struct PiracyDramaCommand;

impl PiracyDramaCommand {
	pub async fn handle(interaction: InteractionCreate, ctx: Arc<Context>) -> Result<()> {
		send_response(
			interaction,
			ctx,
			PiracyDrama::generate_drama().as_str(),
			false,
		).await?;

		Ok(())
	}
}

#[derive(CommandModel, CreateCommand)]
#[command(name = "roast", desc = "Some peanuts freshly roasted")]
pub struct RoastCommand;

#[derive(Config)]
struct Roast {
	phrases: Vec<String>,
}

impl RoastCommand {
	pub async fn handle(interaction: InteractionCreate, ctx: Arc<Context>) -> Result<()> {
		let roast = Roast::from_file("config/drama/new_drama.toml")?;
		let rand = fastrand::usize(..roast.phrases.len());

		send_response(interaction, ctx, roast.phrases[rand].as_str(), false).await?;

		Ok(())
	}
}


