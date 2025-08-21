use crate::user::{RoleLevel, User};
use crate::util::Util;
use crate::{
    Context, commands,
    config::UrlCategory,
    constants::DEV_ADD_LINKS,
    constants::{
        DEV_DEAD_SITES, DEV_LINK_TESTING, DEV_REMOVE_SITES, FMHY_ADD_LINKS, FMHY_DEAD_SITES,
        FMHY_EARLY_DEV, FMHY_LINK_TESTING, FMHY_NON_ENG, FMHY_NSFW_ADD_LINKS, FMHY_NSFW_REMOVED,
        FMHY_REMOVE_SITES, FMHY_TO_DO,
    },
    url::handle_new_submission,
};
use anyhow::Result;
use std::mem;
use std::sync::Arc;
use tracing::{debug, info, warn};
use twilight_model::channel::message::EmojiReactionType;
use twilight_model::gateway::event::Event;
use twilight_model::gateway::payload::incoming::{ReactionAdd, Ready, ThreadCreate, ThreadUpdate};
use twilight_model::id::Id;
use twilight_model::{
    application::interaction::message_component::MessageComponentInteractionData,
    application::interaction::{Interaction, InteractionData, InteractionType},
    channel::message::MessageFlags,
    gateway::payload::incoming::{InteractionCreate, MessageCreate},
    http::interaction::{InteractionResponse, InteractionResponseType},
};

fn is_url_channel(channel_id: u64) -> bool {
    matches!(channel_id, |DEV_ADD_LINKS| DEV_LINK_TESTING
        | DEV_REMOVE_SITES
        | DEV_DEAD_SITES
        | FMHY_ADD_LINKS
        | FMHY_LINK_TESTING
        | FMHY_REMOVE_SITES
        | FMHY_DEAD_SITES
        | FMHY_TO_DO
        | FMHY_NSFW_ADD_LINKS
        | FMHY_NSFW_REMOVED
        | FMHY_NON_ENG
        | FMHY_EARLY_DEV
        | 1407387313998139485)
}

pub async fn dispatcher(ctx: Arc<Context>, event: Event) -> Result<()> {
    //info!("Received event: {:?}", event);
    match event {
        Event::Ready(ready) => bot_ready(ctx, ready).await?,
        Event::ReactionAdd(reaction) => handle_reaction_add(ctx, reaction).await?,
        Event::MessageCreate(message) => handle_message_create(ctx, message).await?,
        Event::InteractionCreate(interaction) => {
            handle_interaction_create(ctx, interaction).await?
        }
        Event::ThreadCreate(thread) => handle_thread_create(ctx, thread).await?,
        Event::ThreadUpdate(thread) => handle_thread_update(ctx, thread).await?,
        _ => {}
    }

    Ok(())
}

#[allow(unused)]
async fn bot_ready(ctx: Arc<Context>, ready: Box<Ready>) -> Result<()> {
    info!("Bot is started");
    Ok(())
}

async fn handle_reaction_add(ctx: Arc<Context>, reaction: Box<ReactionAdd>) -> Result<()> {
    let reaction = *reaction;
    //info!("{:?}", reaction.emoji);
    let bookmark = EmojiReactionType::Unicode {
        name: "🔖".to_string(),
    };

    if reaction.emoji == bookmark {
        let guild_id = reaction
            .guild_id
            .map(|id| id.get())
            .unwrap_or_else(|| reaction.channel_id.get());

        Util::send_bookmark(
            ctx,
            reaction.user_id.get(),
            reaction.message_id.get(),
            reaction.channel_id.get(),
            guild_id,
            reaction.message_author_id.unwrap().get(),
        )
        .await?;
    };

    Ok(())
}

