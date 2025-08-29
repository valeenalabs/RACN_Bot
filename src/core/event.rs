use crate::util::Util;
use crate::{Bot, commands};
use anyhow::Result;
use std::sync::Arc;
use tracing::{error, info};
use twilight_model::application::interaction::{InteractionData, InteractionType};
use twilight_model::channel::message::EmojiReactionType;
use twilight_model::gateway::event::Event;
use twilight_model::gateway::payload::incoming::MessageCreate;
use twilight_model::gateway::payload::incoming::{InteractionCreate, ReactionAdd, Ready};
use twilight_model::id::Id;
use twilight_model::id::marker::{ChannelMarker, GuildMarker, UserMarker};

pub struct EventData {
    pub user: Id<UserMarker>,
    pub channel: Id<ChannelMarker>,
    pub guild: Id<GuildMarker>,
}

impl EventData {
    pub fn new(user: Id<UserMarker>, channel: Id<ChannelMarker>, guild: Id<GuildMarker>) -> Self {
        Self {
            user,
            channel,
            guild,
        }
    }
}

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
    let event_data = EventData::new(
        interaction.member.clone().unwrap().user.unwrap().id,
        interaction.channel.clone().unwrap().id,
        interaction.guild_id.clone().unwrap(),
    );

    if interaction.kind == InteractionType::ApplicationCommand {
        if let Some(InteractionData::ApplicationCommand(data)) = interaction.data.clone() {
            commands::dispatcher(bot, *data, event_data, interaction).await?;
        }
    }

    Ok(())
}
