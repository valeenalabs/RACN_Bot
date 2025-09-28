use crate::command::Handle;
use crate::util::Response;
use crate::{Bot, EntMsgTy};
use anyhow::{Context, Result, bail};
use std::sync::{Arc, LazyLock};
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::application::interaction::application_command::CommandData;
use twilight_model::gateway::payload::incoming::InteractionCreate;

#[derive(CreateCommand, CommandModel)]
#[command(
    name = "opinion",
    desc = "Raccoonbot gives you his best opinion on the subject"
)]
pub struct Command {
    /// What do you want my opinion on?
    subject: String,
}

impl Handle for Command {
    async fn handle(
        command: CommandData,
        interaction: &InteractionCreate,
        bot: &Arc<Bot>,
    ) -> Result<()> {
        let data = Self::from_interaction(command.into())
            .with_context(|| "Failed to parse command data")?;

        let answer = format!(
            "to the question \"{}\", i'd say {}",
            data.subject,
            bot.entertainment_message(EntMsgTy::Opinion)
        );
        let response = interaction
            .clone()
            .response()
            .content(answer)
            .send(bot)
            .await;
        Ok(response)
    }
}
