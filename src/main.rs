use std::sync::Arc;
use anyhow::{Result, Error};
use sqlx::PgPool;
use tracing::{debug, info, error, warn};
use twilight_cache_inmemory::{DefaultInMemoryCache, ResourceType};
use twilight_gateway::{
	EventTypeFlags,
	Shard,
	StreamExt
};
use twilight_http::Client as HttpClient;
use twilight_model::{
	gateway::{Intents, ShardId},
	gateway::event::Event,
	id::Id,
	id::marker::ApplicationMarker
};

mod url;
mod config;
mod constants;
mod commands;
mod util;
mod database;

pub struct Context {
	pub http: Arc<HttpClient>,
	pub db_pool: Arc<PgPool>,
	pub app_id: Id<ApplicationMarker>
}

#[tokio::main]
async fn main() -> Result<()> {

	tracing_subscriber::fmt::init();

	let discord_token = dotenvy::var("DISCORD_TOKEN").expect("DISCORD_TOKEN env variable not \
	found!");
	let database_location = dotenvy::var("DATABASE_URL").expect("DATABASE_URL \
	environment variable not found!");

	// Init Twilight HTTP client
	let http = Arc::new(HttpClient::new(discord_token.clone()));

	// Get app info for slash commands
	let app_id = http.current_user_application().await?.model().await?.id;

	// Connect to db
	let db_pool = Arc::new(PgPool::connect(&database_location).await?);

	// Create context
	let ctx = Arc::new(Context {
		http: http.clone(),
		db_pool,
		app_id
	});

	// Register Slash Commands
	// let interaction_client = http.interaction(app_id);
	//let commands =

	info!("Bot starting...");

	tokio::spawn(startup_tasks(Arc::clone(&ctx)));

	// Start gateway connection
	let intents = Intents::GUILD_MESSAGES | Intents::MESSAGE_CONTENT;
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

		tokio::spawn(handle_event(event, Arc::clone(&ctx)));
	}



	Ok(())
}

async fn handle_event(event: Event, ctx: Arc<Context>) -> Result<(),Error> {
	match event {
		Event::MessageCreate(msg) => {
			// todo!
		},
		_ => {}
	}

	Ok(())
}

async fn startup_tasks(ctx: Arc<Context>) -> Result<()> {

}
