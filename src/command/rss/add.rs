use crate::{
    Bot, command,
    core::rss::{NewRssFeed, RssManager},
    helper::interaction::InteractionExt,
    user,
};
use anyhow::{Result, bail};
use reqwest::Url;
use std::sync::Arc;
use tokio::sync::BarrierWaitResult;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::{
    gateway::payload::incoming::InteractionCreate, id::Id, id::marker::ChannelMarker,
};
use crate::helper::interaction::Response;

#[derive(CommandModel, CreateCommand)]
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
        interaction: InteractionCreate,
        bot: Arc<Bot>,
    ) -> Result<()> {
        let user_id = interaction.user_id()?;
        let guild_id = interaction.guild_id()?;

        if !user::is_staff(bot.clone(), user_id, guild_id).await {
            command::send_not_authorized_response(bot, interaction).await;
            return Ok(());
        }

        let url = &self.url;
        if !is_url_valid(url) {
	        interaction
		        .response()
		        .content(String::from("ERROR: Feed URL is not valid!"))
		        .send(bot)
		        .await;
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
            guild_id.get(),
            None,
            user_id.get(),
        );

        if let Err(e) = RssManager::new(bot.db_pool.clone())
            .add_feed(rss_feed, &bot.rss_config.clone())
            .await
        {
            command::send_response(
                interaction,
                bot,
                "I encountered an error while adding the rss feed!",
                false,
            )
            .await;
            bail!("Error while adding rss feed: {e}")
        } else {
            command::send_response(interaction, bot, "RSS feed added!", false).await;
            Ok(())
        }
    }
}

fn is_url_valid(url: &str) -> bool {
    Url::parse(url).is_ok()
}
