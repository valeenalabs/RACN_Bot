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
#[command(name = "user-settings", desc = "User Config")]
pub enum UserSettingscommand {
	#[command(name = "removal-reply")]
	SetRemovalReply(SetRemovalReplyCommand),
}
#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "removal-reply", desc = "To enable or disable the bot reply in removal \
channels for your messages")]
pub struct SetRemovalReplyCommand;
