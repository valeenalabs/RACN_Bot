use crate::helper::interaction::Response;
use crate::{
    Bot, command,
    core::rss::{NewRssFeed, RssManager},
    helper::interaction::InteractionExt,
    user,
};
use anyhow::{Result, bail};
use reqwest::Url;
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::{
    gateway::payload::incoming::InteractionCreate, id::Id, id::marker::ChannelMarker,
};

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
    pub async fn handle(&self, interaction: InteractionCreate, bot: Arc<Bot>) -> Result<()> {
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
            return Ok(());
        }

        let channel_id: u64 = if let Some(channel) = self.channel {
            channel.get()
        } else {
            interaction.channel_id()?.get()
        };

        let rss_feed = NewRssFeed::new(
            url.to_string(),
            self.name.to_string(),
            channel_id,
            guild_id.get(),
            None,
            user_id.get(),
        );

        match RssManager::new(bot.db_pool.clone())
            .add_feed(rss_feed, &bot.rss_config.clone())
            .await
        {
            Ok(_) => {
                let _: () = interaction
                    .response()
                    .content(format!("The feed {} was added!", self.name))
                    .send(bot)
                    .await;
                Ok(())
            }
            Err(e) => {
                interaction
                    .response()
                    .content(format!(
                        "There was an error creating your feed: \
		        {e}"
                    ))
                    .send(bot)
                    .await;
                bail!("There was an error while creating a rss feed: {e}")
            }
        }
    }
}

fn is_url_valid(url: &str) -> bool {
    Url::parse(url).is_ok()
}
