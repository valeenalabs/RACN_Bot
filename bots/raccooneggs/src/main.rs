use anyhow::Result;
use tracing::{info, warn};
use tracing_subscriber::prelude::__tracing_subscriber_SubscriberExt;
use tracing_subscriber::{util::SubscriberInitExt, EnvFilter};
use twilight_gateway::{EventTypeFlags, Shard, StreamExt};
use twilight_http::Client;
use twilight_model::gateway::{Intents, ShardId};
use vland_core::{command, event, Bot, BotIdentity};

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
    init_logging();

    rustls::crypto::ring::default_provider()
        .install_default()
        .expect("Failed to install rustls CryptoProvider");

	dotenvy::dotenv().expect("No DotEnv found!");
    let discord_token = dotenvy::var("RACCOONEGGS_DISCORD_TOKEN").expect(
        "No \
	RACCOONEGGS_DISCORD_TOKEN \
	found!",
    );

    let http = Client::new(discord_token.clone());
    let bot = Bot::new(http, BotIdentity::Raccooneggs).await?;
    command::register_commands(bot.clone()).await?;
    info!("Raccooneggs Bot starting...");

    let intents = Intents::GUILD_MESSAGES
        | Intents::MESSAGE_CONTENT
        | Intents::GUILDS
        | Intents::GUILD_MESSAGE_REACTIONS;
    let mut shard = Shard::new(ShardId::ONE, discord_token, intents);

    while let Some(item) = shard.next_event(EventTypeFlags::all()).await {
        let Ok(event) = item else {
            warn!(source = ?item.unwrap_err(), "error receiving event");

            continue;
        };

        bot.cache.update(&event);

        tokio::spawn(event::dispatcher(bot.clone(), event));
    }

    Ok(())
}
