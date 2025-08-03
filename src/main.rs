mod command_service;
mod message_data;
mod url_service;
mod constants;
mod db_operations;
mod utils;

use crate::{
	message_data::{Builder, MessageDataBuilder},
	url_service::UrlService,
	constants::channels::{
		DEV_ADD_LINKS, DEV_DEAD_SITES, DEV_LINK_TESTING, DEV_REMOVE_SITES,
	}
};
use anyhow::Error;
use sqlx::PgPool;
use std::{
	sync::Arc
};
use std::time::Duration;
use iter_tools::{Itertools};
use tokio::time;
use tracing::{info};
use twilight_cache_inmemory::{DefaultInMemoryCache, InMemoryCache, ResourceType};
use twilight_gateway::{Event, EventTypeFlags, Intents, Shard, ShardId, StreamExt as _};
use twilight_http::Client as HttpClient;
use twilight_model::{
	gateway::payload::incoming::{
		InteractionCreate, MessageCreate, MessageDelete, MessageUpdate, ThreadCreate, ThreadDelete,
		ThreadUpdate,
	},
	id::Id,
	id::marker::ChannelMarker,
	application::interaction::{InteractionData, InteractionType}
};
use twilight_model::id::marker::MessageMarker;
use twilight_util::builder::embed::{EmbedAuthorBuilder, EmbedBuilder, EmbedFieldBuilder};
use crate::constants::bots::DEV_BOT_ID;

#[derive(Debug)]
pub struct Service {
	http: Arc<HttpClient>,
	db_pool: Arc<PgPool>
}

impl Service {
	pub fn new(http: Arc<HttpClient>, db_pool: Arc<PgPool>) -> Self {
		Self {
			http,
			db_pool
		}
	}
}

impl Clone for Service {
	fn clone(&self) -> Self {
		Self {
			http: self.http.clone(),
			db_pool: self.db_pool.clone()
		}
	}
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize the tracing subscriber.
    tracing_subscriber::fmt::init();

    let token = dotenvy::var("DISCORD_TOKEN")?;

    // Use intents to only receive guild message events.
    let mut shard = Shard::new(
        ShardId::ONE,
        token.clone(),
        Intents::GUILD_MESSAGES | Intents::MESSAGE_CONTENT,
    );

    // HTTP is separate from the gateway, so create a new client.
    let http = Arc::new(HttpClient::new(token));
    let database_url = dotenvy::var("DATABASE_URL").expect("DATABASE_URL must be set!");
    let db_pool = Arc::new(PgPool::connect(&database_url).await?);
	let service = Arc::new(Service::new(Arc::clone(&http), Arc::clone(&db_pool)));

	// Cache
    let cache = Arc::new(DefaultInMemoryCache::builder()
        .resource_types(ResourceType::MESSAGE | ResourceType::CHANNEL)
	    .message_cache_size(10000)
        .build());

    // Process each event as they come in.
    while let Some(item) = shard.next_event(EventTypeFlags::all()).await {
        let Ok(event) = item else {
            tracing::warn!(source = ?item.unwrap_err(), "error receiving event");
            continue;
        };

        tokio::spawn({
            let service = service.clone();
	        let cache  = Arc::clone(&cache);
            async move {
                match &event {
	                Event::Ready(..) => {
		                info!("Bot is ready!");
	                },
                    // Message Events
                    Event::MessageCreate(msg) => {
	                    info!("Event: MessageCreate");
	                    cache.update(&event);
	                    handle_message_create(msg, &service).await
                    },
                    Event::MessageUpdate(msg) => {
	                    info!("Event: MessageUpdate");
	                    cache.update(&event);
	                    handle_message_update(msg, &service, cache)
		                    .await
                    },
                    Event::MessageDelete(msg) => {
	                    info!("Event: MessageDelete");
	                    handle_message_delete(msg, &service, cache.clone()).await;
	                    cache.update(&event);

                    },

                    // Thread Events
                    Event::ThreadCreate(thread) => {
	                    info!("Event: ThreadCreate");
	                    cache.update(&event);
	                    handle_thread_create(thread, &service)
		                    .await
		                    .expect("")

                    },
                    Event::ThreadUpdate(thread) => {
	                    info!("Event: ThreadUpdate");
	                    cache.update(&event);
	                    handle_thread_update(thread, &service)
		                    .await
		                    .expect("")
                    },
                    Event::ThreadDelete(thread) => {
	                        info!("Event: ThreadDelete");
		                    handle_thread_delete(thread, &service).await;
		                    cache.update(&event);
                    }

                    // Interaction Events
                    Event::InteractionCreate(interaction) =>
	                    {
		                    info!("Event: IntereactionCreate");
		                    cache.update(&event);
		                    handle_interaction_create(interaction, &service)
			                    .await },

                    _ => {}
                }
            }
        });
    }

