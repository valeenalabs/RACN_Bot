use std::mem;
use crate::config::UrlCategory;
use crate::context::{Context, PREFIX};
use crate::message_data::{Builder, MessageDataBuilder};
use crate::url_submission_handler::{handle_new_submission, handle_message_edit};
use std::sync::Arc;
use anyhow::bail;
use twilight_model::application::interaction::{Interaction, InteractionData, InteractionType};
use twilight_model::application::interaction::application_command::CommandData;
use twilight_model::application::interaction::message_component::MessageComponentInteractionData;
use twilight_model::gateway::payload::incoming::{InteractionCreate, MessageCreate, MessageDelete, MessageUpdate, ThreadCreate, ThreadDelete, ThreadUpdate};
use twilight_model::http::interaction::{InteractionResponse, InteractionResponseType};
use twilight_model::channel::message::MessageFlags;
use twilight_util::builder::InteractionResponseDataBuilder;
use crate::commands::FMBYCommand;

pub(crate) type EventHandlerResult<T> = anyhow::Result<T, anyhow::Error>;


pub async fn handle_message_create(ctx: Arc<Context>, message: Box<MessageCreate>){
	tracing::debug!("MessageCreate event received: channel={}, user={} ({}), guild={:?}, content_len={}", 
		message.channel_id.get(), 
		message.author.name,
		message.author.id.get(),
		message.guild_id.map(|id| id.get()),
		message.content.len()
	);

	// Skip bot messages
	if  message.author.bot {
		tracing::debug!("Ignoring bot message from user: {}", message.author.name);
		return
	}

	// Handle prefix commands (not implemented yet)
	if message.content.starts_with(PREFIX) {
		let prefix_len = PREFIX.len_utf8();
		tracing::debug!("Prefix command detected from {}: '{}'", 
			message.author.name, 
			&message.content[..prefix_len.min(50).min(message.content.len())]
		);
		todo!()
	}

	let channel_category = UrlCategory::from_channel(message.channel_id.get());
	tracing::debug!("Channel {} mapped to category: {:?}", message.channel_id.get(), channel_category);
	
	if channel_category == UrlCategory::None {
		tracing::debug!("Ignoring message in unsupported channel: {} from user: {}", 
			message.channel_id.get(), 
			message.author.name
		);
		return
	}

	tracing::info!("Processing URL submission in channel {} (category: {:?}) from user: {}", 
		message.channel_id.get(), 
		channel_category, 
		message.author.name
	);

	tracing::debug!("Message content: {}", 
		if message.content.len() > 200 { 
			format!("{}... [truncated, total length: {}]", &message.content[..200], message.content.len())
		} else { 
			message.content.clone() 
		}
	);

	let message_data = MessageDataBuilder::new()
		.set_channel_id(message.channel_id)
		.set_user_id(message.author.id)
		.set_message_id(message.id)
		.set_guild_id(message.guild_id.unwrap())
		.set_message_content(message.content.to_string()).clone().build();
		
	tracing::debug!("Built MessageData for submission processing: msg_id={}, user_id={}", 
		message.id.get(), 
		message.author.id.get()
	);
	
	handle_new_submission(ctx, message_data).await;
}

pub async fn handle_message_update(ctx: Arc<Context>, message: Box<MessageUpdate>) {
	// Only process messages in monitored channels
	let url_category = UrlCategory::from_channel(message.channel_id.get());
	if url_category == UrlCategory::None {
		return;
	}

	// Extract message content - check if content is empty
	let new_content = message.content.clone();
	if new_content.is_empty() {
		tracing::debug!("Message edit has empty content, skipping");
		return;
	}

	tracing::debug!("Message edit detected: channel={}, message_id={}",
		message.channel_id, message.id);

	// Create MessageData directly - MessageUpdate derefs to Message
	let message_data = crate::message_data::MessageData::new(
		message.channel_id.get(),
		Some(message.author.id.get()),
		Some(message.id.get()),
		None, // thread_id
		message.guild_id.map(|g| g.get()),
		Some(new_content),
	);

	// Handle the message edit
	if let Err(e) = handle_message_edit(ctx, message_data).await {
		tracing::error!("Failed to handle message edit: {}", e);
	}
}

pub async fn handle_message_delete(ctx: Arc<Context>, message: MessageDelete) {}

pub async fn handle_thread_create(ctx: Arc<Context>, thread: Box<ThreadCreate>) {}

pub async fn handle_thread_update(ctx: Arc<Context>, thread: Box<ThreadUpdate>) {}

pub async fn handle_thread_delete(ctx: Arc<Context>, thread: ThreadDelete) {}

