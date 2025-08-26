use crate::core::rss::{NewRssFeed, RssManager};
use crate::{
    Context,
    commands::{CommandHandler, CommandRunner, send_response},
};
use anyhow::{Context as AnyhowContext, Result};
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CommandOption, CreateCommand};
use twilight_model::application::interaction::application_command::CommandData;
use twilight_model::gateway::payload::incoming::InteractionCreate;
use url::Url;

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "rss", desc = "RSS commands")]
#[allow(dead_code)]
pub enum RssCommand {
    #[command(name = "add")]
    Add(AddFeedCommand),
    #[command(name = "remove")]
    Remove(RemoveFeedCommand),
}

impl CommandHandler for RssCommand {
    async fn handle(
        interaction: InteractionCreate,
        data: CommandData,
        ctx: Arc<Context>,
    ) -> Result<()> {
        let command =
            Self::from_interaction(data.into()).context("failed to parse command data")?;

        match command {
            Self::Add(command) => command.run(interaction, ctx).await,
            Self::Remove(command) => command.run(interaction, ctx).await,
        }
    }
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "add", desc = "Add an RSS feed to the bot")]
#[allow(dead_code)]
pub struct AddFeedCommand {
    /// Url of the RSS feed
    url: String,
    /// Name of the RSS feed
    name: String,
}

impl CommandRunner for AddFeedCommand {
    async fn run(&self, interaction: InteractionCreate, ctx: Arc<Context>) -> Result<()> {
        match Url::parse(self.url.as_str()) {
            Ok(url) => {
                let rss_manager = RssManager::new(ctx.db_pool.clone());
                let rss_feed = NewRssFeed {
                    url: url.to_string(),
                    name: self.name.clone(),
                    channel_id: 1401228302877855744,
                    guild_id: 1378492371989168180,
                    thread_id: None,
                    created_by: interaction.member.clone().unwrap().user.unwrap().id.get(),
                    check_interval_minutes: Some(5),
                };
                rss_manager.add_feed(rss_feed, &ctx.rss_config).await?;
                let answer = format!("Successfully added {} RSS Feed with URL {}", self.name, url);
                send_response(interaction, ctx, &answer, false).await
            }
            Err(e) => {
                send_response(
                    interaction,
                    ctx,
                    "Unable to add RSS feed; URL is not valid!",
                    false,
                )
                .await
            }
        }
    }
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "remove", desc = "Remove an RSS feed from the bot")]
#[allow(dead_code)]
pub struct RemoveFeedCommand;

impl CommandRunner for RemoveFeedCommand {
    async fn run(&self, interaction: InteractionCreate, ctx: Arc<Context>) -> Result<()> {
        send_response(interaction, ctx, "rss removed", true).await
    }
}
