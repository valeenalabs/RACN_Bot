mod message_data;
mod url_submission_handler;
mod constants;
mod db_operations;
mod util;
mod event_handler;
mod context;
mod config;

use crate::{
	message_data::{Builder},
	url_submission_handler::*,
	context::Context,
};
use sqlx::PgPool;
use std::{
	sync::Arc
};
use std::time::Duration;
use tokio::runtime::Runtime;
use tracing::{info};
use twilight_cache_inmemory::{DefaultInMemoryCache, ResourceType};
use twilight_gateway::{create_recommended, Config, ConfigBuilder, Event, EventTypeFlags, Intents, Shard, StreamExt as _};
use twilight_http::Client as HttpClient;
use reqwest::Client as ReqwestClient;
use tokio::task::JoinSet;
use crate::event_handler::handle_message_create;

pub(crate) type FmbyResult<T> = anyhow::Result<T, anyhow::Error>;

#[derive(thiserror::Error, Debug)]
enum MainError {
	#[error("Invalid Discord token!")]
	InvalidToken,
	#[error("Invalid database!")]
	InvalidDatabase,
}

fn main() -> FmbyResult<()> {
	let runtime = Runtime::new()?;

	runtime.block_on(async move { async_main() })?;

	runtime.shutdown_timeout(Duration::from_millis(100));

	Ok(())
}

#[tokio::main]
async fn async_main() -> FmbyResult<()> {
	tracing_subscriber::fmt::init();

	let token = dotenvy::var("DISCORD_TOKEN")?;
	let database_location = dotenvy::var("DATABASE_URL")?;

	let http = Arc::new(HttpClient::new(token.clone()));

	let current_app = http.current_user_application().await?.model().await?;

	let interaction = http.interaction(current_app.id);

	// CREATE COMMANDS
	/*interaction.
		set_global_commands(&commands::commands())
		.await?;*/

	let fmby_db = Arc::new(PgPool::connect(&database_location).await?);

	let rqc = ReqwestClient::new();

	let intents = Intents::empty();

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
		set.spawn(tokio::spawn(runner(shard, ctx.clone())));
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
					Event::Ready(ready) => {
						info!("Bot is ready!");
					}
					Event::MessageCreate(message) => handle_message_create(ctx, message.clone()).await,
					Event::MessageUpdate(message) => todo!(),
					Event::MessageDelete(message) => todo!(),
					Event::ThreadCreate(thread) => todo!(),
					Event::ThreadUpdate(thread) => todo!(),
					Event::ThreadDelete(thread) => todo!(),
					Event::InteractionCreate(interaction) => todo!(),

					_ => {}
				}
			}
		});
	}



