mod url_service;
mod command_service;
mod message_data;
mod utils;

use std::{env, error::Error, sync::Arc};
use sqlx::PgPool;
use twilight_cache_inmemory::{DefaultInMemoryCache, ResourceType};
use twilight_gateway::{Event, EventTypeFlags, Intents, Shard, ShardId, StreamExt as _};
use twilight_http::Client as HttpClient;
use twilight_model::gateway::payload::incoming::{InteractionCreate, MessageCreate, MessageDelete, MessageUpdate, ThreadCreate, ThreadDelete, ThreadUpdate};
use twilight_model::id::Id;
use twilight_model::id::marker::ChannelMarker;
use crate::message_data::{Builder, MessageDataBuilder};
use crate::url_service::UrlService;
use crate::utils::constants::channels::{DEV_LINK_TESTING, DEV_ADD_LINKS, DEV_REMOVE_SITES,
                                        DEV_DEAD_SITES};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
	// Initialize the tracing subscriber.
	tracing_subscriber::fmt::init();

	let token = env::var("DISCORD_TOKEN")?;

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
	let db_pool = Arc::new(PgPool::connect(&database_url)).await?;

	let url_service = UrlService::new(Arc::clone(&db_pool), Arc::clone(&http));

	// Since we only care about new messages, make the cache only
	// cache new messages.
	let cache = DefaultInMemoryCache::builder()
		.resource_types(ResourceType::MESSAGE)
		.build();

	// Process each event as they come in.
	while let Some(item) = shard.next_event(EventTypeFlags::all()).await {
		let Ok(event) = item else {
			tracing::warn!(source = ?item.unwrap_err(), "error receiving event");

			continue;
		};

		// Update the cache with the event.
		cache.update(&event);

		tokio::spawn({ async {
			async move {
				match event {
					// Message Events
					Event::MessageCreate(msg) => handle_message_create(&*msg, &url_service),
					Event::MessageUpdate(msg) => handle_message_update(&*msg, &url_service),
					Event::MessageDelete(msg) => handle_message_delete(&*msg, &url_service),

					// Thread Events
					Event::ThreadCreate(thread) => handle_thread_create(&*thread, &url_service),
					Event::ThreadUpdate(thread) => handle_thread_update(&*thread, &url_service),
					Event::ThreadDelete(thread) => handle_message_delete(&*thread, &url_service),

					// Interaction Events
					Event::InteractionCreate(interaction) => handle_interaction_create
						(&*interaction, &url_service),
					_ => {}
				}
			}
		}
		});
	}

	async fn handle_interaction_create(interaction: &InteractionCreate, url_service: &UrlService) {
		 // todo
	}


	Ok(())
}

fn is_submission_channel(channel: Id<ChannelMarker>) -> bool {
	matches!(channel.get() as i64, DEV_ADD_LINKS |
			DEV_LINK_TESTING |
			DEV_REMOVE_SITES | DEV_DEAD_SITES)
}
async fn handle_message_create(message: &MessageCreate, url_service: &UrlService) {
	if is_submission_channel(message.channel_id) {
		let builder =
			MessageDataBuilder::new()
				.set_channel_id(message.channel_id)
				.set_user_id(message.author.id)
				.set_message_id(message.id)
				.set_guild_id(message.guild_id.unwrap())
				.set_message_content((*message.content.to_string()).parse().unwrap());

		let message_data = builder.clone().build();
		url_service.handle_message_create(message_data);
	}

}

async fn handle_message_update(message: &MessageUpdate, url_service: &UrlService) {
	if is_submission_channel(message.channel_id) {
		let builder =
			MessageDataBuilder::new()
				.set_channel_id(message.channel_id)
				.set_user_id(message.author.id)
				.set_message_id(message.id)
				.set_guild_id(message.guild_id.unwrap())
				.set_message_content((*message.content.to_string()).parse().unwrap());

		let message_data = builder.clone().build();
		url_service.handle_message_update(message_data);
	}
}

async fn handle_message_delete(message: &MessageDelete, url_service: &UrlService) {
	if is_submission_channel(message.channel_id) {
		let builder =
			MessageDataBuilder::new()
				.set_channel_id(message.channel_id)
				.set_message_id(message.id);

		let message_data = builder.clone().build();
		url_service.handle_message_delete(message_data);
	}
}

async fn handle_thread_create(thread: &ThreadCreate, url_service: &UrlService) -> anyhow::Result<
	()> {
	if is_submission_channel(thread.parent_id.unwrap()) {
		let body = url_service.http.channel_messages(thread.id).limit(1).await?;
		let msg_vec = body.model().await?;
		let msg = msg_vec?.last();

		let builder =
			MessageDataBuilder::new()
				.set_channel_id(thread.parent_id.unwrap())
				.set_thread_id(thread.id)
				.set_guild_id(thread.guild_id.unwrap())
				.set_user_id(thread.owner_id.unwrap())
				.set_message_content(msg.unwrap().content);

		let message_data = builder.clone().build();
		url_service.handle_message_create(message_data);
	}
}

async fn handle_thread_update(thread: &ThreadUpdate, url_service: &UrlService) -> anyhow::Result<
	()> {
	let a = url_service.http.channel_messages(thread.id).limit(1).await?;
	let b = a.model().await?;
	let c = b.last().clone().unwrap();
	if is_submission_channel(thread.parent_id.unwrap()) {
		let builder =
			MessageDataBuilder::new()
				.set_channel_id(thread.parent_id.unwrap())
				.set_thread_id(thread.id)
				.set_message_content(c.clone().content)
				.set_guild_id(thread.guild_id.unwrap())
				.set_user_id(thread.owner_id.unwrap());

		let message_data = builder.clone().build();
		url_service.handle_message_update(message_data);
	}
}

async fn handle_thread_delete(thread: &ThreadDelete, url_service: &UrlService) {
	if is_submission_channel(thread.parent_id) {

		let builder =
			MessageDataBuilder::new()
				.set_channel_id(thread.parent_id)
				.set_thread_id(thread.id);

		let message_data = builder.clone().build();
		url_service.handle_message_delete(message_data);
	}
}

