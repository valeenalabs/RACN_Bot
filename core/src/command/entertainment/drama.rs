use crate::util::interaction::Response;
use crate::{Bot, drama};
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::application::interaction::application_command::CommandData;
use twilight_model::gateway::payload::incoming::InteractionCreate;

#[derive(CommandModel, CreateCommand)]
#[command(name = "drama", desc = "Some juicy drama...")]
pub struct Command;

impl Command {
    pub async fn handle(
        _data: CommandData,
        interaction: &InteractionCreate,
        bot: &Arc<Bot>,
    ) -> anyhow::Result<()> {
        let drama = drama::DramaGenerator::generate_drama();

        let response = interaction
            .clone()
            .response()
            .content(drama)
            .send(bot)
            .await;

        Ok(response)
    }
}
