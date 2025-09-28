use std::str::FromStr;
use twilight_model::id::Id as TwilightID;
use twilight_util::builder::embed::ImageSource;

pub async fn get_avatar_url(bot: &Arc<Bot>, user_id: u64) -> ImageSource {
    let user = bot
        .http
        .user(TwilightID::new(user_id))
        .await
        .unwrap()
        .model()
        .await
        .expect(
            "Error \
		while creating \
	user reference!",
        );
    let image_hash = user.avatar.expect("Error while creating the image hash!");
    let image_url = format!(
        "https://cdn.discordapp.com/avatars/{}/{image_hash}.png",
        user_id
    );
    ImageSource::url(image_url).unwrap()
}

use crate::Bot;
use anyhow::{Context, Result, bail};
use std::sync::Arc;
use tracing::error;
use twilight_model::channel::message::Component;
use twilight_model::http::attachment::Attachment;
use twilight_model::http::interaction::InteractionResponseType::DeferredUpdateMessage;
use twilight_model::{
    channel::message::Embed,
    channel::message::MessageFlags,
    gateway::payload::incoming::InteractionCreate,
    http::interaction::{InteractionResponse, InteractionResponseType},
    id::Id,
    id::marker::{ChannelMarker, GuildMarker, MessageMarker, UserMarker},
    user::User,
};
use twilight_util::builder::InteractionResponseDataBuilder;

/// Helper trait to easily extract information from Interaction
pub trait InteractionExt {
    fn user(&self) -> Result<User>;
    fn user_id(&self) -> Result<Id<UserMarker>>;
    fn guild_id(&self) -> Result<Id<GuildMarker>>;
    fn channel_id(&self) -> Result<Id<ChannelMarker>>;
    fn message_id(&self) -> Result<Id<MessageMarker>>;
}

impl InteractionExt for InteractionCreate {
    fn user(&self) -> Result<User> {
        if let Some(member) = &self.member {
            Ok(member.user.to_owned().unwrap())
        } else if let Some(user) = &self.user {
            Ok(user.to_owned())
        } else {
            bail!("No user was found!")
        }
    }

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

pub struct ResponseBuilder {
    content: Option<String>,
    embeds: Option<Vec<Embed>>,
    attachments: Option<Vec<Attachment>>,
    components: Option<Vec<Component>>,
    ephemeral: bool,
    interaction: InteractionCreate,
}

impl ResponseBuilder {
    pub fn new(interaction: InteractionCreate) -> Self {
        Self {
            content: None,
            embeds: None,
            attachments: None,
            components: None,
            ephemeral: false,
            interaction,
        }
    }

    pub async fn defer(self, bot: Arc<Bot>) -> Result<()> {
        let response = InteractionResponse {
            kind: InteractionResponseType::DeferredChannelMessageWithSource,
            data: None,
        };

        match bot
            .http
            .interaction(bot.app_id)
            .create_response(self.interaction.id, &self.interaction.token, &response)
            .await
        {
            Ok(_) => Ok(()),
            Err(e) => bail!("There was an error while sending the defer interaction response: {e}"),
        }
    }

    /// Used to add text content to the interaction response
    pub fn content(mut self, content: impl Into<String>) -> Self {
        self.content = Option::from(content.into());
        self
    }

    /// Used to add an embed to the interaction response
    pub fn embeds(mut self, embed: impl IntoIterator<Item = Embed>) -> Self {
        self.embeds = Some(embed.into_iter().collect());
        self
    }

    pub fn attachments(mut self, attachments: impl IntoIterator<Item = Attachment>) -> Self {
        self.attachments = Some(attachments.into_iter().collect());
        self
    }

    pub fn components(mut self, components: impl IntoIterator<Item = Component>) -> Self {
        self.components = Some(components.into_iter().collect());
        self
    }

    /// Used to make the interaction response ephemeral
    pub fn ephemeral(mut self) -> Self {
        self.ephemeral = true;
        self
    }

    pub async fn update(self, bot: &Arc<Bot>) {
        // Returns an error if there is no content or embed
        if self.content.is_none() && self.embeds.is_none() {
            return error!("No content or embed was provided!");
        }

        // We create an empty InteractionResponseDataBuilder
        let mut data = InteractionResponseDataBuilder::new();

        // If the message has text content, add it to the response
        if self.content.is_some() {
            data = data.content(self.content.unwrap())
        }

        // If the message has an embed, add it to the response
        if self.embeds.is_some() {
            data = data.embeds(self.embeds.unwrap())
        }

        if self.attachments.is_some() {
            data = data.attachments(self.attachments.unwrap())
        }

        if self.components.is_some() {
            data = data.components(self.components.unwrap())
        }

        if self.ephemeral {
            data = data.flags(MessageFlags::EPHEMERAL)
        }

        // We create an InteractionResponse with the data we made previously
        let response = InteractionResponse {
            kind: InteractionResponseType::UpdateMessage,
            data: Some(data.build()),
        };

        // Send the interaction response
        if let Err(e) = bot
            .http
            .interaction(bot.app_id)
            .create_response(self.interaction.id, &self.interaction.token, &response)
            .await
        {
            error!("Unable to create the interaction response: {e}")
        }
    }

    /// Used to create and send the interaction response
    /// Content or embed is required
    pub async fn send(self, bot: &Arc<Bot>) {
        // Returns an error if there is no content or embed
        if self.content.is_none() && self.embeds.is_none() {
            return error!("No content or embed was provided!");
        }

        // We create an empty InteractionResponseDataBuilder
        let mut data = InteractionResponseDataBuilder::new();

        // If the message has text content, add it to the response
        if self.content.is_some() {
            data = data.content(self.content.unwrap())
        }

        // If the message has an embed, add it to the response
        if self.embeds.is_some() {
            data = data.embeds(self.embeds.unwrap())
        }

        if self.attachments.is_some() {
            data = data.attachments(self.attachments.unwrap())
        }

        if self.components.is_some() {
            data = data.components(self.components.unwrap())
        }

        if self.ephemeral {
            data = data.flags(MessageFlags::EPHEMERAL)
        }

        // We create an InteractionResponse with the data we made previously
        let response = InteractionResponse {
            kind: InteractionResponseType::ChannelMessageWithSource,
            data: Some(data.build()),
        };

        // Send the interaction response
        if let Err(e) = bot
            .http
            .interaction(bot.app_id)
            .create_response(self.interaction.id, &self.interaction.token, &response)
            .await
        {
            error!("Unable to create the interaction response: {e}")
        }
    }
}

pub trait Response {
    fn response(self) -> ResponseBuilder;
}

impl Response for InteractionCreate {
    fn response(self) -> ResponseBuilder {
        ResponseBuilder::new(self)
    }
}
