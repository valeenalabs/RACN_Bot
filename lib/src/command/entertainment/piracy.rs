use crate::util::Response;
use crate::{Bot, command, drama::PiracyDrama};
use anyhow::Context;
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::application::interaction::application_command::CommandData;
use twilight_model::gateway::payload::incoming::InteractionCreate;

#[derive(CreateCommand, CommandModel)]
#[command(name = "piracy", desc = "The original piracy drama")]
pub struct Command;

impl Command {
    pub async fn handle(
        data: CommandData,
        interaction: &InteractionCreate,
        bot: &Arc<Bot>,
    ) -> anyhow::Result<()> {
        let drama = PiracyDrama::generate_drama();

        let response = interaction
            .clone()
            .response()
            .content(drama)
            .send(&bot)
            .await;
        Ok(response)
    }
}
