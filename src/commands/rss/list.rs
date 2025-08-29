use crate::Bot;
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::gateway::payload::incoming::InteractionCreate;
use crate::core::event::EventData;

#[derive(CreateCommand, CommandModel)]
#[command(name = "list", desc = "Get the list of RSS feeds")]
pub struct RssListCommand;

impl RssListCommand {
    pub async fn handle(
        &self,
        event_data: EventData,
        interaction: InteractionCreate,
        bot: Arc<Bot>,
    ) -> anyhow::Result<()> {
        Ok(())
    }
}
