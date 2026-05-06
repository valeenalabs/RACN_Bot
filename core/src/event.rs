use crate::cache::custom_cache::cache::Cacheable;
use crate::llm::request::LLMRequestHandler;
use crate::misc::request_cat_fact;
use crate::{Bot, bookmark, command};
use anyhow::Result;
use regex::Regex;
use std::sync::Arc;
use tracing::info;
use twilight_model::channel::Message;
use twilight_model::gateway::payload::incoming::MessageUpdate;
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
        Event::Ready(ready) => bot_ready(bot, Box::from(ready)).await?,
        Event::ReactionAdd(reaction) => handle_reaction_add(bot, reaction).await?,
        Event::MessageCreate(message) => handle_message_create(&bot, message).await?,
        Event::MessageUpdate(message) => handle_message_update(&bot, message).await?,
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
            "Bot is \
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

async fn send_meow(bot: &Arc<Bot>, message: &Message) -> Result<()> {
    // Just do a random check and if the value is false, return

    let mut choice = [1, 2, 3, 4];
    fastrand::shuffle(&mut choice);
    match fastrand::choice(choice) {
        Some(1) => Ok(()),
        Some(2) => Ok(LLMRequestHandler::new(bot.clone(), message.clone())
            .create()
            .await?),
        Some(3) => {
            let mut meow_msg = [
                "meow",
                "mreow",
                "meoooww",
                "moew",
                "<@948619571730972753>",
                "mrreoooww",
                "moeewww",
                "do you think i'm a cat or what",
                "mrreooowee",
                "meoowww",
                "noob",
                "yo have you seen <@959464493266653255>?",
            ];

            let msg = {
                fastrand::shuffle(&mut meow_msg);
                fastrand::choice(meow_msg).unwrap()
            };

            bot.http
                .create_message(message.channel_id)
                .content(msg)
                .await?;
            Ok(())
        }
        Some(4) => {
            let cat_fact = request_cat_fact(bot.reqwest.clone()).await;
            let _ = bot.send_message(cat_fact, message.channel_id).await;
            Ok(())
        }
        None => Ok(()),
        Some(i32::MIN..=0_i32) | Some(4_i32..=i32::MAX) => Ok(()),
    }
}

#[allow(unused)]
async fn handle_message_update(bot: &Arc<Bot>, message: Box<MessageUpdate>) -> Result<()> {
    Ok(())
}

async fn bot_mentioned(bot: &Arc<Bot>, message: &Message) -> Result<()> {
    LLMRequestHandler::new(bot.clone(), message.clone())
        .create()
        .await?;
    Ok(())
}
pub async fn handle_message_create(bot: &Arc<Bot>, message: Box<MessageCreate>) -> Result<()> {
    let message: Message = message.0;
    bot.custom_cache.cache_message(message.clone()).await?;
    //   let message = bot.twilight_cache.message(message.id).unwrap();
    // because I don't want an infinite loop of the boot answering itself
    if message.author.bot && message.channel_id.get() != 1484952051916996819 {
        return Ok(());
    }

    let re = Regex::new("(?i)m+r?e*o+w+")?;
    if re.is_match(&message.content) {
        send_meow(bot, &message).await?;
    }

    if message.author.id == bot.twilight_cache.current_user().unwrap().id {
        return Ok(());
    }
    if message
        .mentions
        .iter()
        .any(|m| m.id == bot.twilight_cache.current_user().unwrap().id)
    {
        bot_mentioned(bot, &message).await?;
    }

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
                if data.custom_id.starts_with("GAME") {
                    //game::game_component_interacted(bot, interaction, *data).await;
                    todo!()
                }
            }
        }
        _ => {}
    }

    Ok(())
}
