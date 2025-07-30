mod command_service;
mod message_data;
mod url_service;
mod utils;
mod db_operations;

use crate::{
	message_data::{Builder, MessageDataBuilder},
	url_service::UrlService,
	utils::constants::channels::{
		DEV_ADD_LINKS, DEV_DEAD_SITES, DEV_LINK_TESTING, DEV_REMOVE_SITES,
	}
};
use anyhow::Error;
use sqlx::PgPool;
use std::{sync::Arc};
use iter_tools::Itertools;
use tokio::task::coop::has_budget_remaining;
use tracing::{info, Instrument};
use twilight_cache_inmemory::{DefaultInMemoryCache, InMemoryCache, ResourceType};
use twilight_gateway::{Event, EventTypeFlags, Intents, Shard, ShardId, StreamExt as _};
use twilight_http::Client as HttpClient;
use twilight_http::request::channel::reaction::RequestReactionType;
use twilight_model::{
	gateway::payload::incoming::{
		InteractionCreate, MessageCreate, MessageDelete, MessageUpdate, ThreadCreate, ThreadDelete,
		ThreadUpdate,
	},
	id::Id,
	id::marker::ChannelMarker
};
use twilight_model::application::interaction::{InteractionData, InteractionType};
use twilight_model::channel::message::embed::EmbedField;
use twilight_model::channel::message::EmojiReactionType;
use twilight_model::gateway::event;
use twilight_model::http::interaction::{InteractionResponse, InteractionResponseType};
use twilight_model::id::marker::EmojiMarker;
use twilight_util::builder::embed::{EmbedAuthorBuilder, EmbedBuilder, EmbedFieldBuilder, ImageSource};
use crate::utils::constants::bots::DEV_BOT_ID;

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

    // TODO : pull wiki urls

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
	Arc::new(Arc::clone(&service));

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
            let _service = service.clone();
	        let _cache  = Arc::clone(&cache);
            async move {
                match &event {
	                Event::Ready(..) => info!("Bot is ready!"),

                    // Message Events
                    Event::MessageCreate(msg) => {
	                    _cache.update(&event);
	                    handle_message_create(msg, &_service).await
                    },
                    Event::MessageUpdate(msg) => {
	                    _cache.update(&event);
	                    handle_message_update(msg, &_service, _cache)
		                    .await
                    },
                    Event::MessageDelete(msg) => {
	                    handle_message_delete(msg, &_service, _cache.clone()).await;
	                    _cache.update(&event);

                    },

                    // Thread Events
                    Event::ThreadCreate(thread) => {
	                    _cache.update(&event);
	                    handle_thread_create(thread, &_service)
		                    .await
		                    .expect("")

                    },
                    Event::ThreadUpdate(thread) => {
	                    _cache.update(&event);
	                    handle_thread_update(thread, &_service)
		                    .await
		                    .expect("")
                    },
                    Event::ThreadDelete(thread) => {
	                    {
		                    handle_thread_delete(thread, &_service).await;
		                    _cache.update(&event);
	                    }
                    }

                    // Interaction Events
                    Event::InteractionCreate(interaction) =>
	                    {
		                    _cache.update(&event);
		                    handle_interaction_create(interaction, &_service)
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
        channel.get() as i64,
        DEV_ADD_LINKS | DEV_LINK_TESTING | DEV_REMOVE_SITES | DEV_DEAD_SITES
    )
}
async fn handle_message_create(message: &MessageCreate, service: &Arc<Service>) {

    if is_submission_channel(message.channel_id) {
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
	    let message_data = MessageDataBuilder::new()
		    .set_message_id(message.id)
		    .set_channel_id(message.channel_id)
		    .set_message_content(cache.message(message.id).unwrap().content().parse().unwrap_or_default())
		    .clone().build();
	    UrlService::new(Arc::clone(service)).handle_message_delete(message_data).await;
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

async fn handle_interaction_create(interaction: &InteractionCreate, service: &Arc<Service>) {
	if interaction.kind == InteractionType::MessageComponent {
		if let Some(InteractionData::MessageComponent(component_data)) = &interaction.data {
			// The 'X' button in the bot message
			if component_data.custom_id.as_str() == "remove_message" {
				if let Some(message) = &interaction.message {
					let original_message_id = interaction
						.message
						.as_ref() // Convert Option<Message> to Option<&Message>
						.and_then(|msg| msg.reference.as_ref()) // Get Option<&MessageReference>
						.and_then(|ref_data| ref_data.message_id); // Get Option<Id<MessageMarker>>

					// Get the message object
					let message_object = service.http.message(message.channel_id,
					                                          original_message_id
						.unwrap()).await
					                            .unwrap().model().await.unwrap();
					message_object.reactions.iter().collect_vec();
					// Get the embeds of the bot message
					let bot_embed = &interaction.message.clone().unwrap().embeds;

					// This deletes the user message
					if let Err(e) = service.http.delete_message(interaction.channel.clone()
						.unwrap().id, original_message_id.unwrap()).await {
						tracing::error!("Error deleting message: {e}");
					}

					// This deletes the bot message
					if let Err(e) = service.http.delete_message(message.channel_id, message.id)
						.await {
						tracing::error!("Error deleting message: {e}");
					}

					// Loop through the bot embeds; if there's a field with valid links, it's
					// going to resend it
					for embed in bot_embed {
						for field in &embed.fields {
							if field.name.contains("Valid Links") {
								// Create a new EmbedField with the values from the bot message
								let new_field = EmbedFieldBuilder::new(field.clone().name, field.clone().value);

								// Simpler way to get the user object later
								let user = &interaction.member.clone().unwrap().user.unwrap();

								// Format the avatar URL
								let avatar_url = format!("https://cdn.discordapp\
								.com/avatars/{}/{}.png", user.clone().id, user.clone().avatar.unwrap());

								// Transform the avatar into an ImageSource to use into the embed
								let author_avatar= ImageSource::url(avatar_url).unwrap();

								// Then finally create the embed
								let new_embed = EmbedBuilder::new()
									.author(EmbedAuthorBuilder::new(user.clone().name))
									.thumbnail(author_avatar)
									.title("🌟 Here's the valid links")
									.field(new_field)
									.build();

								// Send the new message and log the error if needed
								if let Err(e) = service.http.create_message(interaction.channel
									.clone().unwrap().id)
								               .embeds(&[new_embed]).await {
									tracing::error!("Error sending message: {e}");
								}
							}
						}
					}
				}
			}
		}
	}
}
