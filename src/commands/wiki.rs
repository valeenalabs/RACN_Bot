use std::collections::HashSet;
use crate::commands::{CommandHandler, CommandRunner, send_response, send_embed_response};
use crate::config::UrlCount;
use crate::{Context, database};
use anyhow::{Context as AnyhowContext, Result};
use num_format::{Locale, ToFormattedString};
use std::sync::Arc;
use tracing::info;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::application::interaction::application_command::CommandData;
use twilight_model::channel::message::Embed;
use twilight_model::gateway::payload::incoming::InteractionCreate;
use twilight_util::builder::embed::EmbedBuilder;
use crate::url::wiki_urls::WikiUrl;

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "wiki", desc = "Wiki Commands")]
#[allow(dead_code)]
pub enum WikiCommand {
    #[command(name = "verify-link")]
    VerifyLink(VerifyLinkCommand),
    #[command(name = "search")]
    SearchWiki(SearchWikiCommand),
    #[command(name = "url-count")]
    LinkCounter(LinkCounterCommand),
}

impl CommandHandler for WikiCommand {
    async fn handle(
        interaction: InteractionCreate,
        data: CommandData,
        ctx: Arc<Context>,
    ) -> Result<()> {
        let command =
            Self::from_interaction(data.into()).context("failed to parse command data")?;

        match command {
            Self::VerifyLink(command) => command.run(interaction, ctx).await,
            Self::SearchWiki(command) => command.run(interaction, ctx).await,
            Self::LinkCounter(command) => command.run(interaction, ctx).await,
        }
    }
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(
    name = "validate",
    desc = "Check the validity of a link with an ephemeral answer"
)]
#[allow(dead_code)]
pub struct VerifyLinkCommand;

impl CommandRunner for VerifyLinkCommand {
    async fn run(&self, interaction: InteractionCreate, ctx: Arc<Context>) -> Result<()> {
        let content = "placeholder content";

        send_response(interaction, ctx, content, true).await
    }
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "search", desc = "Search the wiki for a query")]
#[allow(dead_code)]
pub struct SearchWikiCommand {
    /// Search query
    query: String,
}

impl CommandRunner for SearchWikiCommand {
    async fn run(&self, interaction: InteractionCreate, ctx: Arc<Context>) -> Result<()> {
	    let query = self.query.trim();
        let search_results = database::search_wiki_urls_by_name(ctx.clone(), query).await?;
		let embed = Self::search_results_embed(&self.query, search_results).await;

        send_embed_response(interaction, ctx, vec![embed], false).await
    }
}

impl SearchWikiCommand {
	async fn search_results_embed(query: &String, results: HashSet<WikiUrl>) -> Embed {
		let embed_title = format!("Search results for *{}*", query);
		let mut embed_description = String::new();
		if results.is_empty() {
			embed_description = String::from("No results were found!")
		} else {
			embed_description = results
				.iter()
				.take(30)
				.filter_map(|r|
					match (&r.is_starred, r.is_list, r.is_index) {
						(true, false, false) => {
							Some(format!("\
										 {category} => STAR_ICON **[{name}]\
						 		 	   	({url})**",
							             category = r.category,
							             name = r.name,
							             url = r.url))
						}
						(false, true, false) => {
							Some(format!("{category} => LIST_ICON [{name}]({url})", category = r
								.category, name = r.name, url = r.url))
						}
						(false, false, true) => {
							Some(format!("{cat} INDEX_ICON => [{name}]({url})", cat = r.category,
							             name = r.name, url = r.url))
						}
						(false, false, false) => {
							Some(format!("{} => [{}]({})", r.category, r.name, r.url))
						}
						_ => { Some(format!("{} => [{}]({})", r.category, r.name, r.url)) }
					}
				)
				.collect::<Vec<_>>()
				.join("\n");
		}

		let embed = EmbedBuilder::new()
			.title(embed_title)
			.description(embed_description)
			.build();

		embed
	}

}


#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "url-count", desc = "How many URLs are parsed by this bot")]
pub struct LinkCounterCommand;

impl CommandRunner for LinkCounterCommand {
    async fn run(&self, interaction: InteractionCreate, ctx: Arc<Context>) -> Result<()> {
        // Fetches the total of urls
        let count = UrlCount::get_count().await?;

        // Create a String with the total of URLs, with the number formatted
        let content = format!(
            "I am aware of {} total URLs!",
            count.to_formatted_string(&Locale::en)
        );
        send_response(interaction, ctx, content.as_str(), false).await
    }
}
