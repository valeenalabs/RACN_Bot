use crate::command::Handle;
use crate::{
    Bot,
    entertainment::generate_wordcloud,
    util::{InteractionExt, Response},
};
use anyhow::{Context, Result};
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::{
    application::interaction::application_command::CommandData,
    gateway::payload::incoming::InteractionCreate,
};

#[derive(CommandModel, CreateCommand)]
#[command(
    name = "wordcloud",
    desc = "Generate word cloud from channel's message history"
)]
pub struct Command {
    /// Number of messages to include (default: 75, max: 200)
    #[command(min_value = 75, max_value = 200)]
    messages: Option<i64>,
}

impl Handle for Command {
    async fn handle(
        data: CommandData,
        interaction: &InteractionCreate,
        bot: &Arc<Bot>,
    ) -> Result<()> {
        let command =
            Self::from_interaction(data.into()).with_context(|| "Failed to parse command data")?;
        let channel = interaction.channel_id()?;
        let message_count = command.messages.unwrap_or(75) as u16;

        let wordcloud = generate_wordcloud(bot.clone(), channel, message_count).await?;

        let response = interaction
            .clone()
            .response()
            .attachments([wordcloud])
            .send(&bot)
            .await;
        Ok(response)
    }
}