    Ok(())
}

fn is_submission_channel(channel: Id<ChannelMarker>) -> bool {
    matches!(
        channel.get(),
        DEV_ADD_LINKS | DEV_LINK_TESTING | DEV_REMOVE_SITES | DEV_DEAD_SITES
    )
}
async fn handle_message_create(message: &MessageCreate, service: &Arc<Service>) {
    if is_submission_channel(message.channel_id) {
	    info!("Entering handle msg create");
	    if message.author.bot { return; }
        let builder = MessageDataBuilder::new()
            .set_channel_id(message.channel_id)
            .set_user_id(message.author.id)
            .set_message_id(message.id)
            .set_guild_id(message.guild_id.unwrap())
            .set_message_content((*message.content.to_string()).parse().unwrap())
            .clone()
            .build();
	    UrlService::new(Arc::clone(service)).handle_message_create(builder).await;
    }
}

#[allow(unused, unreachable_code)]
async fn handle_message_update(message: &MessageUpdate, service: &Arc<Service>, cache:
Arc<InMemoryCache>) {
	return;
    if is_submission_channel(message.channel_id) {
	    if message.author.bot { return }
        let builder = MessageDataBuilder::new()
            .set_channel_id(message.channel_id)
            .set_user_id(message.author.id)
            .set_message_id(message.id)
            .set_guild_id(message.guild_id.unwrap())
            .set_message_content((*message.content.to_string()).parse().unwrap())
            .clone()
            .build();
	    UrlService::new(Arc::clone(service)).handle_message_update(builder, cache);
    }
}

async fn handle_message_delete(message: &MessageDelete, service: &Arc<Service>, cache: Arc<InMemoryCache>) {
	let _message = cache.message(message.id).unwrap();
	if _message.author() == DEV_BOT_ID {
		return;
	}

	if is_submission_channel(message.channel_id) {
		// Check if this message has valid URLs (= intentional deletion)
		let valid_urls = constants::VALID_URLS_MESSAGE
			.write().await
			.remove(&message.id.get()); // Remove and get the URLs

		if let Some(urls) = valid_urls {
			if message.channel_id == DEV_ADD_LINKS {
				// This was intentional deletion - send reply with valid URLs
				let user_id = _message.author(); // Get from cached message
				let channel_id = message.channel_id;

				let urls_text = urls.iter().join("\n");

				//	let embed_thumbnail = utils::get_avatar_url(service.http.clone(), user_id).await;
				let embed_field = EmbedFieldBuilder::new("", urls_text);
				let embed_author = EmbedAuthorBuilder::new(
					utils::get_display_name(service.http.clone(), user_id).await
				);
				let embed = EmbedBuilder::new()
					.title("🌟 Here's the valid links")
					.field(embed_field)
					.author(embed_author)
					.build();

				if let Err(e) = service.http.clone()
				                       .create_message(channel_id)
				                       .embeds(&[embed])
				                       .await
				{
					tracing::error!("Error while sending message: {e}");
				}
			}
		} else {
			// No valid URLs found = user deletion, clean up database
			let message_data = MessageDataBuilder::new()
				.set_message_id(message.id)
				.set_channel_id(message.channel_id)
				.set_message_content(cache.message(message.id).unwrap().content().parse().unwrap_or_default()).clone()
				.build();
			UrlService::new(Arc::clone(service)).handle_message_delete(message_data).await;
		}
	}
}


