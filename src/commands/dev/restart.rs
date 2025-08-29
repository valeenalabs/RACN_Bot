use crate::Bot;
use std::sync::Arc;
use anyhow::Context;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::application::interaction::Interaction;
use twilight_model::application::interaction::application_command::CommandData;
use twilight_model::gateway::payload::incoming::InteractionCreate;

#[derive(CreateCommand, CommandModel)]
#[command(name = "restart", desc = "Restart the bot")]
pub struct RestartCommand;

impl RestartCommand {
    async fn handle(
        data: CommandData,
        interaction: InteractionCreate,
        ctx: Arc<Bot>,
    ) -> anyhow::Result<()> {
	    let command =
		    Self::from_interaction(data.into()).with_context(|| "Failed to parse command data")?;
        Ok(())
    }
}
