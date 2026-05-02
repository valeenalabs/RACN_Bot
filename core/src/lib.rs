use std::collections::HashMap;
use crate::cache::CustomInMemoryCache;
use crate::command::register_commands;
use crate::config::load::{load_config, Config};
use anyhow::{Context, Result};
use derive_new::new;
use std::sync::Arc;
use std::time::Duration;
use opentelemetry::global;
use opentelemetry_otlp::WithExportConfig;
use opentelemetry_sdk::Resource;
use opentelemetry_sdk::trace::{SdkTracerProvider};
use sqlx::{Pool, Sqlite};
use sqlx::sqlite::SqlitePoolOptions;
use strum::{Display, EnumIs};
use tracing::warn;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{EnvFilter};
use twilight_gateway::{EventTypeFlags, Shard, StreamExt};
use twilight_http::Client as DiscordClient;
use twilight_model::channel::Message;
use twilight_model::gateway::{Intents, ShardId};
use twilight_model::gateway::event::{Event, EventType};
use twilight_model::id::marker::{ApplicationMarker, ChannelMarker, MessageMarker};
use twilight_model::id::Id;
use crate::cache::custom_cache::cached_message::CachedMessage;
use crate::cache::custom_cache::CustomCache;

pub mod bookmark;
pub mod cache;
pub mod command;
pub mod config;
pub mod drama;
pub mod event;
pub mod game;
pub mod openrouter;
pub mod openrouter_sdk;
pub mod util;
pub mod brave_sdk;
pub mod db;

#[derive(new)]
pub struct Bot {
    pub http: DiscordClient,
    pub app_id: Id<ApplicationMarker>,
    pub twilight_cache: CustomInMemoryCache,
	pub custom_cache: CustomCache,
    pub identity: BotIdentity,
    pub config: Config,
    pub reqwest: reqwest::Client,
	pub db_pool: Pool<Sqlite>,
	pub startup_cache: HashMap<Id<MessageMarker>, Message>
}

#[derive(Clone, Display, PartialEq, EnumIs, Copy)]
pub enum BotIdentity {
    Raccooneggs,
    Gooseeggs,
}

// Handles all the bot starting boilerplate
pub async fn run(bot_identity: BotIdentity) -> Result<()> {
	init_logging();
	init_tracing();
    rustls::crypto::ring::default_provider()
        .install_default()
        .expect("Failed to install rustls CryptoProvider");

    dotenvy::dotenv().expect("No DotEnv found!");

    let env_var = format!("{}_DISCORD_TOKEN", &bot_identity.to_string().to_uppercase());
    let discord_token = dotenvy::var(&env_var).with_context(|| {
        format!(
            "No \
    token found to {bot_identity}"
        )
    })?;
	let database_url = dotenvy::var("DATABASE_URL").expect("No DATABASE_URL set!");
    let reqwest = reqwest::Client::new();
    let http = DiscordClient::new(discord_token.clone());
    let cache = CustomInMemoryCache::new();
	let custom_cache = CustomCache::new();
    let app_id = http.current_user_application().await?.model().await?.id;
    let config = load_config()?;
	let db_pool = db::connection::db_connection(database_url).await?;
	let startup_cache = {
		const CHANNEL_ID: Id<ChannelMarker> = Id::new(1378492372970766488);
		let mut hashmap: HashMap<Id<MessageMarker>, Message> = HashMap::with_capacity(100);
		let messages = http
			.channel_messages(CHANNEL_ID)
			.limit(100)
			.await?
			.model()
			.await?;

		for m in messages.iter() {
			hashmap.insert(m.id, m.clone());
		}
		hashmap
	};
    let bot = &Arc::new(Bot::new(http, app_id, cache, custom_cache, bot_identity, config,
                                 reqwest, db_pool,
                                 startup_cache));

    if bot_identity.is_raccooneggs() {
        register_commands(bot).await?;
    }

    let intents = Intents::GUILD_MESSAGES
        | Intents::MESSAGE_CONTENT
        | Intents::GUILDS
        | Intents::GUILD_MESSAGE_REACTIONS;
    let mut shard = Shard::new(ShardId::ONE, discord_token.clone(), intents);

    while let Some(item) = shard.next_event(EventTypeFlags::all()).await {
        let Ok(event) = item else {
            warn!(source = ?item.unwrap_err(), "error receiving event");

            continue;
        };

	    if event.kind() == EventType::MessageCreate {

	    } else {
		    bot.twilight_cache.update(&event);
	    }

        tokio::spawn(event::dispatcher(bot.clone(), event));
    }

    Ok(())
}

fn init_logging() {
	let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
	// Create a filter that silences wordcloud-rs
	tracing_subscriber::registry()
		.with(tracing_subscriber::fmt::layer())
		.with(filter)
		.init();
}

pub fn init_tracing() -> SdkTracerProvider {
	let exporter = opentelemetry_otlp::SpanExporter::builder()
		.with_tonic()
		.with_endpoint("http://localhost:4317")
		.with_timeout(Duration::from_secs(3))
		.build()
		.expect("Failed to build OTLP span exporter");

	let resource = Resource::builder()
		.with_attribute(opentelemetry::KeyValue::new("service.name", "valeenaland"))
		.build();
	let tracer_provider = opentelemetry_sdk::trace::SdkTracerProvider::builder()
		.with_batch_exporter(exporter)
		.with_resource(resource)
		.build();
	global::set_tracer_provider(tracer_provider.clone());
	tracer_provider
}
