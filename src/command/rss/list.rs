use crate::{Bot, command, core::event::EventData, core::rss::RssManager};
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::gateway::payload::incoming::InteractionCreate;
use twilight_util::builder::embed::EmbedBuilder;
use crate::core::event::InteractionExt;

#[derive(CreateCommand, CommandModel)]
#[command(name = "list", desc = "Get the list of RSS feeds")]
pub struct RssListCommand;

impl RssListCommand {
    pub async fn handle(
        &self,
        interaction: InteractionCreate,
        bot: Arc<Bot>,
    ) -> anyhow::Result<()> {
        let feeds = RssManager::new(bot.db_pool.clone())
            .list_feeds(interaction.guild_id()?.get())
            .await
            .unwrap_or_default()
            .into_iter()
            .map(|f| {
                format!(
                    "**ID**: {}, **Name**: {}, **URL**: {}, **Added by**: <@{}>, \
		    **is_active**: {}",
                    f.id, f.name, f.url, f.created_by, f.is_active
                )
            })
            .collect::<Vec<_>>()
            .join("\n");

        let embed = EmbedBuilder::new()
            .title("RSS feeds")
            .description(feeds)
            .build();

        command::send_embed_response(interaction, bot.clone(), vec![embed], false).await;
        Ok(())
    }
}
