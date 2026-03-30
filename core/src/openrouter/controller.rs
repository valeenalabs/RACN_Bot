use crate::openrouter_sdk::messages::{AssistantMessage, ChatMessage, Content, Role, UserMessage};
use crate::{Bot, BotIdentity};
use anyhow::{anyhow, Result};
use std::sync::Arc;
use tracing::error;
use twilight_model::channel::message::MessageType;
use twilight_model::channel::Message;
use crate::cache::cached_message::CachedMessage;
use crate::openrouter_sdk::request::{Request};
use crate::openrouter_sdk::responses::Response;

pub async fn handle_llm_request(bot: &Arc<Bot>, message: &CachedMessage) -> Result<()> {
	let message = bot.http.message(message.channel_id, message.id).await?.model().await?;
    let mut chat_message: Vec<ChatMessage> = Vec::new();
    let mut current_message: Message = message.clone();
    'reply_chain: loop {
        chat_message.push(handle_message(current_message.clone()));
        if let Some(ref_message) = current_message.clone().referenced_message
            && current_message.kind == MessageType::Reply
        {
	        current_message = *ref_message;
        } else {
	        break 'reply_chain;
        }
    }
	chat_message.reverse();
	let parameters = match bot.identity {
		BotIdentity::Raccooneggs => &bot.config.llm_config.raccooneggs,
		BotIdentity::Gooseegs => &bot.config.llm_config.gooseeggs
	};
	let request = Request::new(chat_message, parameters.clone(), None).send(bot.reqwest.clone())
	                                                                   .await;
	match request {
		Err(e) => error!("There was an error: {:?}", e),
		Ok(r) => handle_llm_response(bot, r, &message).await?
	}

    Ok(())
}

async fn handle_llm_response(bot: &Arc<Bot>, response: Response, message: &Message) -> Result<()> {
	let choice = response.choices.first()
		.ok_or_else(|| anyhow!("Response had no choices!"))?;

	let content = choice.message.content.as_ref()
		.ok_or_else(|| anyhow!("Choice had no content!"))?
		.text();

	bot.http
		.create_message(message.channel_id)
		.reply(message.id)
		.content(content)
		.await?
		.model()
		.await?;

	Ok(())
}

fn handle_message(message: Message) -> ChatMessage {
    if message.author.bot {
        let assistant_message = AssistantMessage::new(
            Role::Assistant,
            Option::from(Content::Text(message.content.clone())),
            Option::from(message.author.name.clone()),
            None,
            None,
        );
        ChatMessage::Assistant(assistant_message)
    } else {
        let user_message = UserMessage::new(
            Role::User,
            Content::Text(message.content.clone()),
            Option::from(message.author.name.clone()),
        );
        ChatMessage::User(user_message)
    }
}
