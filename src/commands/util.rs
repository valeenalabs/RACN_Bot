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
#[command(name = "util", desc = "Util Commands")]
pub enum UtilCommand {
	#[command(name = "list")]
	List(ListCommand),
	#[command(name = "fixembed")]
	FixEmbed(FixEmbedCommand),
	#[command(name = "remove-tracker")]
	RemoveTracker(RemoveTrackerCommand),
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "list", desc = "Display random URl(s) from the list of lists")]
pub struct ListCommand;

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "name", desc = "dia linkdesc")]
pub struct FixEmbedCommand;

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "remove-tracker", desc = "To remove trackers from a link")]
pub struct RemoveTrackerCommand;
