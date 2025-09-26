use crate::command::Handle;
use crate::util::{InteractionExt, Response};
use crate::{Bot, game};
use anyhow::Result;
use std::sync::Arc;
use tracing::{error, info};
use twilight_interactions::command::CreateCommand;
use twilight_model::application::interaction::application_command::CommandData;
use twilight_model::gateway::payload::incoming::InteractionCreate;
use twilight_model::id::Id;
use twilight_model::id::marker::ChannelMarker;
use twilight_util::builder::embed::EmbedBuilder;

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

        if interaction.channel_id()? != Id::<ChannelMarker>::new(1410302099635306709) {
            return Ok(());
        }

        let embed = EmbedBuilder::new()
            .description("Valeenaland Game [wip]")
            .build();

        interaction
            .clone()
            .response()
            .embeds([embed])
            .components([game])
            .send(bot)
            .await;

        //   info!("response: {response:?}");
        Ok(())
    }
}
