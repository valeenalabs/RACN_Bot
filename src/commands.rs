use anyhow::Context;
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::channel::message::MessageFlags;
use twilight_model::application::interaction::{application_command::CommandData, Interaction};
use twilight_util::builder::InteractionResponseDataBuilder;

use crate::Context as CTX;

trait Command {
	async fn run(&self, interaction: &Interaction, ctx: Arc<CTX>) -> anyhow::Result<()> {
		Ok(())
	}
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "fmby", desc = "Fmby Commands")]
pub enum FMBYCommand {
	#[command(name = "hello")]
	Hello(FMBYHelloCommand),
}

impl FMBYCommand {
	pub async fn handle(interaction: &Interaction, data: CommandData, ctx: Arc<CTX>) ->
	                                                                                anyhow::Result<()> {
		let command = FMBYCommand::from_interaction(data.into()).context("Failed to parse command data!")?;

		match command {
			FMBYCommand::Hello(command) => command.run(interaction, ctx).await,
		}
	}
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "hello", desc = "hello command")]
pub struct FMBYHelloCommand;

impl Command for FMBYHelloCommand {
	async fn run(&self, interaction: &Interaction, ctx: Arc<CTX>) -> anyhow::Result<()> {
		let client = ctx.interaction();
		let data = InteractionResponseDataBuilder::new().content("Here's a message").flags
		(MessageFlags::EPHEMERAL).build();
		Ok(())
	}
}
pub struct FMBYDramaCommand;

impl FMBYDramaCommand {}

pub struct FMBYHelpCommand;

impl FMBYHelpCommand {}

pub struct FMBYSearchCommand;

impl FMBYSearchCommand {}

pub struct FMBYSettingsCommand;

impl FMBYSettingsCommand {}


