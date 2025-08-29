use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::gateway::payload::incoming::InteractionCreate;
use anyhow::Result;
use crate::commands::send_response;
use crate::Context;
use crate::core::rss::{NewRssFeed, RssManager};

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "add", desc = "Add an RSS feed to the bot")]
#[allow(dead_code)]
pub struct AddFeedCommand {
	/// Url of the RSS feed
	url: String,
	/// Name of the RSS feed
	name: String,
}
