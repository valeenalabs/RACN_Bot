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
use crate::commands::{send_response, CommandHandler, CommandRunner};

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "fun", desc = "Fun commands")]
#[allow(dead_code)]
pub enum EntertainmentCommand {
	#[command(name = "drama")]
	Drama(DramaCommand),
	#[command(name = "comic")]
	Comic(ComicCommand),
	#[command(name = "wordcloud")]
	WordCloud(WordCloudCommand),
}

impl CommandHandler for  EntertainmentCommand {
	 async fn handle(interaction: Interaction, data: CommandData, client: Client) -> Result<
		 ()> {
		let command = Self::from_interaction(data.into()).context("failed to \
		parse command data")?;

		match command {
			Self::Drama(command) => command.run(interaction, &client).await,
			Self::Comic(command) => command.run(interaction, &client).await,
			Self::WordCloud(command) => command.run(interaction, &client).await,
		}
	}
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "drama", desc = "drama command")]
#[allow(dead_code)]
pub struct DramaCommand;

impl CommandRunner for DramaCommand {
	async fn run(&self, interaction: Interaction, client: &Client) -> Result<()> {
		let content = "Here's some drama!";
		send_response(&interaction, client, content, false).await
	}
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "comic", desc = "desc")]
#[allow(dead_code)]
pub struct ComicCommand;

impl CommandRunner for ComicCommand {
	async fn run(&self, interaction: Interaction, client: &Client) -> Result<()> {
		let content = "here's your comic";
		send_response(&interaction, client, content, false).await
	}
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "wordcloud", desc = "Generate word cloud from channel's message history")]
#[allow(dead_code)]
pub struct WordCloudCommand;

impl CommandRunner for WordCloudCommand {
	async fn run(&self, interaction: Interaction, client: &Client) -> Result<()> {
		let content = "heres a wordcloud :D";
		send_response(&interaction, client, content, false).await
	}
}
