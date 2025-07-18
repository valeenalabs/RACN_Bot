mod database;
mod discord_ids;
mod link_module;
mod url_channel_interactions;
mod utils;
mod wiki_url;

//use crate::link_module::link_verification;
use crate::discord_ids::DEV_ADD_LINKS;
use crate::link_module::UrlProcessor;
use sqlx::sqlite::SqlitePool;
use std::{env, error::Error, sync::Arc};
use tracing::*;
use twilight_cache_inmemory::{DefaultInMemoryCache, InMemoryCache, ResourceType};
use twilight_gateway::{Event, EventTypeFlags, Intents, Shard, ShardId, StreamExt as _};
use twilight_http::Client as HttpClient;
use twilight_model::application::interaction::{InteractionData, InteractionType};
use crate::utils::{delete_message};

const PREFIX: char = '~';
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv::dotenv().ok();
    tracing_subscriber::fmt::init();

    let pool = Arc::new(SqlitePool::connect(&env::var("DATABASE_URL")?).await?);

    let token = env::var("DISCORD_TOKEN")?;

    let mut shard = Shard::new(
        ShardId::ONE,
        token.clone(),
        Intents::GUILD_MESSAGES | Intents::MESSAGE_CONTENT,
    );

    let http = Arc::new(HttpClient::new(token));
    UrlProcessor::process_wiki_urls(&pool).await;
    let cache = Arc::new(
        DefaultInMemoryCache::builder()
            .message_cache_size(100)
            .resource_types(ResourceType::MESSAGE)
            .build(),
    );

    while let Some(item) = shard.next_event(EventTypeFlags::all()).await {
        let Ok(event) = item else {
            warn!(source = ?item.unwrap_err(), "error receiving event");

            continue;
        };

        cache.update(&event);

        tokio::spawn(handle_event(
            event,
            Arc::clone(&http),
            Arc::clone(&pool),
            Arc::clone(&cache),
        ));
    }

    Ok(())
}

#[allow(unused)]
pub struct CommandHandler {

}

#[allow(unused)]
pub struct EventHandler {
	event: Event,
	client: Arc<HttpClient>,
	pool: Arc<SqlitePool>,
	cache: Arc<InMemoryCache>,


}

async fn handle_event(
    event: Event,
    http: Arc<HttpClient>,
    pool: Arc<SqlitePool>,
    _cache: Arc<InMemoryCache>,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    #[allow(clippy::single_match)]
    match event {
        Event::MessageCreate(msg) => {
            if !msg.author.bot {
                if msg.content.starts_with(PREFIX) {
                    todo!("Gonna be used for commands")
                } else if msg.channel_id == DEV_ADD_LINKS {
                    // When a message enters, if it's detected to come from a link channel, it
                    // goes to triage
                    let url_processor = UrlProcessor::new(
                        msg.content.to_string(),
                        msg.id,
                        msg.channel_id,
                        msg.author.id,
                        msg.guild_id.unwrap(),
                        pool,
                        http,
                    );
                    url_processor.triage().await;
                }
            }
        }

        // When an interaction with a message component happens
        Event::InteractionCreate(interaction) => match interaction.kind {
            InteractionType::MessageComponent => {
                if let Some(InteractionData::MessageComponent(component_data)) = &interaction.data {
                    match component_data.custom_id.as_str() {
                        "remove_message" => {

                            if let Some(_message) = &interaction.message {

	                            // Extract the original _message ID from the reference
	                            let original_message_id = interaction.message
	                                                                 .as_ref()
	                                                                 .and_then(|msg| msg.reference.as_ref())
	                                                                 .and_then(|ref_data| ref_data.message_id);

	                            let author = http.message(interaction.channel.clone().unwrap().id,
	                                                      original_message_id.unwrap().cast())
		                            .await.unwrap().model().await.unwrap().author.id;

	                            if interaction.author_id() ==
		                            Option::from(author) {
		                                let channel = interaction.channel.clone().unwrap().id;
									delete_message(&http, channel, original_message_id.unwrap().cast()).await;
		                            delete_message(&http, channel, interaction.message.clone()
		                                                                      .unwrap().id).await;
	                            }
                            }
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        },

        _ => {}
    }

    Ok(())
}
