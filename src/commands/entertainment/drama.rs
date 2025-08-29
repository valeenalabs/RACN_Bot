use crate::{Bot, commands::send_response, core};
use anyhow::{Context, Result};
use std::sync::Arc;
#[allow(unused_imports)]
use tracing::info;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::application::interaction::application_command::CommandData;
use twilight_model::gateway::payload::incoming::InteractionCreate;

#[derive(CommandModel, CreateCommand)]
#[command(name = "drama", desc = "Some juicy drama...")]
pub struct DramaCommand;

impl DramaCommand {
    pub async fn handle(
        data: CommandData,
        interaction: InteractionCreate,
        ctx: Arc<Bot>,
    ) -> Result<()> {
	    let command =
		    Self::from_interaction(data.into()).with_context(|| "Failed to parse command data")?;
        let drama = core::drama::DramaGenerator::generate_drama();

        send_response(interaction, ctx, drama.as_str(), false).await?;
        Ok(())
    }
}
