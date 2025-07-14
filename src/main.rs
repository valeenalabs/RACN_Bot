mod database;
mod discord_ids;
mod link_module;

//use crate::link_module::link_verification;
use crate::discord_ids::{BOT_ID, DEV_ADD_LINKS};
use crate::link_module::url_processor;
use EmojiReactionType::Custom;
use sqlx::sqlite::SqlitePool;
use std::{env, error::Error, sync::Arc};
use tracing::Instrument;
use twilight_cache_inmemory::{DefaultInMemoryCache, ResourceType};
use twilight_gateway::{Event, EventTypeFlags, Intents, Shard, ShardId, StreamExt as _};
use twilight_http::Client as HttpClient;
use twilight_http::request::channel::reaction::RequestReactionType;
use twilight_model::application::interaction::{InteractionData, InteractionType};
use twilight_model::channel::message::EmojiReactionType;
use twilight_model::http::interaction::{InteractionResponse, InteractionResponseType};
use twilight_model::id::Id;
use twilight_model::id::marker::ChannelMarker;

const PREFIX: char = '~';
const ADD_LINKS: Id<ChannelMarker> = Id::new(1390113377300381787);

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv::dotenv().ok();
    tracing_subscriber::fmt::init();

    let pool = Arc::new(SqlitePool::connect(&env::var("DATABASE_URL")?).await?);
    //database::initialize_database(&pool).await?;

    let token = env::var("DISCORD_TOKEN")?;

    let mut shard = Shard::new(
        ShardId::ONE,
        token.clone(),
        Intents::GUILD_MESSAGES | Intents::MESSAGE_CONTENT,
    );

    let http = Arc::new(HttpClient::new(token));

    let cache = DefaultInMemoryCache::builder()
        .resource_types(ResourceType::MESSAGE)
        .build();

    while let Some(item) = shard.next_event(EventTypeFlags::all()).await {
        let Ok(event) = item else {
            tracing::warn!(source = ?item.unwrap_err(), "error receiving event");

            continue;
        };

        cache.update(&event);

        tokio::spawn(handle_event(event, Arc::clone(&http), Arc::clone(&pool)));
    }

    Ok(())
}

async fn handle_event(
    event: Event,
    http: Arc<HttpClient>,
    pool: Arc<SqlitePool>,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    #[allow(clippy::single_match)]
    match event {
        Event::MessageCreate(msg) => {
            if !msg.author.bot {
                if msg.content.starts_with(PREFIX) {
                } else if msg.channel_id == ADD_LINKS {
                    let _ = url_processor(&msg, &pool, &http).await.is_ok();
                }
            }
        }

        Event::InteractionCreate(interaction) => match interaction.kind {
            InteractionType::MessageComponent => {
                if let Some(InteractionData::MessageComponent(data)) = &interaction.data {
                    if data.custom_id == "remove_message" {
                        let channel_id = interaction.message.as_ref().unwrap().channel_id;
                        let msg_id = interaction.message.as_ref().unwrap().id;

                        match http.delete_message(channel_id, msg_id).await {
                            Ok(_) => {
                                eprintln!("Deleted message!");
                            }
                            Err(e) => {
                                eprintln!("Error while deleting msg: {e:?}");
                            }
                        }

                        // You must respond to the interaction
                        let response = InteractionResponse {
                            kind: InteractionResponseType::DeferredUpdateMessage,
                            data: None,
                        };

                        if let Err(e) = http
                            .interaction(interaction.application_id)
                            .create_response(interaction.id, &interaction.token, &response)
                            .await
                        {
                            eprintln!("Failed to respond to interaction: {e:?}");
                        }
                    }
                }
            }
            _ => {}
        },

        Event::ReactionAdd(reaction) => {
            if reaction.channel_id == DEV_ADD_LINKS
                || reaction.message_author_id == Option::from(BOT_ID)
            {
                let emoji = &EmojiReactionType::Unicode {
                    name: "❌".parse().unwrap(),
                };
                if &reaction.emoji == emoji {
                    println!("X pressed!")
                }
            }
        }

        _ => {}
    }

    Ok(())
}
