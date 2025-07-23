mod constant;
mod reply;
mod url_processor;
mod utils;

use crate::url_processor::{UrlProcessor, pull_wiki_urls};
use sqlx::PgPool;
use std::{error::Error, sync::Arc};
use tracing::*;
use twilight_cache_inmemory::{DefaultInMemoryCache, ResourceType};
use twilight_gateway::{Event, EventTypeFlags, Intents, Shard, ShardId, StreamExt as _};
use twilight_http::Client;

#[instrument]
#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let token = dotenvy::var("DISCORD_TOKEN")?;
    tracing_subscriber::fmt::init();
    info!("Starting the bot...");
    // Specify intents requesting events about things like new and updated
    // messages in a guild and direct messages.
    let intents = Intents::GUILD_MESSAGES | Intents::DIRECT_MESSAGES | Intents::MESSAGE_CONTENT;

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
            tracing::warn!(source = ?item.unwrap_err(), "error receiving event");

            continue;
        };
        // Update the cache.
        cache.update(&event);

        // Spawn a new task to handle the event
        tokio::spawn(handle_event(event, Arc::clone(&http), Arc::clone(&db_pool)));
    }

    Ok(())
}

#[instrument]
async fn handle_event(
    event: Event,
    http: Arc<Client>,
    db_pool: Arc<PgPool>,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    match event {
        Event::MessageCreate(msg) => {
            if msg.channel_id.get() as i64 == constant::DEV_ADD_LINKS
                || msg.channel_id == constant::DEV_LINK_TESTING
                || msg.channel_id == constant::DEV_REMOVE_SITES
                || msg.channel_id == constant::DEV_DEAD_SITES
            {
                UrlProcessor::new(
                    msg.guild_id.unwrap().get() as i64,
                    msg.channel_id.get() as i64,
                    msg.id.get() as i64,
                    msg.author.id.get() as i64,
                    msg.author.name.to_owned(),
                    msg.content.to_owned(),
                    Arc::clone(&db_pool),
                    Arc::clone(&http),
                )
                .process_submission_request()
                .await;
            }
        }
        Event::Ready(_) => {
            println!("Shard is ready");
        }
        _ => {}
    }

    Ok(())
}
