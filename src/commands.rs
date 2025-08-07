use std::sync::Arc;
use anyhow::{Result, Context, Error};
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::channel::message::MessageFlags;
use twilight_model::application::interaction::{application_command::CommandData, Interaction};
use twilight_model::http::interaction::{InteractionResponse, InteractionResponseType};
use twilight_util::builder::InteractionResponseDataBuilder;

use crate::Context as FmbyContext;

trait SlashCommand {
	async fn execute(&self, interaction: &Interaction, ctx: Arc<FmbyContext>) -> Result<InteractionResponse>;
	fn name(&self) -> &'static str;
	fn description(&self) -> &'static str;
}

trait ResponseBuilder {
	fn ephemeral_message(content: impl Into<String>) -> InteractionResponse;
	fn public_message(context: impl Into<String>) -> InteractionResponse;
}

impl ResponseBuilder for InteractionResponse {
	fn ephemeral_message(content: impl Into<String>) -> InteractionResponse {
		InteractionResponse {
			kind: InteractionResponseType::ChannelMessageWithSource,
			data: Some(
				InteractionResponseDataBuilder::new()
					.content(content.into())
					.flags(twilight_model::channel::message::MessageFlags::EPHEMERAL)
					.build()
			),
		}
	}
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "fmby", desc = "Fmby Commands")]
pub enum FMBYCommand {
	#[command(name = "hello")]
	Hello(FMBYHelloCommand),
}

impl FMBYCommand {
	pub async fn handle(interaction: &Interaction, data: CommandData, ctx: Arc<FmbyContext>) ->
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

impl SlashCommand for FMBYHelloCommand {
	async fn run(&self, interaction: &Interaction, ctx: Arc<FmbyContext>) -> anyhow::Result<()> {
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


