use crate::{
	commands::wiki::WikiCommand,
	commands::entertainment::EntertainmentCommand,
	commands::{dev::DevCommand, util::UtilCommand},
	rss::{RssConfig, load_rss_config, rss_scheduler}
};
use anyhow::Result;
use reqwest::Client as ReqwestClient;
use sqlx::PgPool;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock};
use tokio::sync::RwLock;
use tracing::{info, warn};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};
use twilight_cache_inmemory::{DefaultInMemoryCache, ResourceType};
use twilight_gateway::{EventTypeFlags, Shard, StreamExt};
use twilight_http::Client as HttpClient;
use twilight_interactions::command::CreateCommand;
use twilight_model::{
    gateway::{Intents, ShardId},
    id::Id,
    id::marker::ApplicationMarker,
};
use twilight_standby::Standby;

mod commands;
mod config;
mod constants;
mod database;
mod event_handler;
mod rss;
mod url;
mod util;

type ValidUrlsMap = Arc<RwLock<HashMap<u64, Vec<String>>>>;

pub(crate) static VALID_URLS_MESSAGE: LazyLock<ValidUrlsMap> =
    LazyLock::new(|| Arc::new(RwLock::new(HashMap::new())));

pub struct Context {
    pub http: Arc<HttpClient>,
    pub db_pool: Arc<PgPool>,
    pub app_id: Id<ApplicationMarker>,
    pub rqc: Arc<ReqwestClient>,
    pub rss_config: RssConfig,
    pub standby: Arc<Standby>,
}

impl Context {
    pub async fn store_valid_urls(&self, message_id: u64, urls: Vec<String>) {
        VALID_URLS_MESSAGE.write().await.insert(message_id, urls);
    }

    pub async fn get_valid_urls(&self, message_id: u64) -> Option<Vec<String>> {
        VALID_URLS_MESSAGE.read().await.get(&message_id).cloned()
    }

    pub async fn remove_valid_urls(&self, message_id: u64) {
        VALID_URLS_MESSAGE.write().await.remove(&message_id);
    }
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

    let rqc = Arc::new(ReqwestClient::new());

    // Load RSS configuration once at startup
    let rss_config = load_rss_config();

    let standby = Arc::new(Standby::new());

    // Create context
    let ctx = Arc::new(Context {
        http: http.clone(),
        db_pool,
        app_id,
        rqc: rqc.clone(),
        rss_config,
        standby,
    });

    // Start the RSS scheduler
    rss_scheduler::start_rss_scheduler(ctx.clone()).await;

    // Register Slash Commands
    register_commands(Arc::clone(&ctx)).await?;

    info!("Bot starting...");

    tokio::spawn(startup_tasks(Arc::clone(&ctx)));

    // Start gateway connection
    let intents = Intents::GUILD_MESSAGES
        | Intents::MESSAGE_CONTENT
        | Intents::GUILDS
        | Intents::GUILD_MESSAGE_REACTIONS;
    let mut shard = Shard::new(ShardId::ONE, discord_token, intents);

    // Since we only care about new messages, make the cache only
    // cache new messages.
    let cache = DefaultInMemoryCache::builder()
        .resource_types(ResourceType::MESSAGE)
        .build();

    // Event Loop
    while let Some(item) = shard.next_event(EventTypeFlags::all()).await {
        let Ok(event) = item else {
            warn!(source = ?item.unwrap_err(), "error receiving event");

            continue;
        };

        // Update the cache with the event
        cache.update(&event);

        tokio::spawn(event_handler::dispatcher(ctx.clone(), event));
    }

    Ok(())
}

async fn startup_tasks(_ctx: Arc<Context>) -> Result<()> {
    Ok(())
}

/// Quick regex check to avoid expensive URL processing
fn has_potential_urls(content: &str) -> bool {
    // Basic patterns that might indicate URLs
    content.contains("http")
        || content.contains("www.")
        || content.contains(".com")
        || content.contains(".org")
        || content.contains(".net")
}

/// Register all slash commands with Discord
async fn register_commands(ctx: Arc<Context>) -> Result<()> {
    let interaction_client = ctx.http.interaction(ctx.app_id);

    // Get all commands that need to be registered
    let commands = vec![
        DevCommand::create_command().into(),
        UtilCommand::create_command().into(),
        EntertainmentCommand::create_command().into(),
        WikiCommand::create_command().into(),
    ];

    // Register commands globally
    interaction_client.set_global_commands(&commands).await?;

    info!("Registered {} slash commands", commands.len());
    Ok(())
}
