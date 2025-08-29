use std::sync::Arc;
use anyhow::Context;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::application::interaction::application_command::CommandData;
use twilight_model::gateway::payload::incoming::InteractionCreate;
use crate::Bot;

#[derive(CreateCommand, CommandModel)]
#[command(name = "remove", desc = "Remove an RSS feed")]
pub struct RssRemoveCommand;

impl RssRemoveCommand {
	pub async fn handle(&self, interaction: InteractionCreate, bot: Arc<Bot>) ->
	                                                                                      anyhow::Result<()> {

		Ok(())
	}
}