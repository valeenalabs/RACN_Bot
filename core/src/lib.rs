use crate::cache::CustomInMemoryCache;
use crate::cache::custom_cache::cache::{Cacheable, CustomCache};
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
use strum::{Display, EnumIs};
use tracing::{error, warn};
use tracing_subscriber::EnvFilter;
use tracing_subscriber::fmt::format::FmtSpan;
use tracing_subscriber::fmt::layer;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use twilight_gateway::{EventTypeFlags, Shard, StreamExt};
use twilight_http::Client as DiscordClient;
use twilight_model::channel::Message;
use twilight_model::gateway::event::EventType;
use twilight_model::gateway::{Intents, ShardId};
use twilight_model::id::Id;
use twilight_model::id::marker::{ApplicationMarker, ChannelMarker, MessageMarker};

pub mod bookmark;
pub mod brave_sdk;
pub mod cache;
pub mod command;
pub mod config;
pub mod db;
pub mod drama;
pub mod event;
pub mod game;
pub mod llm;
pub mod misc;
pub mod openrouter_sdk;
pub mod util;

#[derive(new)]
pub struct Bot {
    pub http: DiscordClient,
    pub app_id: Id<ApplicationMarker>,
    pub twilight_cache: CustomInMemoryCache,
    pub custom_cache: CustomCache,
    pub config: BotConfig,
    pub reqwest: reqwest::Client,
}

impl Bot {
    async fn send_message(
        &self,
        content: impl Into<String>,
        channel_id: Id<ChannelMarker>,
    ) -> Result<Id<MessageMarker>> {
        let msg = self
            .http
            .create_message(channel_id)
            .content(&content.into())
            .await?
            .model()
            .await
            .inspect_err(|e| error!("There was an error sending the message: {e}"))?;

        Ok(msg.id)
    }

    async fn send_response(
        &self,
        content: impl Into<String>,
        message_id: Id<MessageMarker>,
        channel_id: Id<ChannelMarker>,
    ) -> Result<Id<MessageMarker>> {
        let msg = self
            .http
            .create_message(channel_id)
            .content(&content.into())
            .reply(message_id)
            .await?
            .model()
            .await
            .inspect_err(|e| error!("There was an error sending the reply: {e}"))?;

        Ok(msg.id)
    }

    async fn get_message(
        &self,
        message_id: Id<MessageMarker>,
        channel_id: Id<ChannelMarker>,
    ) -> Result<Message> {
        if let Some(cached_message) = self.custom_cache.get_message(message_id).await {
            Ok(cached_message.into())
        } else {
            let message = self
                .http
                .message(channel_id, message_id)
                .await?
                .model()
                .await?;
            self.custom_cache.cache_message(message.clone()).await?;
            let bulk_messages = self
                .http
                .channel_messages(channel_id)
                .limit(10)
                .await?
                .model()
                .await?;
            self.custom_cache.bulk_cache_messages(bulk_messages).await?;
            Ok(message.clone())
        }
    }

    async fn edit_message(
        &self,
        content: impl Into<String>,
        message_id: Id<MessageMarker>,
        channel_id: Id<ChannelMarker>,
    ) -> Result<()> {
        self.http
            .update_message(channel_id, message_id)
            .content(Some(&content.into()))
            .await
            .inspect_err(|e| error!("there was an error while editing the message: {e}"))?;

        Ok(())
    }
}

#[derive(Clone, Display, PartialEq, EnumIs, Copy, Deserialize)]
pub enum BotIdentity {
    Raccooneggs,
    Gooseeggs,
    Raveneggs,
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
    let config = load_config(bot_identity)?;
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

fn init_logging() -> Result<()> {
    let fmt_layer = layer()
        .with_target(false)
        .with_span_events(FmtSpan::FULL)
        .without_time()
        .compact();

    let filter_layer = EnvFilter::try_new(dotenvy::var("RUST_LOG").unwrap_or("info".parse()?))?;

    tracing_subscriber::registry()
        .with(filter_layer)
        .with(fmt_layer)
        .init();

    Ok(())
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
