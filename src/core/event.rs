use crate::{Bot, command, util::Util};
use anyhow::{Context, Result, bail};
use std::sync::Arc;
use tracing::{error, info};
use twilight_model::{
    application::interaction::{InteractionData, InteractionType},
    channel::message::EmojiReactionType,
    gateway::event::Event,
    gateway::payload::incoming::MessageCreate,
    gateway::payload::incoming::{InteractionCreate, ReactionAdd, Ready},
    id::Id,
    id::marker::{ChannelMarker, GuildMarker, MessageMarker, UserMarker},
};

pub async fn dispatcher(bot: Arc<Bot>, event: Event) -> Result<()> {
    //info!("Received event: {:?}", event);
    match event {
        Event::Ready(ready) => bot_ready(bot, ready).await?,
        Event::ReactionAdd(reaction) => handle_reaction_add(bot, reaction).await?,
        Event::MessageCreate(message) => handle_message_create(bot, message).await?,
        Event::InteractionCreate(interaction) => handle_interaction(bot, *interaction).await?,
        _ => {}
    }

    Ok(())
}

#[allow(unused)]
async fn bot_ready(bot: Arc<Bot>, ready: Box<Ready>) -> Result<()> {
    info!("Bot is started");
    Ok(())
}

async fn handle_reaction_add(bot: Arc<Bot>, reaction: Box<ReactionAdd>) -> Result<()> {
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
            bot,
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

pub async fn handle_message_create(bot: Arc<Bot>, message: Box<MessageCreate>) -> Result<()> {
    if message.author.bot {
        return Ok(());
    }

    if message.content.to_lowercase().contains("meow") {
        if let Err(e) = bot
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

pub async fn handle_interaction(bot: Arc<Bot>, interaction: InteractionCreate) -> Result<()> {
    if interaction.kind == InteractionType::ApplicationCommand {
        if let Some(InteractionData::ApplicationCommand(data)) = interaction.data.clone() {
            command::dispatcher(bot, *data, interaction).await?;
        }
    }

    Ok(())
}
