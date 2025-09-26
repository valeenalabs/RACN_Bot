use crate::command::Handle;
use crate::util::Response;
use crate::{Bot, game};
use anyhow::Result;
use std::sync::Arc;
use tracing::{error, info};
use twilight_interactions::command::CreateCommand;
use twilight_model::application::interaction::application_command::CommandData;
use twilight_model::gateway::payload::incoming::InteractionCreate;

#[derive(CreateCommand)]
#[command(name = "play", desc = "Play the raccoon game")]
pub struct Command;

impl Handle for Command {
    async fn handle(
        _command: CommandData,
        interaction: &InteractionCreate,
        bot: &Arc<Bot>,
    ) -> Result<()> {
        let game = game::play_command_components();

        interaction
            .clone()
            .response()
            .content("Valeenaland Game [WIP]")
            .components(game)
            .send(bot)
            .await;

        //   info!("response: {response:?}");
        Ok(())
    }
}
