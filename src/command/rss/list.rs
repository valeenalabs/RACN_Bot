use crate::rss::RssFeed;
use crate::util::InteractionExt;
use crate::{Bot, rss::RssManager, util::Response};
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::gateway::payload::incoming::InteractionCreate;
use twilight_model::id::Id;
use twilight_model::id::marker::ChannelMarker;
use twilight_util::builder::embed::{EmbedBuilder, EmbedFieldBuilder};

#[derive(CreateCommand, CommandModel)]
#[command(name = "list", desc = "Get the list of RSS feeds")]
pub struct RssListCommand {
    /// List all feeds
    all: Option<bool>,
    /// Channel to get the feeds if
    channel: Option<Id<ChannelMarker>>,
}

impl RssListCommand {
    pub async fn handle(
        &self,
        interaction: &InteractionCreate,
        bot: &Arc<Bot>,
    ) -> anyhow::Result<()> {
        let rss_manager = RssManager::new(bot.db_pool.clone());
        let mut feeds = Vec::new();
        if let Some(all) = self.all {
            feeds = rss_manager
                .list_guild_feeds(interaction.guild_id()?)
                .await?;
        }
        if let Some(channel) = self.channel {
            feeds = rss_manager
                .list_channel_feeds(interaction.channel_id()?)
                .await?
        }

        let mut embed_builder = EmbedBuilder::new().title("Results");

        for feed in feeds {
            let embed_field = EmbedFieldBuilder::new(
                feed.name,
                format!(
                    "Id: {}\nUrl: {}\nCreated by: <@{}>",
                    feed.id, feed.url, feed.created_by
                ),
            )
            .build();

            embed_builder = embed_builder.field(embed_field);
        }

        let embed = embed_builder.build();

        let response = interaction
            .clone()
            .response()
            .embeds([embed])
            .send(bot)
            .await;
        Ok(response)
    }
}
