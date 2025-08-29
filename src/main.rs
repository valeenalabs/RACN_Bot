use crate::{
	core::rss::{rss_scheduler, RssConfig},
};
use anyhow::Result;
use sqlx::PgPool;
use std::sync::Arc;
use tracing::{info, warn};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};
use twilight_cache_inmemory::{DefaultInMemoryCache, ResourceType};
use twilight_gateway::{EventTypeFlags, Shard, StreamExt};
use twilight_http::Client as HttpClient;
use twilight_model::{
	gateway::{Intents, ShardId},
	id::marker::ApplicationMarker,
	id::Id,
};

mod commands;
mod config;
mod core;
mod user;
mod util;

#[derive(Debug, Clone)]
pub struct Context {
    pub http: Arc<HttpClient>,
    pub db_pool: Arc<PgPool>,
    pub app_id: Id<ApplicationMarker>,
    pub rss_config: RssConfig,
}

fn init_logging() {
    // Create a filter that silences wordcloud-rs
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info"))
        .add_directive("wordcloud=off".parse().unwrap());

    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(filter)
        .init();
}

#[tokio::main]
async fn main() -> Result<()> {
    //unsafe { std::env::set_var("RUST_LOG", "info,wordcloud-rs=off"); }
    init_logging();

    let discord_token = dotenvy::var("DISCORD_TOKEN").expect(
        "DISCORD_TOKEN env variable not \
	found!",
    );
    let database_location = dotenvy::var("DATABASE_URL").expect(
        "DATABASE_URL \
	environment variable not found!",
    );

    // Init Twilight HTTP client
    let http = Arc::new(HttpClient::new(discord_token.clone()));

    // Get app info for slash commands
    let app_id = http.current_user_application().await?.model().await?.id;

    // Connect to db
    let db_pool = Arc::new(PgPool::connect(&database_location).await?);

    // Load RSS configuration once at startup
    let rss_config = RssConfig::load_rss_config();

    // NOTE: Should be adjusted as needed to support other resource types
    let cache = Arc::new(
        DefaultInMemoryCache::builder()
            .resource_types(ResourceType::MESSAGE)
            .build(),
    );

    // Create context
    let ctx = Arc::new(Context {
        http: http.clone(),
        db_pool,
        app_id,
        rss_config,
    });

    // Start the RSS scheduler
    rss_scheduler::start_rss_scheduler(ctx.clone()).await;

    // Register Slash Commands
    commands::register_commands(Arc::clone(&ctx)).await?;

    info!("Bot starting...");

    // Start gateway connection
    let intents = Intents::GUILD_MESSAGES
        | Intents::MESSAGE_CONTENT
        | Intents::GUILDS
        | Intents::GUILD_MESSAGE_REACTIONS;
    let mut shard = Shard::new(ShardId::ONE, discord_token, intents);

    // Event Loop
    while let Some(item) = shard.next_event(EventTypeFlags::all()).await {
        let Ok(event) = item else {
            warn!(source = ?item.unwrap_err(), "error receiving event");

            continue;
        };

        // Update the cache with the event
        cache.update(&event);

        tokio::spawn(core::event::dispatcher(ctx.clone(), event));
    }

    Ok(())
}

