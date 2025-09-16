use anyhow::{Context, Result, bail};
use twilight_model::{
    gateway::payload::incoming::InteractionCreate,
    id::Id,
    id::marker::{ChannelMarker, GuildMarker, MessageMarker, UserMarker},
};
use twilight_model::user::User;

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
