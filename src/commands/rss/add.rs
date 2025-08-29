use crate::Bot;
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::gateway::payload::incoming::InteractionCreate;

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "add", desc = "Add an RSS feed to the bot")]
#[allow(dead_code)]
pub struct RssAddCommand {
    /// Url of the RSS feed
    url: String,
    /// Name of the RSS feed
    name: String,
}

impl RssAddCommand {
	pub async fn handle(&self, interaction: InteractionCreate, bot: Arc<Bot>) -> 
	                                                                                      anyhow::Result<()> {

		Ok(())
	}
}
