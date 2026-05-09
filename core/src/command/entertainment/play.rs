use crate::{
    Bot,
    command::Handle,
    game,
    interaction::{InteractionExt, Response},
};
use anyhow::Result;
use std::sync::Arc;
use twilight_interactions::command::CreateCommand;
use twilight_model::{
    application::interaction::application_command::CommandData,
    gateway::payload::incoming::InteractionCreate,
};

#[derive(CreateCommand)]
#[command(name = "play", desc = "Play the raccoon game")]
pub struct Command;

impl Handle for Command {
    async fn handle(
        _command: CommandData,
        interaction: &InteractionCreate,
        bot: &Arc<Bot>,
    ) -> Result<()> {
        /* if interaction.user_id().await?.get() != 231475499644223489 {
            return Ok(())
        }*/

        /*if interaction.channel_id().await?.get() != 1410302099635306709 {
            interaction.clone().response().content("Please use the <@1410302099635306709> \
            channel!").ephemeral
            ().send(bot).await;
            return Ok(())
        }*/

        let user = interaction.user_id().await?;
        interaction.clone().response().defer(bot.clone()).await?;
        game::Game::new(bot, interaction, user)?.play().await;
        Ok(())
    }
}