pub async fn handle_message_create(ctx: Arc<Context>, message: Box<MessageCreate>) -> Result<()> {
    debug!(
        "MessageCreate event received: channel={}, user={} ({}), guild={:?}, content_len={}",
        message.channel_id.get(),
        message.author.name,
        message.author.id.get(),
        message.guild_id.map(|id| id.get()),
        message.content.len()
    );

    // Skip bot messages
    if message.author.bot {
        debug!("Ignoring bot message from user: {}", message.author.name);
        return Ok(());
    }

    //let mut channel_id = message.channel_id;

    if ctx
        .http
        .channel(message.channel_id)
        .await?
        .model()
        .await?
        .kind
        .is_thread()
    {
        info!("{}", message.channel_id.get())
    }

    if !is_url_channel(message.channel_id.get()) {
        return Ok(());
    }

    let channel_category = UrlCategory::from_channel(message.channel_id.get());
    debug!(
        "Channel {} mapped to category: {:?}",
        message.channel_id.get(),
        channel_category
    );

    if channel_category == UrlCategory::None {
        debug!(
            "Ignoring message in unsupported channel: {} from user: {}",
            message.channel_id.get(),
            message.author.name
        );
        return Ok(());
    }

    debug!(
        "Processing URL submission in channel {} (category: {:?}) from user: {}",
        message.channel_id.get(),
        channel_category,
        message.author.name
    );

    debug!(
        "Message content: {}",
        if message.content.len() > 200 {
            format!(
                "{}... [truncated, total length: {}]",
                &message.content[..200],
                message.content.len()
            )
        } else {
            message.content.clone()
        }
    );

    debug!(
        "Built MessageData for submission processing: msg_id={}, user_id={}",
        message.id.get(),
        message.author.id.get()
    );

    handle_new_submission(
        ctx,
        message.channel_id.get(),
        message.id.get(),
        message.content.clone(),
    )
    .await?;

    Ok(())
}

// pub async fn handle_message_update(ctx: Arc<Context>, message: Box<MessageUpdate>) {}

// pub async fn handle_message_delete(ctx: Arc<Context>, message: MessageDelete) {}

pub async fn handle_thread_create(ctx: Arc<Context>, thread: Box<ThreadCreate>) -> Result<()> {
    // Early return if the thread isn't in an authorized forum or isn't an authorized thread
    //   if !is_url_channel(thread.parent_id.unwrap().get()) || !is_url_channel(thread.id.get()) {
    //      return Ok(());
    //    }

    let messages = ctx.http.channel_messages(thread.id).limit(1).await?;
    let message_id = messages.model().await?.first().unwrap().id;

    let content = ctx
        .http
        .message(thread.id, message_id)
        .await?
        .model()
        .await?
        .content;
    handle_new_submission(ctx, thread.id.get(), message_id.get(), content).await?;

    Ok(())
}

pub async fn handle_thread_update(ctx: Arc<Context>, thread: Box<ThreadUpdate>) -> Result<()> {
    info!("thread update");
    let message_id = thread.last_message_id.unwrap().get();
    let content = ctx
        .http
        .message(thread.id, Id::new(message_id))
        .await?
        .model()
        .await?
        .content;

    handle_new_submission(ctx, thread.id.get(), message_id, content).await?;

    Ok(())
}

// pub async fn handle_thread_delete(ctx: Arc<Context>, thread: ThreadDelete) {}

/// Handler for the interactions
pub async fn handle_interaction_create(
    ctx: Arc<Context>,
    mut interaction: Box<InteractionCreate>,
) -> Result<()> {
    match interaction.kind {
        InteractionType::ApplicationCommand => {
            let interaction = *interaction;
            if let Some(InteractionData::ApplicationCommand(cmd_data)) = interaction.data.clone() {
                commands::dispatcher(ctx, interaction, cmd_data).await?;
            }
        }
        InteractionType::MessageComponent => {
            let data = match mem::take(&mut interaction.data) {
                Some(InteractionData::MessageComponent(data)) => data,
                _ => {
                    warn!("ignoring non-message-component interaction!");
                    return Ok(());
                }
            };

            if let Err(error) = handle_button_interaction(&interaction.clone(), *data, ctx).await {
                tracing::error!(?error, "error while handling button interaction");
            }
        }
        _ => {
            debug!("ignoring interaction type: {:?}", interaction.kind);
        }
    }

    Ok(())
}

/// Handler for button interactions from embeds
async fn handle_button_interaction(
    interaction: &Interaction,
    data: MessageComponentInteractionData,
    ctx: Arc<Context>,
) -> Result<()> {
    let custom_id = &data.custom_id;

    match custom_id.as_str() {
        "DELETE_ALL" => ButtonHandler::delete_all(interaction, ctx).await,
        "DELETE_REPLY" => ButtonHandler::delete_reply(interaction, ctx).await,
        "GET_VALID_LINKS" => ButtonHandler::get_valid_links(interaction, ctx).await,
        unknown => {
            warn!("Unknown button interaction: {}", unknown);
            Ok(())
        }
    }
}

