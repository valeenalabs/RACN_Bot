use super::*;
use crate::command::guild::set::GuildSetSubcommand;
use anyhow::Context;
use twilight_interactions::command::CommandModel;

mod info;
mod set;

#[derive(CreateCommand, CommandModel, Debug)]
#[command(name = "guild", desc = "Guild interaction")]
pub enum GuildCommand {
    #[command(name = "set")]
    Set(GuildSetSubcommand),
}

impl GuildCommand {
    pub async fn handle(
        cmd_data: CommandData,
        event_data: EventData,
        inter: InteractionCreate,
        bot: Arc<Bot>,
    ) -> Result<()> {
        let command = Self::from_interaction(cmd_data.clone().into())
            .context("failed to parse command data")?;

        match &command {
            Self::Set(cmd) => cmd.handle(cmd_data, event_data, inter, bot).await,
        }
    }
}
