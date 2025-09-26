use crate::cache::message::MinimalCachedMessage;
use crate::{Bot, bookmark, command, game};
use anyhow::Result;
use rand::random;
use std::sync::Arc;
use tracing::{error, info};
use twilight_cache_inmemory::CacheableMessage;
use twilight_model::id::Id;
use twilight_model::{
    application::interaction::{InteractionData, InteractionType},
    channel::message::EmojiReactionType,
    gateway::{
        event::Event,
        payload::incoming::MessageCreate,
        payload::incoming::{InteractionCreate, ReactionAdd, Ready},
    },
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
    bot.http
        .create_message(Id::new(1421127118980645034))
        .content(
            "<@231475499644223489> Bot is \
	up!",
        )
        .await;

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

        bookmark::send_bookmark(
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

async fn meow(bot: &Arc<Bot>, message: &MinimalCachedMessage) -> Result<()> {
    // Just do a random check and if the value is false, return

    let choice = fastrand::choice([true, false]).unwrap();
    if !choice {
        return Ok(());
    }

    let mut meow_msg = [
        "meow",
        "mreow",
        "meoooww",
        "moew",
        "milan",
        "mrreoooww",
        "moeewww",
        "do you think i'm a cat or what",
        "mrreooowee",
        "meoowww",
        "noob",
        "yo have you seen garfield?",
    ];

    let msg = {
        fastrand::shuffle(&mut meow_msg);
        fastrand::choice(meow_msg).unwrap()
    };

    let _ = bot
        .http
        .create_message(message.channel_id)
        .content(msg)
        .await;
    Ok(())
}

async fn bot_mentioned(bot: &Arc<Bot>, message: &MinimalCachedMessage) -> Result<()> {
    let mut msg = String::new();
    match message.author.id.get() {
        352837489125228546 => msg = "fuck you".parse()?,
        231475499644223489 => {}
        _ => msg = "hi i'm raccoonbot".parse()?,
    }

    bot.http
        .create_message(message.channel_id)
        .content(&msg)
        .await?;

    Ok(())
}

pub async fn handle_message_create(bot: Arc<Bot>, message: Box<MessageCreate>) -> Result<()> {
    // because I don't want an infinite loop of the boot answering itself
    if message.author.bot {
        return Ok(());
    }

    // Shadow the message variable with the data from the cache
    let message = bot.cache.message(message.id).unwrap();
    if message.content.starts_with("<@1390147658525573220>") {
        bot_mentioned(&bot, &message).await?
    } else if message.content.to_lowercase().contains("meow") {
        meow(&bot, &message).await?;
    };

    Ok(())
}

pub async fn handle_interaction(bot: Arc<Bot>, interaction: InteractionCreate) -> Result<()> {
    match interaction.kind {
        InteractionType::ApplicationCommand => {
            if let Some(InteractionData::ApplicationCommand(data)) = interaction.data.clone() {
                command::dispatcher(bot, *data, interaction).await?;
            }
        }
        InteractionType::MessageComponent => {
            #[allow(clippy::collapsible_if)]
            if let Some(InteractionData::MessageComponent(data)) = interaction.data.clone() {
                if data.custom_id.starts_with("game") {
                    game::game_component_interacted(bot, interaction, *data).await;
                }
            }
        }
        _ => {}
    }

    Ok(())
}
