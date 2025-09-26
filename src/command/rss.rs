use crate::command::Handle;
use crate::{
    Bot,
    command,
    command::rss::add::RssAddCommand,
    command::rss::list::RssListCommand,
    command::rss::remove::RssRemoveCommand,
    user,
    util::InteractionExt,
};
use anyhow::Context;
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::{
    application::interaction::application_command::CommandData,
    gateway::payload::incoming::InteractionCreate,
};

mod add;
mod list;
mod remove;

const NO_ARGS_PROVIDED: &str = "No arguments were provided!";
const NO_FEED_FOUND: &str = "No feed was found!";

#[derive(CreateCommand, CommandModel)]
#[command(name = "_rss", desc = "RSS interaction")]
pub enum Command {
    #[command(name = "add")]
    Add(RssAddCommand),
    #[command(name = "remove")]
    Remove(RssRemoveCommand),
    #[command(name = "list")]
    List(RssListCommand),
}

impl Handle for Command {
    async fn handle(
        command_data: CommandData,
        interaction: &InteractionCreate,
        bot: &Arc<Bot>,
    ) -> anyhow::Result<()> {
        let command = Self::from_interaction(command_data.clone().into()).context(
            "failed to parse command \
		data",
        )?;

        if interaction.user_id()?.get() != 231475499644223489 {
            return Ok(());
        }

        match command {
            Self::Add(cmd) => cmd.handle(interaction, bot).await?,
            Self::Remove(cmd) => cmd.handle(interaction, bot).await?,
            Self::List(cmd) => cmd.handle(interaction, bot).await?,
        }
        Ok(())
    }
}
