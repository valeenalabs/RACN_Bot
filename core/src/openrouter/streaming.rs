use crate::cache::cached_message::CachedMessage;
use crate::openrouter::discord_response::{update_response, DiscordResponse};
use crate::Bot;
use anyhow::Result;
use futures_util::StreamExt;
use reqwest::Response;
use serde_json::Value;
use std::sync::Arc;
use tokio::time::Instant;

pub async fn handle_streaming_response(
	bot: &Arc<Bot>,
	reqwest: Response,
	response_msg: DiscordResponse,
) -> Result<()> {
    let mut reqwest = reqwest.bytes_stream();
    let mut full_content = String::new();
    let mut last_edit = Instant::now();
    let mut first_token = true;
    'outer: while let Some(chunk) = reqwest.next().await {
        let chunk = chunk?;
        let text = std::str::from_utf8(&chunk)?;
        for line in text.lines() {
            let Some(data) = line.strip_prefix("data: ") else {
                continue;
            };
            if data == "[DONE]" {
                break 'outer;
            }

            if let Some(delta) = parse_delta(data) {
                full_content.push_str(&delta);
                if should_edit(first_token, &last_edit) && !full_content.is_empty() {
                    update_response(bot, &response_msg, &full_content).await?;
                    last_edit = Instant::now();
                    first_token = false;
                }
            }
        }
    }

    if !full_content.is_empty() {
        update_response(bot, &response_msg, &full_content).await?;
    }
    Ok(())
}

fn should_edit(first_token: bool, last_edit: &Instant) -> bool {
    first_token || last_edit.elapsed() > tokio::time::Duration::from_millis(500)
}

fn parse_delta(data: &str) -> Option<String> {
    serde_json::from_str::<Value>(data).ok().and_then(|json| {
        json["choices"][0]["delta"]["content"]
            .as_str()
            .map(str::to_owned)
    })
}