pub async fn handle_interaction_create(ctx: Arc<Context>, mut interaction: Box<InteractionCreate>) {
	match interaction.kind {
		InteractionType::ApplicationCommand => {
			let data = match mem::take(&mut interaction.data) {
				Some(InteractionData::ApplicationCommand(data)) => *data,
				_ => {
					tracing::warn!("ignoring non-command interaction!");
					return;
				}
			};

			if let Err(error) = handle_command(&interaction.clone(), data, ctx).await {
				tracing::error!(?error, "error while handling command");
			}
		},
		InteractionType::MessageComponent => {
			let data = match mem::take(&mut interaction.data) {
				Some(InteractionData::MessageComponent(data)) => data,
				_ => {
					tracing::warn!("ignoring non-message-component interaction!");
					return;
				}
			};

			if let Err(error) = handle_button_interaction(&interaction.clone(), *data, ctx).await {
				tracing::error!(?error, "error while handling button interaction");
			}
		},
		_ => {
			tracing::debug!("ignoring interaction type: {:?}", interaction.kind);
		}
	}
}

async fn handle_command(interaction: &Interaction, data: CommandData, ctx: Arc<Context>) ->
                                                                                        anyhow::Result<()> {
	match data.name.as_str() {
		"fmby" => FMBYCommand::handle(interaction, data, ctx).await,
		name => bail!("unknown command: {}", name)
	}
}

/// Handler for button interactions from embeds
async fn handle_button_interaction(
	interaction: &Interaction,
	data: MessageComponentInteractionData,
	ctx: Arc<Context>
) -> anyhow::Result<()> {
	let custom_id = &data.custom_id;

	match custom_id.as_str() {
		"DELETE_ALL" => ButtonHandler::delete_all(interaction, ctx).await,
		"DELETE_REPLY" => ButtonHandler::delete_reply(interaction, ctx).await,
		"GET_VALID_LINKS" => ButtonHandler::get_valid_links(interaction, ctx).await,
		unknown => {
			tracing::warn!("Unknown button interaction: {}", unknown);
			Ok(())
		}
	}
}

/// Structured button interaction handlers
struct ButtonHandler;

impl ButtonHandler {
	/// Handle DELETE_ALL button - removes message and all associated URLs from memory
	async fn delete_all(interaction: &Interaction, ctx: Arc<Context>) -> anyhow::Result<()> {
		// Acknowledge the interaction first
		ctx.http.interaction(ctx.application_id)
			.create_response(
				interaction.id,
				&interaction.token,
				&twilight_model::http::interaction::InteractionResponse {
					kind: twilight_model::http::interaction::InteractionResponseType::DeferredUpdateMessage,
					data: None,
				},
			)
			.await?;

		// Get the original message ID from the interaction
		if let Some(message) = &interaction.message {
			// Remove URLs from memory cache
			ctx.remove_valid_urls(message.id.get()).await;

			// Delete the message
			ctx.http.delete_message(message.channel_id, message.id).await?;

			tracing::info!("Deleted message {} and cleared associated URLs", message.id);
		}

		Ok(())
	}

	/// Handle DELETE_REPLY button - only deletes the bot's reply message
	async fn delete_reply(interaction: &Interaction, ctx: Arc<Context>) -> anyhow::Result<()> {
		// Acknowledge the interaction first
		ctx.http.interaction(ctx.application_id)
			.create_response(
				interaction.id,
				&interaction.token,
				&twilight_model::http::interaction::InteractionResponse {
					kind: twilight_model::http::interaction::InteractionResponseType::DeferredUpdateMessage,
					data: None,
				},
			)
			.await?;

		// Delete just the bot's reply message
		if let Some(message) = &interaction.message {
			ctx.http.delete_message(message.channel_id, message.id).await?;
			tracing::info!("Deleted reply message {}", message.id);
		}

		Ok(())
	}

	/// Handle GET_VALID_LINKS button - shows only non-duplicate URLs
	async fn get_valid_links(interaction: &Interaction, ctx: Arc<Context>) -> anyhow::Result<()> {
		// Get the original message ID from the interaction message
		if let Some(message) = &interaction.message {
			// Try to get valid URLs from memory cache
			if let Some(valid_urls) = ctx.get_valid_urls(message.id.get()).await {
				let response_content = if valid_urls.is_empty() {
					"No valid (non-duplicate) URLs found.".to_string()
				} else {
					format!("**Valid URLs:**\n{}", valid_urls.join("\n"))
				};

				// Send response with valid URLs
				ctx.http.interaction(ctx.application_id)
					.create_response(
						interaction.id,
						&interaction.token,
						&twilight_model::http::interaction::InteractionResponse {
							kind: twilight_model::http::interaction::InteractionResponseType::ChannelMessageWithSource,
							data: Some(twilight_model::http::interaction::InteractionResponseData {
								content: Some(response_content),
								flags: Some(twilight_model::channel::message::MessageFlags::EPHEMERAL),
								..Default::default()
							}),
						},
					)
					.await?;
			} else {
				// No URLs found in cache
				ctx.http.interaction(ctx.application_id)
					.create_response(
						interaction.id,
						&interaction.token,
						&twilight_model::http::interaction::InteractionResponse {
							kind: twilight_model::http::interaction::InteractionResponseType::ChannelMessageWithSource,
							data: Some(twilight_model::http::interaction::InteractionResponseData {
								content: Some("No valid URLs found or data has expired.".to_string()),
								flags: Some(twilight_model::channel::message::MessageFlags::EPHEMERAL),
								..Default::default()
							}),
						},
					)
					.await?;
			}
		}

		Ok(())
	}
}