use crate::{Context, commands::CommandRunner, core::entertainment::generate_wordcloud};
use anyhow::Result;
use std::sync::Arc;
use twilight_interactions::command::{CommandModel, CreateCommand};
use twilight_model::{
    gateway::payload::incoming::InteractionCreate,
    http::interaction::{InteractionResponse, InteractionResponseType},
};
use twilight_util::builder::InteractionResponseDataBuilder;

#[derive(CommandModel, CreateCommand, Debug)]
#[command(
    name = "wordcloud",
    desc = "Generate word cloud from channel's message history"
)]
#[allow(dead_code)]
pub struct WordCloudCommand {
    /// Number of messages to include (default: 75, max: 200)
    #[command(min_value = 10, max_value = 200)]
    messages: Option<i64>,
}

impl CommandRunner for WordCloudCommand {
    async fn run(&self, interaction: InteractionCreate, ctx: Arc<Context>) -> Result<()> {
        let channel = interaction.channel.clone().unwrap().id;
        let message_count = self.messages.unwrap_or(75) as u16;

        let wordcloud = generate_wordcloud(ctx.clone(), channel, message_count).await?;

        let response_data = InteractionResponseDataBuilder::new()
            .attachments([wordcloud])
            .build();

        let response = InteractionResponse {
            kind: InteractionResponseType::ChannelMessageWithSource,
            data: Some(response_data),
        };

        ctx.http
            .interaction(interaction.application_id)
            .create_response(interaction.id, &interaction.token, &response)
            .await?;
        Ok(())
    }
}
