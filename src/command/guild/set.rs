use super::*;
use serde::de::value;
use twilight_model::application::interaction::application_command::CommandOptionValue;

#[derive(CreateCommand, CommandModel, Debug)]
#[command(name = "set", desc = "Set")]
pub enum GuildSetSubcommand {
    #[command(name = "name")]
    Name(GuildSetNameSubcommand),
    #[command(name = "description")]
    Description(GuildSetDescriptionSubcommand),
}

impl GuildSetSubcommand {
    pub async fn handle(
        &self,
        cmd_data: CommandData,
        event_data: EventData,
        inter: InteractionCreate,
        bot: Arc<Bot>,
    ) -> Result<()> {
        if !crate::user::is_staff(bot.clone(), event_data.user, event_data.guild).await {
            send_not_authorized_response(bot, inter).await;
            return Ok(());
        }
        // Use the parsed enum variant instead of manually parsing cmd_data
        match self {
            GuildSetSubcommand::Name(name_cmd) => {
                info!("Handling name subcommand");
                name_cmd.handle(event_data, inter, bot).await
            }
            GuildSetSubcommand::Description(desc_cmd) => {
                info!("Handling description subcommand");
                desc_cmd.handle(event_data, inter, bot).await
            }
        }

        Ok(())
    }
}

#[derive(CreateCommand, CommandModel, Debug)]
#[command(name = "name", desc = "Set the name of the guild")]
pub struct GuildSetNameSubcommand {
    /// The new name of the guild
    name: String,
}

impl GuildSetNameSubcommand {
    pub async fn handle(&self, ev_data: EventData, inter: InteractionCreate, bot: Arc<Bot>) {
        if &self.name.len() < &2 {
            send_response(
                inter,
                bot,
                "The Guild Name must make have least 2 characters!",
                true,
            )
            .await;
            return;
        }

        if let Err(e) = bot.http.update_guild(ev_data.guild).name(&self.name).await {
            send_response(
                inter,
                bot,
                "There was an error updating the guild name!",
                true,
            )
            .await;
            error!("There was an error updating the guild name: {e}");
        } else {
            send_response(
                inter,
                bot,
                "The guild name was successfully updated!",
                false,
            )
            .await;
        }
    }
}

#[derive(CreateCommand, CommandModel, Debug)]
#[command(name = "description", desc = "Set the description of the guild")]
pub struct GuildSetDescriptionSubcommand {
    /// The new description of the guild
    description: String,
}

impl GuildSetDescriptionSubcommand {
    pub async fn handle(&self, ev_data: EventData, inter: InteractionCreate, bot: Arc<Bot>) {}
}
