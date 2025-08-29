use crate::Bot;
use crate::commands::send_response;
use crate::core::drama::PiracyDrama;
use anyhow::Context;
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::application::interaction::application_command::CommandData;
use twilight_model::gateway::payload::incoming::InteractionCreate;

#[derive(CreateCommand, CommandModel)]
#[command(name = "piracy", desc = "The original piracy drama")]
pub struct PiracyCommand;

impl PiracyCommand {
    pub async fn handle(
        data: CommandData,
        interaction: InteractionCreate,
        ctx: Arc<Bot>,
    ) -> anyhow::Result<()> {
        // Send the response
        send_response(
            interaction,
            ctx,
            PiracyDrama::generate_drama().as_str(),
            false,
        )
        .await?;
        Ok(())
    }
}
