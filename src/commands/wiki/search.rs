use crate::commands::{CommandRunner, send_embed_response};
use crate::url::wiki_urls::WikiUrl;
use crate::{Context, database};
use anyhow::Result;
use std::collections::HashSet;
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::channel::message::Embed;
use twilight_model::gateway::payload::incoming::InteractionCreate;
use twilight_util::builder::embed::EmbedBuilder;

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
    async fn search_results_embed(query: &str, results: HashSet<WikiUrl>) -> Embed {
        let embed_title = format!("Search results for *{}*", query);

        let embed_description = if results.is_empty() {
            "No results were found!".to_string()
        } else {
            results
                .iter()
                .take(30)
                .map(|r| {
                    let (prefix, style) = match (r.is_starred, r.is_list, r.is_index) {
                        (true, false, false) => ("⭐ ", "**"),
                        (false, true, false) => ("↪️ ", "**"),
                        (false, false, true) => ("🌐 ", "**"),
                        _ => ("", ""),
                    };
                    format!(
                        "{} / {} 🔹 {prefix}{style}[{}]({}){style} 🔹",
                        r.category, r.sub_category, r.name, r.url
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        };

        EmbedBuilder::new()
            .title(embed_title)
            .description(embed_description)
            .build()
    }
}