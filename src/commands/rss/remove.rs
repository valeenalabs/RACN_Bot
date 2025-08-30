use crate::commands::{send_embed_response, send_response};
use crate::core::event::EventData;
use crate::core::rss::{RssFeed, RssManager};
use crate::{Bot};
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::channel::message::Embed;
use twilight_model::gateway::payload::incoming::InteractionCreate;
use twilight_util::builder::embed::EmbedBuilder;
use uuid::Uuid;

#[derive(CreateCommand, CommandModel)]
#[command(
    name = "remove",
    desc = "Remove an RSS feed. Provide either the name or the uuid")]
pub struct RssRemoveCommand {
    #[command(desc =  "(optional) Name of the feed")]
    name: Option<String>,
    #[command(desc = "(optional) UUID of the feed")]
    uuid: Option<String>,
}

impl RssRemoveCommand {
    pub async fn handle(
        &self,
        event_data: EventData,
        interaction: InteractionCreate,
        bot: Arc<Bot>,
    ) {
        if self.name.is_none() && self.uuid.is_none() {
            send_response(interaction, bot, super::NO_ARGS_PROVIDED, true).await;
            return;
        }

        let feeds = self.find_valid_feeds(&bot, &event_data).await;

        if feeds.is_empty() {
            send_response(interaction, bot.clone(), super::NO_FEED_FOUND, true).await;
        } else if feeds.len() > 1 {
            let embed = self.create_embed_response(feeds).await;
            send_embed_response(interaction, bot, vec![embed], false).await;
        } else {
	        let _ = RssManager::new(bot.db_pool.clone()).remove_feed(feeds[0].id).await;
            send_response(interaction, bot, "Feed was successfully removed!", true).await;
        }
    }

    async fn find_valid_feeds(&self, bot: &Arc<Bot>, event_data: &EventData) -> Vec<RssFeed> {
        let feed_list = RssManager::new(bot.db_pool.clone())
            .list_feeds(event_data.guild.get())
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
