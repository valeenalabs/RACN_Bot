use crate::openrouter::discord_response::send_complete_response_as_reply;
use crate::{
	openrouter::{
		api::send_request,
		discord_response::send_placeholder_response,
		json::serialize,
		prompt::{build_prompt, build_prompt_with_reply},
		streaming::handle_streaming_response,
	},
	Bot,
	BotIdentity,
};
use anyhow::Result;
use derive_new::new;
use std::sync::Arc;
use twilight_model::channel::message::MessageType;
use crate::cache::cached_message::CachedMessage;

const CIRCUS_CHANNEL_ID: u64 = 1484952051916996819;
#[derive(new)]
pub struct MessageReply {
    pub author: String,
    pub content: String,
}

fn get_model(bot: &Arc<Bot>, channel_id: u64) -> &str {
    let model: &str;
    match bot.identity {
        BotIdentity::Raccooneggs => match channel_id {
            CIRCUS_CHANNEL_ID => model = "@preset/racc-free",
            _ => model = "@preset/valeenaland",
        },
        BotIdentity::Gooseegs => match channel_id {
            CIRCUS_CHANNEL_ID => model = "@preset/gooseeggs-free",
            _ => model = "@preset/gooseeggs",
        },
    }
    model
}

fn get_preset(bot: &Arc<Bot>) -> &str {
	match bot.identity {
		BotIdentity::Raccooneggs => "valeenaland",
		BotIdentity::Gooseegs => "gooseeggs"
	}
}

pub async fn handle_llm_chat(bot: &Arc<Bot>, cached_message: &CachedMessage) -> Result<()> {
    let reply = is_reply(cached_message);
    let prompt = match reply {
        Some(r) => build_prompt_with_reply(cached_message, &r),
        _ => build_prompt(cached_message),
    };
    let streaming = determine_streaming(cached_message);
    let json = serialize(
	    get_model(bot, cached_message.channel_id.get()),
	    streaming,
	    prompt,
	    get_user(cached_message),
    );
	println!("{json}");
    let request = send_request(bot.identity.to_string() ,json).await?;

    if streaming {
        let response_msg = send_placeholder_response(bot, cached_message).await?;
        handle_streaming_response(bot, request, response_msg).await?;
    } else {
        if !request.status().is_success() {
            anyhow::bail!(
                "OpenRouter error: {}: {}",
                request.status(),
                request.text().await.unwrap_or_default()
            )
        }
        let json = request.json::<serde_json::Value>().await?;
        let text = json["choices"][0]["cached_message"]["content"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("Missing content in response"))?;
        send_complete_response_as_reply(bot, text, cached_message).await?;
    }
    Ok(())
}

fn determine_streaming(cached_message: &CachedMessage) -> bool {
    // circus channel
    cached_message.channel_id.get() != CIRCUS_CHANNEL_ID
}

fn get_user(cached_message: &CachedMessage) -> String {
    cached_message
        .author
        .global_name
        .clone()
        .unwrap_or_else(|| cached_message.author.name.clone())
}

fn is_reply(cached_message: &CachedMessage) -> Option<MessageReply> {
    if cached_message.kind == MessageType::Reply {
        let ref_msg = cached_message.referenced_message.as_ref()?;
        Some(MessageReply::new(
            ref_msg.author.name.clone(),
            ref_msg.content.clone(),
        ))
    } else {
        None
    }
}

fn find_reply_chain(bot: &Arc<Bot>, cached_message: &CachedMessage) {
	todo!()
}
