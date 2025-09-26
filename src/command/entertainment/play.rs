use crate::command::Handle;
use crate::util::Response;
use crate::{Bot, game};
use anyhow::Result;
use std::sync::Arc;
use twilight_interactions::command::CreateCommand;
use twilight_model::application::interaction::application_command::CommandData;
use twilight_model::gateway::payload::incoming::InteractionCreate;

#[derive(CreateCommand)]
#[command(name = "play", desc = "Play the raccoon game")]
pub struct Command;

impl Handle for Command {
    async fn handle(
        command: CommandData,
        interaction: &InteractionCreate,
        bot: &Arc<Bot>,
    ) -> Result<()> {
        let game = game::play(&bot);
        interaction
            .clone()
            .response()
            .embeds([game.0.clone()])
            .components([game.1])
            .send(&bot)
            .await;
        Ok(())
    }
}
