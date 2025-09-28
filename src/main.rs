use anyhow::{Result, bail};
use raccoonbot::{Bot, command, event};
use tracing::{info, warn};
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};
use twilight_gateway::{EventTypeFlags, Shard, StreamExt};
use twilight_http::Client;
use twilight_model::gateway::{Intents, ShardId};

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

    // Try to load the env file
    if let Err(e) = dotenvy::dotenv() {
        bail!("There was an error loading the env file. Is it present?\n{e}")
    }

    // Try to fetch the Discord Token
    let discord_token = match dotenvy::var("DISCORD_TOKEN") {
        Ok(token) => token,
        Err(e) => bail!(
            "There was an error fetching the Discord Token from the env file. Is it \
	    present?\n{e}"
        ),
    };

    let _database_location = match dotenvy::var("DATABASE_URL") {
        Ok(db) => db,
        Err(e) => bail!(
            "There was an error fetching the database URL from the env file. Is it \
	    present?\n{e}"
        ),
    };

    // Init Twilight HTTP client
    let http = Client::new(discord_token.clone());

    // Connect to db
    // let db_pool = PgConnection::establish(&database_location).unwrap_or_else(|_| panic!("Error \
    // connecting to {database_location}"));

    // Create Bot
    let bot = Bot::new(http).await?;

    // Register Slash Commands
    command::register_commands(bot.clone()).await?;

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

        // Have standby process the event, which will fulfill any futures
        // that are waiting for an event.
        bot.standby.process(&event);

        // Update the cache with the event
        bot.cache.update(&event);

        tokio::spawn(event::dispatcher(bot.clone(), event));
    }

    Ok(())
}


#[hot_lib_reloader::hot_module(dylib = "raccoonbot")]
mod raccoonbot_hot_lib {
	hot_functions_from_file!("raccoonbot/src/lib.rs");
}

#[hot_lib_reloader::hot_module(dylib = "raccoongame")]
mod raccoongame_hot_lib {
	hot_functions_from_file!("raccoongame/src/lib.rs");
}