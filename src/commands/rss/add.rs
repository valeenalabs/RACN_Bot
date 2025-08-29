use crate::commands::{send_not_authorized_response, send_response};
use crate::core::event::EventData;
use crate::core::rss::{NewRssFeed, RssManager};
use crate::{Bot, user};
use reqwest::Url;
use std::sync::Arc;
use tracing::error;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::gateway::payload::incoming::InteractionCreate;
use twilight_model::id::Id;
use twilight_model::id::marker::ChannelMarker;

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "add", desc = "Add an RSS feed to the bot")]
#[allow(dead_code)]
pub struct RssAddCommand {
    /// Url of the RSS feed
    url: String,
    /// Name of the RSS feed
    name: String,
    /// Channel to use
    channel: Option<Id<ChannelMarker>>,
}

impl RssAddCommand {
    pub async fn handle(&self, event_data: EventData, inter: InteractionCreate, bot: Arc<Bot>) {
        if !user::is_staff(bot.clone(), event_data.user, event_data.guild).await {
            send_not_authorized_response(bot, inter).await;
            return;
        }

        let url = &self.url;
        if !is_url_valid(url) {
            let _ = send_response(inter, bot, "Feed URL is not valid!", true).await;
            return;
        }

        let channel_id: u64 = if let Some(channel) = self.channel {
            channel.get()
        } else {
            1410302171374813255
        };

        let rss_feed = NewRssFeed::new(
            url.to_string(),
            self.name.to_string(),
            channel_id,
            event_data.guild.get(),
            None,
            event_data.user.get(),
        );

        if let Err(e) = RssManager::new(bot.db_pool.clone())
            .add_feed(rss_feed, &bot.rss_config.clone())
            .await
        {
            send_response(
                inter,
                bot,
                "I encountered an error while adding the rss feed!",
                false,
            )
            .await;
            error!("Error while adding rss feed: {e}")
        } else {
            send_response(inter, bot, "RSS feed added!", false).await;
        }
    }
}

fn is_url_valid(url: &str) -> bool {
    Url::parse(url).is_ok()
}
