use anyhow::{Context, Result};
use twilight_http::Client;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::{
	application::{
		interaction::{
			application_command::CommandData,
			Interaction
		}
	}
};
#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "wiki", desc = "Wiki Commands")]
pub enum WikiCommand {
	#[command(name = "verify-link")]
	VerifyLink(VerifyLinkCommand),
	#[command(name = "search")]
	SearchWiki(SearchWikiCommand),
	#[command(name = "counter")]
	LinkCounter(LinkCounterCommand)
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "validate", desc = "Check the validity of a link with an ephemeral answer")]
pub struct VerifyLinkCommand;

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "search", desc = "desc")]
pub struct SearchWikiCommand;

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "name", desc = "desc")]
pub struct LinkCounterCommand;
