use crate::{game, Bot};
use crate::command::Handle;
use crate::util::{InteractionExt, Response};
use anyhow::Result;
use std::sync::Arc;
use tracing::{error, info};
use twilight_interactions::command::CreateCommand;
use twilight_model::application::interaction;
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
	    info!("play command starting");
       /* if interaction.user_id().await?.get() != 231475499644223489 {
	        return Ok(())
        }*/

	    if interaction.channel_id().await?.get() != 1410302099635306709 {
		    return Ok(())
	    }
		info!("play 1");;
		let user = interaction.user_id().await?;
		info!("play 2");
	    interaction.clone().response().defer(bot.clone()).await?;
	    game::Game::new(bot, interaction, user)?.play().await;
		info!("play command ending");
	    Ok(())
    }
}
