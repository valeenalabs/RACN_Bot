use crate::command::Handle;
use crate::util::Response;
use crate::{Bot, command, user, util::InteractionExt};
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::{
    application::interaction::application_command::CommandData,
    gateway::payload::incoming::InteractionCreate,
};

#[derive(CreateCommand, CommandModel)]
#[command(name = "restart", desc = "Restart the bot")]
pub struct RestartCommand;

impl Handle for RestartCommand {
    async fn handle(
        _command_data: CommandData,
        interaction: &InteractionCreate,
        bot: &Arc<Bot>,
    ) -> anyhow::Result<()> {
        if interaction.user_id().await?.get() != 231475499644223489 {
            return Ok(());
        }

        interaction
            .clone()
            .response()
            .content("Restarting!")
            .ephemeral()
            .send(&bot)
            .await;
        std::process::exit(0x0100);
    }
}
