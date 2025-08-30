use crate::commands::rss::add::RssAddCommand;
use crate::commands::rss::list::RssListCommand;
use crate::commands::rss::remove::RssRemoveCommand;
use crate::commands::{send_not_authorized_response, send_response};
use crate::core::event::EventData;
use crate::{Bot, user};
use anyhow::Context;
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::application::interaction::application_command::CommandData;
use twilight_model::gateway::payload::incoming::InteractionCreate;

mod add;
mod list;
mod remove;

const NO_ARGS_PROVIDED: &str = "No arguments were provided!";
const NO_FEED_FOUND: &str = "No feed was found!";

#[derive(CreateCommand, CommandModel)]
#[command(name = "rss", desc = "RSS commands")]
pub enum RssCommand {
    #[command(name = "add")]
    Add(RssAddCommand),
    #[command(name = "remove")]
    Remove(RssRemoveCommand),
    #[command(name = "list")]
    List(RssListCommand),
}

impl RssCommand {
    pub async fn handle(
        cmd_data: CommandData,
        event_data: EventData,
        inter: InteractionCreate,
        bot: Arc<Bot>,
    ) -> anyhow::Result<()> {
        let command = Self::from_interaction(cmd_data.clone().into()).context(
            "failed to parse command \
		data",
        )?;
        if !user::is_staff(
            Arc::clone(&bot),
            inter.author_id().unwrap(),
            event_data.guild,
        )
        .await
        {
	        tracing::info!("user not staff");
            send_not_authorized_response(bot, inter).await;
            return Ok(());
        }

        match command {
            Self::Add(cmd) => cmd.handle(event_data, inter, bot).await,
            Self::Remove(cmd) => cmd.handle(event_data, inter, bot).await,
            Self::List(cmd) => cmd.handle(event_data, inter, bot).await,
        }
        Ok(())
    }
}
