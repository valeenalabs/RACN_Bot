use crate::Context;
use crate::commands::{CommandHandler, CommandRunner, send_response};
use crate::config::PiracyDrama;
use anyhow::{Context as AnyhowContext, Result};
use std::sync::Arc;
use tracing::{error, info, warn};
use twilight_interactions::command::{CommandModel, CommandOption, CreateCommand, CreateOption};
use twilight_model::http::attachment::Attachment;
use twilight_model::http::interaction::{
    InteractionResponse, InteractionResponseType,
};
use twilight_model::id::Id;
use twilight_model::id::marker::ChannelMarker;
use twilight_model::{
    application::interaction::application_command::CommandData,
    gateway::payload::incoming::InteractionCreate,
};
use twilight_util::builder::InteractionResponseDataBuilder;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use lazy_static::lazy_static;
use regex::Regex;
use wordcloud_rs::*;


#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "fun", desc = "Fun commands")]
#[allow(dead_code)]
pub enum EntertainmentCommand {
    #[command(name = "drama")]
    Drama(DramaCommand),
    #[command(name = "comic")]
    Comic(ComicCommand),
    #[command(name = "wordcloud")]
    WordCloud(WordCloudCommand),
}

impl CommandHandler for EntertainmentCommand {
    async fn handle(
        interaction: InteractionCreate,
        data: CommandData,
        ctx: Arc<Context>,
    ) -> Result<()> {
        let command = Self::from_interaction(data.into()).with_context(|| {
            "failed to parse command \
		data"
        })?;

        match command {
            Self::Drama(command) => command.run(interaction, ctx).await,
            Self::Comic(command) => command.run(interaction, ctx).await,
            Self::WordCloud(command) => command.run(interaction, ctx).await,
        }
    }
}

#[derive(Debug, PartialEq, Default, CommandOption, CreateOption)]
enum DramaType {
    #[option(name = "fmhy", value = "fmhy")]
    Fmhy,
    #[default]
    #[option(name = "piracy", value = "piracy")]
    Piracy,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "drama", desc = "drama command")]
#[allow(dead_code)]
pub struct DramaCommand {
    /// Type of drama
    drama_type: DramaType,
}

impl CommandRunner for DramaCommand {
    async fn run(&self, interaction: InteractionCreate, ctx: Arc<Context>) -> Result<()> {
        let data = interaction.data.clone().unwrap();
        info!("{data:?}");
        if self.drama_type == DramaType::Piracy {
            send_response(
                interaction,
                ctx,
                PiracyDrama::generate_drama().as_str(),
                false,
            )
            .await?
        } else if self.drama_type == DramaType::Fmhy {
            send_response(interaction, ctx, "drama", false).await?
        }

        Ok(())
    }
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "comic", desc = "desc")]
#[allow(dead_code)]
pub struct ComicCommand;

impl CommandRunner for ComicCommand {
    async fn run(&self, interaction: InteractionCreate, ctx: Arc<Context>) -> Result<()> {
        let content = "here's your comic";
        send_response(interaction, ctx, content, false).await
    }
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(
    name = "wordcloud",
    desc = "Generate word cloud from channel's message history"
)]
#[allow(dead_code)]
pub struct WordCloudCommand;

impl CommandRunner for WordCloudCommand {
    async fn run(&self, interaction: InteractionCreate, ctx: Arc<Context>) -> Result<()> {
	    let channel = interaction.channel.clone().unwrap().id;

        let wordcloud = generate_wordcloud(ctx.clone(), channel).await?;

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

// Global regex for tokenization - compiled once for efficiency
lazy_static! {
    static ref RE_TOKEN: Regex = Regex::new(r"\w+").unwrap();
}

/// Custom tokenizer function required by wordcloud-rs
/// Converts text into (Token, frequency) pairs
fn tokenize(text: String) -> Vec<(Token, f32)> {
	let mut counts: HashMap<String, usize> = HashMap::new();

	// Extract all words using regex and count their frequencies
	for token in RE_TOKEN.find_iter(&text) {
		*counts.entry(token.as_str().to_string()).or_default() += 1;
	}

	// Convert to the format expected by wordcloud-rs: (Token, frequency)
	counts.into_iter()
	      .map(|(word, count)| (Token::Text(word), count as f32))
	      .collect()
}

async fn generate_wordcloud(ctx: Arc<Context>, channel_id: Id<ChannelMarker>) -> Result<Attachment> {

	let channel: Id<ChannelMarker> = channel_id;

	let messages = match ctx.http.channel_messages(channel).limit(75).await {
		Ok(msgs) => {
			tracing::debug!("Successfully fetched messages");
			msgs
		}
		Err(e) => {
			error!("Failed to fetch messages: {}", e);
			return Err(e.into());
		}
	};

	let message_models = match messages.model().await {
		Ok(models) => {
			models
		}
		Err(e) => {
			error!("Failed to convert messages to model: {}", e);
			return Err(e.into());
		}
	};

	// Collect all message content into a single string
	tracing::debug!("Joining message content...");
	let messages_text = message_models
		.iter()
		.map(|m| m.content.as_str())
		.collect::<Vec<_>>()
		.join("\n");


	// Tokenize the text using our custom tokenizer
	let tokens = tokenize(messages_text);

	// Generate the word cloud using wordcloud-rs
	let wc = match std::panic::catch_unwind(|| WordCloud::new().generate(tokens)) {
		Ok(wordcloud) => {
			tracing::debug!("Successfully generated word cloud");
			wordcloud
		}
		Err(_) => {
			error!("WordCloud generation panicked");
			return Err(anyhow::anyhow!("WordCloud generation failed"));
		}
	};

	// Save to a temporary file first, then read into bytes
	let temp_path = "temp_wordcloud.png";
	tracing::debug!("Saving word cloud to: {}", temp_path);

	if let Err(e) = wc.save(temp_path) {
		error!("Failed to save word cloud: {}", e);
		return Err(e.into());
	}

	// Read the saved file into bytes
	let png_bytes = match fs::read(temp_path) {
		Ok(bytes) => {
			tracing::debug!("Successfully read {} bytes", bytes.len());
			bytes
		}
		Err(e) => {
			error!("Failed to read word cloud file: {}", e);
			return Err(e.into());
		}
	};

	// Clean up the temporary file
	if Path::new(temp_path).exists() {
		if let Err(e) = fs::remove_file(temp_path) {
			warn!("Failed to remove temporary file: {}", e);
		} else {
			tracing::debug!("Cleaned up temporary files");
		}
	}

	let attachment = Attachment {
		id: 1u64,
		filename: "wordcloud.png".to_string(),
		description: Some("Generated word cloud from channel messages".to_string()),
		file: png_bytes,
	};

	Ok(attachment)
}


