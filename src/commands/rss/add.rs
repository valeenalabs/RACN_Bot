use crate::Bot;
use std::sync::Arc;
use reqwest::Url;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::gateway::payload::incoming::InteractionCreate;
use twilight_model::id::Id;
use twilight_model::id::marker::ChannelMarker;
use crate::commands::send_response;
use crate::core::event::EventData;
use crate::core::rss::{NewRssFeed, RssManager};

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
    pub async fn handle(
        &self,
        event_data: EventData,
        interaction: InteractionCreate,
        bot: Arc<Bot>,
    ) -> anyhow::Result<()> {
	    let url = &self.url;
	    if !is_url_valid(url) {
		    send_response(interaction, bot, "Feed URL is not valid!", true).await?;
		    return Ok(())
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

	    RssManager::new(bot.db_pool.clone()).add_feed(rss_feed, &bot.rss_config.clone()).await?;

        Ok(())
    }
}

fn is_url_valid(url: &str) -> bool {
	Url::parse(url).is_ok()
}


