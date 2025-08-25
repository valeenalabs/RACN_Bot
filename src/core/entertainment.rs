use anyhow::Result;
use lazy_static::lazy_static;
use regex::Regex;
use std::fs;
use std::path::Path;
use std::{collections::HashMap, sync::Arc};
use tracing::{debug, error, warn};
use twilight_model::channel::Message;
use twilight_model::http::attachment::Attachment;
use twilight_model::id::{Id, marker::ChannelMarker};
use wordcloud_rs::*;

use crate::Context;

// Global regex for tokenization - compiled once for efficiency
lazy_static! {
    static ref RE_TOKEN: Regex = Regex::new(r"\w+").unwrap();
}

/// Custom tokenizer function required by wordcloud-rs
/// Converts text into (Token, frequency) pairs
pub fn tokenize(text: String) -> Vec<(Token, f32)> {
    let mut counts: HashMap<String, usize> = HashMap::new();

    // Extract all words using regex and count their frequencies
    for token in RE_TOKEN.find_iter(&text) {
        *counts.entry(token.as_str().to_string()).or_default() += 1;
    }

    // Convert to the format expected by wordcloud-rs: (Token, frequency)
    counts
        .into_iter()
        .map(|(word, count)| (Token::Text(word), count as f32))
        .collect()
}

async fn get_messages_with_fallback(
    ctx: Arc<Context>,
    channel_id: Id<ChannelMarker>,
    limit: u16,
) -> Result<Vec<Message>> {
    debug!("Fetching messages from HTTP for channel {}", channel_id);
    let messages = ctx.http.channel_messages(channel_id).limit(limit).await?;
    let message_models = messages.model().await?;

    Ok(message_models)
}

pub async fn generate_wordcloud(
    ctx: Arc<Context>,
    channel_id: Id<ChannelMarker>,
    message_limit: u16,
) -> Result<Attachment> {
    let message_models =
        match get_messages_with_fallback(ctx.clone(), channel_id, message_limit).await {
            Ok(msgs) => {
                tracing::debug!("Successfully fetched {} messages", msgs.len());
                msgs
            }
            Err(e) => {
                error!("Failed to fetch messages: {}", e);
                return Err(e);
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
