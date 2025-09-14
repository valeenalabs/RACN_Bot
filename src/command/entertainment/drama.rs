use crate::{Bot, command, core};
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::application::interaction::application_command::CommandData;
use twilight_model::gateway::payload::incoming::InteractionCreate;

impl super::DramaCommand {
    pub async fn handle(_data: CommandData, interaction: InteractionCreate, ctx: Arc<Bot>) {
        let drama = core::drama::DramaGenerator::generate_drama();

        command::send_response(interaction, ctx, drama.as_str(), false).await;
    }
}