/// Structured button interaction handlers
struct ButtonHandler;

impl ButtonHandler {
    /// Handle DELETE_ALL button - removes message and all associated URLs from memory
    async fn delete_all(interaction: &Interaction, ctx: Arc<Context>) -> Result<()> {
        // Acknowledge the interaction first
        ctx.http
            .interaction(ctx.app_id)
            .create_response(
                interaction.id,
                &interaction.token,
                &InteractionResponse {
                    kind: InteractionResponseType::DeferredUpdateMessage,
                    data: None,
                },
            )
            .await?;

        if let Some(message) = &interaction.message {
            // interaction clone
            let interaction = interaction.clone();

            // message marker of the original message
            let original_message_marker =
                message.reference.as_ref().and_then(|ref_| ref_.message_id);

            // message object
            let original_message = ctx.http.message(
                interaction.channel.unwrap().id,
                original_message_marker.unwrap(),
            );

            // reference to the author of the original message
            let author_marker = original_message.await?.model().await?.author.id;

            // user marker of the user who triggered the interaction
            let interaction_user_marker = interaction.member.clone().unwrap().user.unwrap().id;

            // guild_id in u64 format
            let interaction_guild_id = interaction.guild_id.unwrap().get();

            let user_role_level = User::get_role_level(
                ctx.clone(),
                interaction_user_marker.get(),
                interaction_guild_id,
            )
            .await?;

            // if the user isn't the author of the message or is below First Mate role, return
            if author_marker.get() != interaction_user_marker.get()
                && user_role_level < RoleLevel::Tester
            {
                return Ok(());
            }

            if let Some(user_msg_id) = original_message_marker {
                let _ = ctx
                    .clone()
                    .http
                    .delete_message(message.channel_id, user_msg_id)
                    .await;
            }

            ctx.http
                .delete_message(message.channel_id, message.id)
                .await?;
        }

        Ok(())
    }

    /// Handle DELETE_REPLY button - only deletes the bot's reply message
    async fn delete_reply(interaction: &Interaction, ctx: Arc<Context>) -> Result<()> {
        // Acknowledge the interaction first
        ctx.http
            .interaction(ctx.app_id)
            .create_response(
                interaction.id,
                &interaction.token,
                &InteractionResponse {
                    kind: InteractionResponseType::DeferredUpdateMessage,
                    data: None,
                },
            )
            .await?;

        // Delete just the bot's reply message
        if let Some(message) = &interaction.message {
            ctx.http
                .delete_message(message.channel_id, message.id)
                .await?;
            info!("Deleted reply message {}", message.id);
        }

        Ok(())
    }

    /// Handle GET_VALID_LINKS button - shows only non-duplicate URLs
    async fn get_valid_links(interaction: &Interaction, ctx: Arc<Context>) -> Result<()> {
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
                ctx.http
                    .interaction(ctx.app_id)
                    .create_response(
                        interaction.id,
                        &interaction.token,
                        &InteractionResponse {
                            kind: InteractionResponseType::ChannelMessageWithSource,
                            data: Some(
                                twilight_model::http::interaction::InteractionResponseData {
                                    content: Some(response_content),
                                    flags: Some(MessageFlags::EPHEMERAL),
                                    ..Default::default()
                                },
                            ),
                        },
                    )
                    .await?;
            } else {
                // No URLs found in cache
                ctx.http
                    .interaction(ctx.app_id)
                    .create_response(
                        interaction.id,
                        &interaction.token,
                        &InteractionResponse {
                            kind: InteractionResponseType::ChannelMessageWithSource,
                            data: Some(
                                twilight_model::http::interaction::InteractionResponseData {
                                    content: Some(
                                        "No valid URLs found or data has expired.".to_string(),
                                    ),
                                    flags: Some(MessageFlags::EPHEMERAL),
                                    ..Default::default()
                                },
                            ),
                        },
                    )
                    .await?;
            }
        }

        Ok(())
    }
}
