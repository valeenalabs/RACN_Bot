mod utils;
mod reply;
mod url_processor;
#[allow(unused_imports)]
use crate::{
	utils::constants::channels::{DEV_ADD_LINKS, DEV_LINK_TESTING, DEV_REMOVE_SITES, DEV_DEAD_SITES},
	url_processor::{UrlProcessor, pull_wiki_urls}
};

use sqlx::PgPool;
use std::{
	ops::Deref,
	error::Error,
	sync::Arc,
};
#[allow(unused_imports)]
use tracing::{instrument, info, debug, error, warn};
use twilight_cache_inmemory::{DefaultInMemoryCache, ResourceType};
use twilight_gateway::{Event, EventTypeFlags, Intents, Shard, ShardId, StreamExt as _};
use twilight_http::Client;
#[allow(unused_imports)]
use twilight_model::{
	application::interaction::{InteractionData, InteractionType},
	gateway::payload::incoming::{InteractionCreate, MessageCreate, ThreadCreate},
	http::interaction::{InteractionResponse, InteractionResponseType},
	id::marker::{UserMarker},
};
#[instrument(level = "debug")]
#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let token = dotenvy::var("DISCORD_TOKEN")?;
    tracing_subscriber::fmt::init();
    info!("Starting the bot...");
    // Specify intents requesting events about things like new and updated
    // messages in a guild and direct messages.
    let intents = Intents::GUILD_MESSAGES | Intents::DIRECT_MESSAGES | Intents::MESSAGE_CONTENT |
	    Intents::GUILDS;

    // Create a single shard.
    let mut shard = Shard::new(ShardId::ONE, token.clone(), intents);

    // The http client is separate from the gateway, so startup a new
    // one, also use Arc such that it can be cloned to other threads.
    let http = Arc::new(Client::new(token));

    let database_url = dotenvy::var("DATABASE_URL").expect("DATABASE_URL must be set!");
    let db_pool = Arc::new(PgPool::connect(&database_url).await?);
    pull_wiki_urls(Arc::clone(&db_pool))
        .await
        .expect("TODO: panic message");

    // Since we only care about messages, make the cache only process messages.
    let cache = DefaultInMemoryCache::builder()
        .resource_types(ResourceType::MESSAGE)
        .build();

    // Startup the event loop to process each event in the event stream as they
    // come in.
    while let Some(item) = shard.next_event(EventTypeFlags::all()).await {
        let Ok(event) = item else {
            warn!(source = ?item.unwrap_err(), "error receiving event");

            continue;
        };
        // Update the cache.
        cache.update(&event);

        // Spawn a new task to handle the event
        // tokio::spawn(handle_event(event, Arc::clone(&http), Arc::clone(&db_pool)));
        let event = Arc::new(event);
        let event_handler =
            EventHandler::new(Arc::clone(&event), Arc::clone(&http), Arc::clone(&db_pool)).await;

        tokio::spawn(async move {
            event_handler.handle_event().await;
        });
    }

    Ok(())
}

#[derive(Debug)]
pub struct EventHandler {
    event: Arc<Event>,
    http: Arc<Client>,
    db_pool: Arc<PgPool>,
}

impl EventHandler {
    #[instrument(level = "debug")]
    pub async fn new(event: Arc<Event>, http: Arc<Client>, db_pool: Arc<PgPool>) -> Self {
        Self {
            event,
            http,
            db_pool,
        }
    }

    #[instrument(level = "debug")]
    pub async fn handle_event(&self) {
        match &self.event.deref() {
            Event::MessageCreate(message) => self.message_create(*message.clone()).await,
            Event::InteractionCreate(interaction) => self.interaction_create(*interaction.clone()
            ).await,
	        Event::ThreadCreate(thread) => self.thread_create(*thread.clone()).await,
            _ => {}
        }
    }
    #[instrument(level = "debug")]
    async fn message_create(&self, message: MessageCreate) {
        if message.channel_id.get() as i64 == DEV_ADD_LINKS
            || message.channel_id.get() as i64 == DEV_LINK_TESTING
            || message.channel_id.get() as i64 == DEV_REMOVE_SITES
            || message.channel_id.get() as i64 == DEV_DEAD_SITES
        {
            UrlProcessor::new(
                message.guild_id.unwrap().get() as i64,
                message.channel_id.get() as i64,
                message.id.get() as i64,
                message.author.id.get() as i64,
                message.author.name.to_owned(),
                message.content.to_owned(),
                Arc::clone(&self.db_pool),
                Arc::clone(&self.http),
            )
            .process_submission_request()
            .await;
        }
    }

	#[instrument(level = "debug")]
	#[allow(unused)]
    async fn thread_create(&self, thread: ThreadCreate) {
		println!("THREAD: {thread:?}");
        if thread.clone().id.get() as i64 == DEV_LINK_TESTING {

	        info!("THREAD CREATED");
	        let message_id = thread.last_message_id;
	        let content = message_id.unwrap().to_string();
	        info!("{content}");

            UrlProcessor::new(
                thread.guild_id.unwrap().get() as i64,
                thread.parent_id.unwrap().get() as i64,
                thread.id.get() as i64,
                thread.owner_id.unwrap().get() as i64,
                thread.owner_id.unwrap().get().to_string(),
                "to_do".to_string(),
                Arc::clone(&self.db_pool),
                Arc::clone(&self.http),
            )
            .process_submission_request()
            .await;
        }
    }

    #[instrument(level = "debug")]
    async fn interaction_create(&self, interaction: InteractionCreate) {
        if interaction.kind == InteractionType::MessageComponent {
            if let Some(InteractionData::MessageComponent(component_data)) = &interaction.data {
                if component_data.custom_id.as_str() == "remove_message" {
                    if let Some(message) = &interaction.message {
                        let original_message_id = interaction
                            .message
                            .as_ref() // Convert Option<Message> to Option<&Message>
                            .and_then(|msg| msg.reference.as_ref()) // Get Option<&MessageReference>
                            .and_then(|ref_data| ref_data.message_id); // Get Option<Id<MessageMarker>>

                        if let Err(e) = &self
                            .http
                            .delete_message(message.channel_id, message.id)
                            .await
                        {
                            error!("Error deleting message: {e:?}");
                        } else {
                            info!("Bot message deleted")
                        }
                        let _ = &self
                            .http
                            .delete_message(message.channel_id, original_message_id.unwrap().cast())
                            .await;

                        let response = InteractionResponse {
                            kind: InteractionResponseType::DeferredUpdateMessage,
                            data: None,
                        };

                        if let Err(e) = &self
                            .http
                            .interaction(interaction.application_id)
                            .create_response(interaction.id, &interaction.token, &response)
                            .await
                        {
                            error!("Failed to respond to interaction: {e:?}");
                        }
                    }
                }
            }
        }
    }
}
