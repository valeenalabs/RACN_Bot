use crate::commands::{CommandRunner, send_response};
use crate::config::UrlCount;
use crate::Context;
use anyhow::Result;
use num_format::{Locale, ToFormattedString};
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::gateway::payload::incoming::InteractionCreate;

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