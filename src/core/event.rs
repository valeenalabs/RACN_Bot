use crate::{
	util::Util,
	Bot,
	command
};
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

/// Helper trait to easily extract information from Interaction
pub trait InteractionExt {
    fn user_id(&self) -> Result<Id<UserMarker>>;
    fn guild_id(&self) -> Result<Id<GuildMarker>>;
    fn channel_id(&self) -> Result<Id<ChannelMarker>>;
    fn message_id(&self) -> Result<Id<MessageMarker>>;
}

impl InteractionExt for InteractionCreate {
    // Returns the user id or returns an error if there isn't
    fn user_id(&self) -> Result<Id<UserMarker>> {
        if let Some(member) = &self.member {
            Ok(member.user.as_ref().unwrap().id)
        } else if let Some(user) = &self.user {
            Ok(user.id)
        } else {
            bail!("No user was found, cannot extract ID!")
        }
    }

    // Returns the guild id or returns an error if there isn't
    fn guild_id(&self) -> Result<Id<GuildMarker>> {
        if let Some(guild) = self.guild_id {
            Ok(guild)
        } else {
            bail!("No guild was found, cannot extract ID!")
        }
    }

    // Returns the channel or returns an error if there isn't
    fn channel_id(&self) -> Result<Id<ChannelMarker>> {
        self.channel
            .as_ref()
            .map(|channel| channel.id)
            .context("No channel was found, cannot extract ID!")
    }

    // Returns the message id or returns an error if there isn't
    fn message_id(&self) -> Result<Id<MessageMarker>> {
        self.message
            .as_ref()
            .map(|msg| msg.id)
            .context("No message was found, cannot extract id!")
    }
}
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
            command::dispatcher(bot, *data, event_data, interaction).await?;
        }
    }

    Ok(())
}
