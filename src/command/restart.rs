use crate::{
    Bot, command,
    core::event::{EventData, InteractionExt},
    user,
};
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::{
    application::interaction::application_command::CommandData,
    gateway::payload::incoming::InteractionCreate,
};

#[derive(CreateCommand, CommandModel)]
#[command(name = "restart", desc = "Restart the bot")]
pub struct RestartCommand;

impl RestartCommand {
    pub async fn handle(
        command_data: CommandData,
        interaction: InteractionCreate,
        bot: Arc<Bot>,
    ) -> anyhow::Result<()> {
        if !user::is_staff(bot.clone(), interaction.user_id()?, interaction.guild_id()?).await {
            command::send_not_authorized_response(bot, interaction).await;
            return Ok(());
        }

        command::send_response(interaction, bot, "Restarting!", true).await;
        std::process::exit(0x0100);
    }
}
