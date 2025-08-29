use std::sync::Arc;
use anyhow::Context;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::application::interaction::application_command::CommandData;
use twilight_model::gateway::payload::incoming::InteractionCreate;
use crate::Bot;
use crate::commands::rss::add::RssAddCommand;
use crate::commands::rss::list::RssListCommand;
use crate::commands::rss::remove::RssRemoveCommand;

mod add;
mod list;
mod remove;

#[derive(CreateCommand, CommandModel)]
#[command(name = "rss", desc = "RSS commands")]
pub enum RssCommand {
	#[command(name = "add")]
	Add(RssAddCommand),
	#[command(name = "remove")]
	Remove(RssRemoveCommand),
	#[command(name = "list")]
	List(RssListCommand)
}

impl RssCommand {
	pub async fn handle(data: CommandData, inter: InteractionCreate, bot: Arc<Bot>) ->
	                                                                                anyhow::Result<()> {
		let command = Self::from_interaction(data.into()).context("failed to parse command data")?;

		match command {
			Self::Add(cmd) => cmd.handle(inter, bot).await?,
			Self::Remove(cmd) => cmd.handle(inter, bot).await?,
			Self::List(cmd) => cmd.handle(inter, bot).await?,
		}
		Ok(())
	}
}
