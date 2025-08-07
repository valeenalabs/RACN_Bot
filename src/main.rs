mod message_data;
mod url_submission_handler;
mod constants;
mod db_operations;
mod util;
mod event_handler;
mod context;
mod config;
mod commands;
mod error; // Add the new error module

use crate::{
	context::Context,
	event_handler::handle_message_create,
	error::{FmbyResult, FmbyError}, // Use our centralized error type
};
use std::sync::Arc;
use tracing::info;
use twilight_cache_inmemory::{DefaultInMemoryCache, ResourceType};
use twilight_gateway::{create_recommended, Config, ConfigBuilder, Event, EventTypeFlags, Intents, Shard, StreamExt as _};
use twilight_http::Client as HttpClient;
use reqwest::Client as ReqwestClient;
use sqlx::PgPool;
use tokio::task::JoinSet;
use twilight_interactions::command::CreateCommand;
use crate::commands::FMBYCommand;
use crate::event_handler::{handle_interaction_create, handle_message_delete, handle_message_update, handle_thread_create, handle_thread_delete, handle_thread_update};

#[tokio::main]
async fn main() -> FmbyResult<()> {
	// Configure tracing with debug level for dev instances
	let log_level = dotenvy::var("FMBY_LOG_LEVEL").unwrap_or_else(|_| "info".to_string());
	let is_dev_instance = dotenvy::var("FMBY_DEV_MODE").unwrap_or_else(|_| "false".to_string()) == "true";
	
	if is_dev_instance {
		tracing_subscriber::fmt()
			.with_max_level(tracing::Level::DEBUG)
			.init();
		tracing::info!("Running in development mode with debug logging enabled");
	} else {
		tracing_subscriber::fmt()
			.with_max_level(match log_level.as_str() {
				"debug" => tracing::Level::DEBUG,
				"info" => tracing::Level::INFO,
				"warn" => tracing::Level::WARN,
				"error" => tracing::Level::ERROR,
				_ => tracing::Level::INFO,
			})
			.init();
	}

	let token = dotenvy::var("DISCORD_TOKEN")
		.map_err(|_| FmbyError::config("DISCORD_TOKEN environment variable not found"))?;
	let database_location = dotenvy::var("DATABASE_URL")
		.map_err(|_| FmbyError::config("DATABASE_URL environment variable not found"))?;

	let http = Arc::new(HttpClient::new(token.clone()));

	let current_app = http.current_user_application().await?.model().await?;

	let commands = [FMBYCommand::create_command().into()];

	let interaction = http.interaction(current_app.id);

	// CREATE COMMANDS
	interaction
		.set_global_commands(&commands)
		.await?;

	let fmby_db = Arc::new(PgPool::connect(&database_location).await?);

	let rqc = ReqwestClient::new();

	let intents = Intents::GUILD_MESSAGES | Intents::MESSAGE_CONTENT;

	let config_callback = |_, builder: ConfigBuilder| builder.build();

	let config = Config::new(token.clone(), intents);

	let shards = create_recommended(&http, config, config_callback).await?;

	// Cache
	let cache = Arc::new(DefaultInMemoryCache::builder()
		.resource_types(ResourceType::MESSAGE | ResourceType::CHANNEL)
		.message_cache_size(10000)
		.build());

	let ctx = Arc::new(Context::new(current_app.id, fmby_db, http, cache, rqc));

	let mut set = JoinSet::new();
	for shard in shards {
		set.spawn(runner(shard, ctx.clone()));
	}

	set.join_next().await;

	println!("closing down!");
	Ok(())
}

async fn runner(mut shard: Shard, ctx: Arc<Context>) {
	while let Some(item) = shard.next_event(EventTypeFlags::all()).await {
		let event = match item {
			Ok(event) => event,
			Err(source) => {
				tracing::warn!(?source, "error receiving event");
				continue;
			}
		};

		tokio::spawn({
			let ctx = ctx.clone();
			async move {
				match event {
					Event::Ready(_ready) => {
						info!("Bot is ready!");
					}
					Event::MessageCreate(message) => handle_message_create(ctx, message.clone()).await,
					Event::MessageUpdate(message) => {
						handle_message_update(ctx, message,
						).await
					}
					Event::MessageDelete(message) => {
						handle_message_delete(ctx, message,
						).await
					}
					Event::ThreadCreate(thread) => { handle_thread_create(ctx, thread).await }
					Event::ThreadUpdate(thread) => { handle_thread_update(ctx, thread).await }
					Event::ThreadDelete(thread) => { handle_thread_delete(ctx, thread).await }
					Event::InteractionCreate(interaction) => {
						handle_interaction_create(ctx,
						                          interaction).await
					}
					_ => {}
				}
			}
		});
	}
}
