use crate::Bot;
use crate::command::Handle;
use crate::util::interaction::Response;
use anyhow::Context;
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::application::interaction::application_command::CommandData;
use twilight_model::gateway::payload::incoming::InteractionCreate;

#[derive(CreateCommand, CommandModel)]
#[command(name = "choice", desc = "the bot make a choice for you")]
pub struct Command {
    /// choices to make, separated by space
    choices: String,
}

impl Handle for Command {
    async fn handle(
        command: CommandData,
        interaction: &InteractionCreate,
        bot: &Arc<Bot>,
    ) -> anyhow::Result<()> {
        let data = Self::from_interaction(command.into())
            .with_context(|| "Failed to parse command data")?;

        let choices = &mut data.choices.split_whitespace().collect::<Vec<_>>();

        fastrand::shuffle(choices);
        let choice = fastrand::choice(choices).unwrap();

        let response = interaction
            .clone()
            .response()
            .content(format!("I chose: {choice}"))
            .send(bot)
            .await;

        Ok(response)
    }
}