async fn handle_thread_create(
	thread: &ThreadCreate,
	service: &Arc<Service>,
) -> Result<(), Error> {
    if is_submission_channel(thread.parent_id.unwrap()) {
        let body = service
            .http
            .channel_messages(thread.id)
            .limit(1)
            .await?;
        let msg_vec = body.model().await?;
        let msg = msg_vec.last().unwrap();

        let builder = MessageDataBuilder::new()
            .set_channel_id(thread.parent_id.unwrap())
            .set_thread_id(thread.id)
            .set_guild_id(thread.guild_id.unwrap())
            .set_user_id(thread.owner_id.unwrap())
            .set_message_content(msg.to_owned().content)
            .clone()
            .build();
	    UrlService::new(Arc::clone(service)).handle_message_create(builder).await;

    }
    Ok(())
}

async fn handle_thread_update(
	thread: &ThreadUpdate,
	service: &Arc<Service>,
) -> anyhow::Result<()> {
    let a = service
        .http
        .channel_messages(thread.id)
        .limit(1)
        .await?;
    let b = a.model().await?;
    let c = b.last().unwrap();
    if is_submission_channel(thread.parent_id.unwrap()) {
        let builder = MessageDataBuilder::new()
            .set_channel_id(thread.parent_id.unwrap())
            .set_thread_id(thread.id)
            .set_message_content(c.clone().content)
            .set_guild_id(thread.guild_id.unwrap())
            .set_user_id(thread.owner_id.unwrap())
            .clone()
            .build();
	 //   UrlService::new(Arc::clone(service)).handle_message_update(builder);

    }
    Ok(())
}

async fn handle_thread_delete(thread: &ThreadDelete, service: &Arc<Service>) {
    if is_submission_channel(thread.parent_id) {
        let builder = MessageDataBuilder::new()
            .set_channel_id(thread.parent_id)
            .set_thread_id(thread.id)
            .clone()
            .build();

	    //UrlService::new(Arc::clone(service)).handle_message_delete(builder);

    }
}

// Interaction Create, aka user interacts with an embed button
async fn handle_interaction_create(interaction: &InteractionCreate, service: &Arc<Service>) {
	if interaction.kind == InteractionType::MessageComponent {
		if let Some(InteractionData::MessageComponent(component_data)) = &interaction.data {

			if component_data.custom_id.as_str() == "partial_remove_message" {
				if let Some(message) = &interaction.message {
					let message_id = message.id;
					let channel_id = message.channel_id;
					utils::delete_message(service.clone(), channel_id, message_id).await;
				}
			}
			// The 'X' button in the bot message
			if component_data.custom_id.as_str() == "remove_message" {
				if let Some(message) = &interaction.message {
					// Message IDs
					let user_message_id = interaction
						.message
						.as_ref() // Convert Option<Message> to Option<&Message>
						.and_then(|msg| msg.reference.as_ref()) // Get Option<&MessageReference>
						.and_then(|ref_data| ref_data.message_id);
					let bot_message_id: Option<Id<MessageMarker>> = Some(interaction.message.clone()
						.unwrap().id);

					// Channel ID
					let channel_id = interaction.channel.clone().unwrap().id;

					// User IDs
					let user_id = interaction.member.clone().unwrap().user.unwrap().id;
					// let bot_id = constants::bots::DEV_BOT_ID;

					// Deletes the bot message if it's present
					if let Some(message_id) = bot_message_id {
						utils::delete_message(service.clone(), channel_id,
						                      message_id).await;
					}

					// If the user message still exists at this point, it gets deleted
					// Also, if the user message contains valid urls, the bot will send another
					// message
					if let Some(message_id) = user_message_id {
						utils::delete_message(service.clone(), channel_id, message_id)
							.await;
					}
				}
			}
		}
	}
}
