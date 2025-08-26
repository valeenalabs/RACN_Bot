use crate::user::{RoleLevel, User};
use crate::util::Util;
use crate::{Context, commands};
use anyhow::Result;
use std::mem;
use std::sync::Arc;
use tracing::{debug, error, info, warn};
use twilight_model::channel::message::EmojiReactionType;
use twilight_model::gateway::event::Event;
use twilight_model::gateway::payload::incoming::{ReactionAdd, Ready};
use twilight_model::{
    application::interaction::message_component::MessageComponentInteractionData,
    application::interaction::{Interaction, InteractionData, InteractionType},
    channel::message::MessageFlags,
    gateway::payload::incoming::{InteractionCreate, MessageCreate},
    http::interaction::{InteractionResponse, InteractionResponseType},
};

pub async fn dispatcher(ctx: Arc<Context>, event: Event) -> Result<()> {
    //info!("Received event: {:?}", event);
    match event {
        Event::Ready(ready) => bot_ready(ctx, ready).await?,
        Event::ReactionAdd(reaction) => handle_reaction_add(ctx, reaction).await?,
        Event::MessageCreate(message) => handle_message_create(ctx, message).await?,
        Event::InteractionCreate(interaction) => {
            handle_interaction_create(ctx, interaction).await?
        }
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
    if message.content.to_lowercase().contains("meow") {
        if let Err(e) = ctx
            .http
            .create_message(message.channel_id)
            .content("meow!")
            .reply(message.id)
            .await
        {
            error!("Error sending message: {e}")
        }
    }
    Ok(())
}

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
