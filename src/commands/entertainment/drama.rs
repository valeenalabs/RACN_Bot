use crate::{Bot, commands, core};
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::application::interaction::application_command::CommandData;
use twilight_model::gateway::payload::incoming::InteractionCreate;

#[derive(CommandModel, CreateCommand)]
#[command(name = "drama", desc = "Some juicy drama...")]
pub struct DramaCommand;

impl DramaCommand {
    pub async fn handle(
        _data: CommandData,
        interaction: InteractionCreate,
        ctx: Arc<Bot>,
    ) -> anyhow::Result<()> {
        let drama = core::drama::DramaGenerator::generate_drama();

        commands::send_response(interaction, ctx, drama.as_str(), false).await?;
        Ok(())
    }
}
