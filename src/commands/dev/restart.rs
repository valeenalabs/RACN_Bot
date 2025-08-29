use crate::commands::{send_not_authorized_response, send_response};
use crate::{Bot, user};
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
    pub async fn handle(data: CommandData, inter: InteractionCreate, bot: Arc<Bot>) {
        if !user::is_staff(
            bot.clone(),
            inter.member.clone().unwrap().user.unwrap().id,
            data.guild_id.unwrap(),
        )
        .await
        {
            send_not_authorized_response(bot, inter).await;
            return;
        }

        let _ = send_response(inter, bot, "Restarting!", true).await;
        std::process::exit(0x0100);
    }
}
