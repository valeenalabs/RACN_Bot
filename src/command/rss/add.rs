use crate::command::Handle;
use crate::util::Response;
use crate::{
    Bot,
    rss::{NewRssFeed, RssManager},
    util::InteractionExt,
};
use anyhow::{Result, bail};
use reqwest::Url;
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::{
    gateway::payload::incoming::InteractionCreate,
    id::Id,
    id::marker::ChannelMarker,
};
use validator::{Validate, ValidateUrl};

#[derive(CommandModel, CreateCommand, Validate)]
#[command(name = "add", desc = "Add an RSS feed to the bot")]
#[allow(dead_code)]
pub struct RssAddCommand {
    /// Url of the RSS feed
    #[validate(url)]
    url: String,
    /// Name of the RSS feed
    name: String,
    /// Channel to use
    channel: Option<Id<ChannelMarker>>,
}

impl RssAddCommand {
    pub async fn handle(&self, interaction: &InteractionCreate, bot: &Arc<Bot>) -> Result<()> {
        let user_id = interaction.user_id()?;
        let guild_id = interaction.guild_id()?;

        let url = match self.url.validate_url() {
            true => &self.url,
            false => todo!(),
        };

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
                let response = &interaction
                    .clone()
                    .response()
                    .content(format!("The feed {} was added!", self.name))
                    .send(bot)
                    .await;
                Ok(*response)
            }
            Err(e) => {
                &interaction
                    .clone()
                    .response()
                    .content(format!("There was an error creating your feed: {e}"))
                    .send(bot)
                    .await;
                bail!("There was an error while creating a _rss feed: {e}")
            }
        }
    }
}
