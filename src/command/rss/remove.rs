use crate::{
    Bot,
    rss::{RssFeed, RssManager},
    util::InteractionExt,
    util::Response,
};
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::{channel::message::Embed, gateway::payload::incoming::InteractionCreate};
use twilight_util::builder::embed::EmbedBuilder;
use uuid::Uuid;

#[derive(CreateCommand, CommandModel)]
#[command(
    name = "remove",
    desc = "Remove an RSS feed. Provide either the name or the uuid"
)]
pub struct RssRemoveCommand {
    #[command(desc = "(optional) Name of the feed")]
    name: Option<String>,
    #[command(desc = "(optional) UUID of the feed")]
    uuid: Option<String>,
}

impl RssRemoveCommand {
    pub async fn handle(
        &self,
        interaction: &InteractionCreate,
        bot: &Arc<Bot>,
    ) -> anyhow::Result<()> {
        let guild_id = interaction.guild_id()?;

        // If no arguments were provided
        if self.name.is_none() && self.uuid.is_none() {
            let response = interaction
                .clone()
                .response()
                .content(super::NO_ARGS_PROVIDED)
                .send(bot)
                .await;
            return Ok(response);
        }

        // Will try to find the relevant feeds
        let feeds = self.find_valid_feeds(bot, guild_id.get()).await;

        // If no feeds were found, send an error esponse
        if feeds.is_empty() {
            let response = interaction
                .clone()
                .response()
                .content(super::NO_FEED_FOUND)
                .send(bot)
                .await;
            Ok(response)

        // If more than one feeds were found
        } else if feeds.len() > 1 {
            let embed = self.create_embed_response(feeds).await;
            let response = interaction
                .clone()
                .response()
                .embeds([embed])
                .send(bot)
                .await;
            Ok(response)

        // If the operation was successful
        } else {
            RssManager::new(bot.db_pool.clone())
                .remove_feed(feeds[0].id)
                .await?;
            let response = interaction
                .clone()
                .response()
                .content("The feed was successfully removed!")
                .send(bot)
                .await;

            Ok(response)
        }
    }

    async fn find_valid_feeds(&self, bot: &Arc<Bot>, guild_id: u64) -> Vec<RssFeed> {
        let feed_list = RssManager::new(bot.db_pool.clone())
            .list_guild_feeds(guild_id)
            .await
            .unwrap();

        feed_list
            .into_iter()
            .filter(|f| {
                f.name == self.name.clone().unwrap_or_default()
                    || f.id
                        == self
                            .uuid
                            .clone()
                            .unwrap_or_default()
                            .parse::<Uuid>()
                            .unwrap_or_default()
            })
            .collect::<Vec<_>>()
    }

    async fn create_embed_response(&self, feeds: Vec<RssFeed>) -> Embed {
        let entries: String = feeds
            .iter()
            .map(|f| format!("Name: {}, url: {}, id: {}", f.name, f.url, f.id))
            .collect::<Vec<_>>()
            .join("\n");

        EmbedBuilder::new()
            .title(String::from("Multiple RSS feeds found!"))
            .description(entries)
            .build()
    }
}
