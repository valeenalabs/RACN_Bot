use crate::Bot;
use std::sync::Arc;
use anyhow::Context;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::application::interaction::application_command::CommandData;
use twilight_model::gateway::payload::incoming::InteractionCreate;

#[derive(CreateCommand, CommandModel)]
#[command(name = "roast", desc = "Some juicy roast delivered to you")]
pub struct RoastCommand;

impl RoastCommand {
    pub async fn handle(
        data: CommandData,
        interaction: InteractionCreate,
        ctx: Arc<Bot>,
    ) -> anyhow::Result<()> {
	    let command =
		    Self::from_interaction(data.into()).with_context(|| "Failed to parse command data")?;
        Ok(())
    }
}
