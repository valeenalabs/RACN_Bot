use crate::cache::CustomInMemoryCache;
use crate::cache::custom_cache::cache::CustomCache;
use crate::command::register_commands;
use crate::config::load::{BotConfig, load_config};
use anyhow::{Context, Result};
use derive_new::new;
use opentelemetry::global;
use opentelemetry_otlp::WithExportConfig;
use opentelemetry_sdk::Resource;
use opentelemetry_sdk::trace::SdkTracerProvider;
use serde::Deserialize;
use std::sync::Arc;
use std::time::Duration;
use strum::{AsRefStr, Display, EnumIs, EnumProperty};
use tracing::warn;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::fmt::format::FmtSpan;
use tracing_subscriber::fmt::layer;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use twilight_gateway::{EventTypeFlags, Shard, StreamExt};
use twilight_http::Client as DiscordClient;
use twilight_model::gateway::event::EventType;
use twilight_model::gateway::{Intents, ShardId};
use twilight_model::id::Id;
use twilight_model::id::marker::{ApplicationMarker, UserMarker};

pub mod bookmark;
pub mod cache;
pub mod command;
pub mod config;
pub mod db;
pub mod drama;
pub mod event;
pub mod game;
pub mod interaction;
pub mod llm;
pub mod misc;

#[derive(new, Debug)]
pub struct Bot {
    pub http: DiscordClient,
    pub app_id: Id<ApplicationMarker>,
    pub twilight_cache: CustomInMemoryCache,
    pub custom_cache: CustomCache,
    pub config: BotConfig,
    pub reqwest: reqwest::Client,
}

#[derive(Clone, Display, PartialEq, EnumIs, Copy, Deserialize, Debug, EnumProperty, AsRefStr)]
pub enum BotIdentity {
    #[strum(props(id = "1390147658525573220"))]
    Raccooneggs,
    #[strum(props(id = "1397908718753943614"))]
    Gooseeggs,
    #[strum(props(id = "720712895029182464"))]
    Raveneggs,
}

impl BotIdentity {
    pub fn id(&self) -> Id<UserMarker> {
        let id: u64 = self.get_str("id").unwrap().parse().unwrap();
        Id::new(id)
    }
}

// Handles all the bot starting boilerplate
pub async fn run(bot_identity: BotIdentity) -> Result<()> {
    dotenvy::dotenv().expect("No DotEnv found!");

    init_logging();
    init_tracing();
    rustls::crypto::ring::default_provider()
        .install_default()
        .expect("Failed to install rustls CryptoProvider");

    let env_var = format!("{}_DISCORD_TOKEN", &bot_identity.to_string().to_uppercase());
    let discord_token = dotenvy::var(&env_var).with_context(|| {
        format!(
            "No \
    token found to {bot_identity}"
        )
    })?;

    let database_url = dotenvy::var("DATABASE_URL").expect("No DATABASE_URL set!");
    let db_pool = db::connection::db_connection(database_url).await?;
    let reqwest = reqwest::Client::new();
    let http = DiscordClient::new(discord_token.clone());
    let cache = CustomInMemoryCache::new();
    let custom_cache = CustomCache::new(db_pool);
    let app_id = http.current_user_application().await?.model().await?.id;
    let config = load_config(bot_identity);
    let bot = &Arc::new(Bot::new(http, app_id, cache, custom_cache, config, reqwest));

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

        if event.kind() != EventType::MessageCreate {
            bot.twilight_cache.update(&event);
        }

        tokio::spawn(event::dispatcher(bot.clone(), event));
    }

    Ok(())
}

fn init_logging() {
    let fmt_layer = layer()
        .with_target(false)
        .with_span_events(FmtSpan::FULL)
        .without_time()
        .compact();

    let filter_layer =
        EnvFilter::try_new(dotenvy::var("RUST_LOG").unwrap_or("info".to_string())).unwrap();

    tracing_subscriber::registry()
        .with(filter_layer)
        .with(fmt_layer)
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
    let tracer_provider = SdkTracerProvider::builder()
        .with_batch_exporter(exporter)
        .with_resource(resource)
        .build();
    global::set_tracer_provider(tracer_provider.clone());
    tracer_provider
}
