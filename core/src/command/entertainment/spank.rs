use crate::Bot;
use crate::util::interaction::{InteractionExt, Response};
use anyhow::{Context, Result};
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::{
    application::interaction::application_command::CommandData,
    gateway::payload::incoming::InteractionCreate,
    id::Id,
    id::marker::UserMarker,
};

#[derive(CreateCommand, CommandModel)]
#[command(name = "spank", desc = "Spank someone!")]
pub struct Command {
    /// Who do you wanna spank?
    target: Option<Id<UserMarker>>,
}

impl Command {
    pub async fn handle(
        data: CommandData,
        interaction: &InteractionCreate,
        bot: &Arc<Bot>,
    ) -> Result<()> {
        let command =
            Self::from_interaction(data.into()).with_context(|| "Failed to parse command data")?;

        let user_id = interaction.user_id().await?;
        let message = match command.target {
            None => spank_themselves_message(user_id),
            Some(_t) => spank_target_message(user_id, command.target.unwrap()),
        };

        let response = interaction
            .clone()
            .response()
            .content(message)
            .send(bot)
            .await;
        Ok(response)
    }
}

fn spank_themselves_message(user_id: Id<UserMarker>) -> String {
    format!("<@{user_id}> spanks themselves! ... yeah, that's odd, I know!")
}

fn spank_target_message(user_id: Id<UserMarker>, target: Id<UserMarker>) -> String {
    format!("<@{user_id}> spanks <@{target}>'s real hard!")
}
