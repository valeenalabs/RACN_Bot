use crate::config::UrlCategory;
use crate::context::{Context, PREFIX};
use crate::message_data::{Builder, MessageDataBuilder};
use crate::url_submission_handler::handle_new_submission;
use std::sync::Arc;
use twilight_model::gateway::payload::incoming::{InteractionCreate, MessageCreate, MessageDelete, MessageUpdate, ThreadCreate, ThreadDelete, ThreadUpdate};
use crate::context;

pub(crate) type EventHandlerResult<T> = anyhow::Result<T, anyhow::Error>;


pub async fn handle_message_create(ctx: Arc<Context>, message: Box<MessageCreate>){
	if  message.author.bot {
		return  
	}
	
	if message.content.starts_with(PREFIX) {
		todo!()
	}
	
	if UrlCategory::from_channel(message.channel_id.get()) != UrlCategory::Queue {
		return
	}

	let message_data = MessageDataBuilder::new()
		.set_channel_id(message.channel_id)
		.set_user_id(message.author.id)
		.set_message_id(message.id)
		.set_guild_id(message.guild_id.unwrap())
		.set_message_content(message.content.to_string()).clone().build();
	handle_new_submission(ctx, message_data).await;
}

pub async fn handle_message_update(ctx: Context, message: MessageUpdate) {}

pub async fn handle_message_delete(ctx: Context, message: MessageDelete) {}

pub async fn handle_thread_create(ctx: Context, thread: ThreadCreate) {}

pub async fn handle_thread_update(ctx: Context, thread: ThreadUpdate) {}

pub async fn handle_thread_delete(ctx: Context, thread: ThreadDelete) {}

pub async fn handle_interaction_create(ctx: Context, interaction: InteractionCreate) {}
