use crate::{util, Bot};
use crate::core::event::EventData;
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::gateway::payload::incoming::InteractionCreate;
use twilight_util::builder::embed::EmbedBuilder;
use crate::commands::send_embed_response;
use crate::core::rss::RssManager;

#[derive(CreateCommand, CommandModel)]
#[command(name = "list", desc = "Get the list of RSS feeds")]
pub struct RssListCommand;

impl RssListCommand {
    pub async fn handle(
        &self,
        event_data: EventData,
        interaction: InteractionCreate,
        bot: Arc<Bot>,
    ) {
	    let feeds = RssManager::new(bot.db_pool.clone())
		    .list_feeds(event_data.guild.get())
		    .await.unwrap_or_default().into_iter()
		    .map(|f| format!("**ID**: {}, **Name**: {}, **URL**: {}, **Added by**: <@{}>, \
		    **is_active**: {}",
		    f.id, f.name, f.url, f.created_by, f.is_active))
		    .collect::<Vec<_>>().join("\n");

	    let embed = EmbedBuilder::new()
		    .title("RSS feeds")
		    .description(feeds)
		    .build();

	    send_embed_response(interaction, bot.clone(), vec![embed], false).await;
    }
}
