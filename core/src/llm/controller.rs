use std::collections::VecDeque;
use crate::openrouter_sdk::messages::VideoUrl as VideoUrlStruct;
use crate::openrouter_sdk::messages::{
	AssistantMessage, ChatMessage, Content, ContentPart, ImageUrl, Role, SystemMessage, UserMessage,
};
use crate::openrouter_sdk::request::Request;
use crate::openrouter_sdk::responses::Response;
use crate::{Bot, BotIdentity};
use anyhow::{anyhow, Result};
use regex::Regex;
use std::sync::Arc;
use tracing::{error, info};
use twilight_model::channel::Message;
use twilight_model::id::Id;
use twilight_model::id::marker::{ChannelMarker, MessageMarker};
use crate::cache::custom_cache::cache::Cacheable;

pub async fn handle_llm_request(bot: &Arc<Bot>, message: &Message) -> Result<()> {
	info!("running...");
	let channel_id = message.channel_id;
	let message_id = message.id;

	let mut chat_message: VecDeque<ChatMessage> = follow_reply_chain(bot, message).await?;

	let parameters = match bot.identity {
		BotIdentity::Raccooneggs => &bot.config.raccooneggs.parameters,
		BotIdentity::Gooseeggs => &bot.config.gooseeggs.parameters,
		BotIdentity::Raveneggs => &bot.config.raveneggs.parameters
	};

	let prompt = match bot.identity {
		BotIdentity::Raccooneggs => {
			SystemMessage::new(Role::System, bot.config.raccooneggs.prompt.clone(), None)
		}
		BotIdentity::Gooseeggs => {
			SystemMessage::new(Role::System, bot.config.gooseeggs.prompt.clone(), None)
		}
		BotIdentity::Raveneggs => {
			SystemMessage::new(Role::System, bot.config.raveneggs.prompt.clone(), None)
		}
	};

	chat_message.push_front(ChatMessage::System(prompt));
	//chat_message.reverse();

	info!("chat_message len: {}", chat_message.len());

	let request = Request::new(chat_message, parameters.clone(), None)
		.send(bot.reqwest.clone())
		.await;


	match request {
		Err(e) => error!(
            "LLM request failed for model={}, identity={}: {:?}",
            parameters.model, bot.identity, e
        ),
		Ok(r) => handle_llm_response(bot, r, channel_id, message_id).await?,
	}

	Ok(())
}


async fn follow_reply_chain(bot: &Arc<Bot>, message: &Message) -> Result<VecDeque<ChatMessage>> {
	// container for the reply chain
	let mut reply_chain: VecDeque<ChatMessage> = VecDeque::new();

	// current message initialized as the ref to the original message
	let mut current_message: Message = message.clone();
	// adds the original message to the vec
	reply_chain.push_front(handle_message(&current_message.clone()));

	// will loop through the reply chain
	while let Some(ref_message) = current_message.referenced_message.as_ref() {
		let fetched = fetch_message(bot, ref_message.channel_id, ref_message.id).await?;
		reply_chain.push_front(handle_message(&fetched));
		current_message = fetched;
	}

	Ok(reply_chain)
}

async fn fetch_message(bot: &Arc<Bot>, channel_id: Id<ChannelMarker>, message_id:
Id<MessageMarker>) -> Result<Message> {

	if let Some(cached_message) = bot.custom_cache.get_message(message_id).await {
		Ok(cached_message.into())
	} else {
		info!("No cache hit for {}", message_id);
		let messages = bot.http
			.channel_messages(channel_id)
			.before(message_id)
			.limit(50)
			.await?.model()
			.await?;
		bot.custom_cache.bulk_cache_messages(messages).await?;
		let fetched = bot.http
		.message(channel_id, message_id)
		.await
		.unwrap()
		.model()
		.await?;
		bot.custom_cache.cache_message(fetched.clone()).await?;
		Ok(fetched)
	}
	/*if let Some(cached_message) = bot.twilight_cache.message(message_id) {
		let cached_message: &TwilightCachedMessage = cached_message.value();
		let message: Message = cached_message.into();
		info!("Cache hit for {}", message_id);
		message
	} else if bot.startup_cache.contains_key(&message_id) {
		let message = bot.startup_cache.get(&message_id).unwrap();
		message.clone()
	} else {
		info!("No cache hit for {}", message_id);
		bot.http
		   .message(channel_id, message_id)
		   .await
		   .unwrap()
		   .model()
		   .await
		   .unwrap()
	}*/
}

async fn handle_llm_response(bot: &Arc<Bot>, response: Response, channel_id: Id<ChannelMarker>,
                             message_id: Id<MessageMarker>)
	-> Result<
	()> {
	let choice = response
		.choices
		.first()
		.ok_or_else(|| anyhow!("Response had no choices!"))?;

	let content = choice
		.message
		.content
		.as_ref()
		.ok_or_else(|| anyhow!("Choice had no content!"))?
		.text();

	bot.http
	   .create_message(channel_id)
	   .reply(message_id)
	   .content(content)
	   .await?
		.model()
		.await?;

	Ok(())
}

fn handle_message(message: &Message) -> ChatMessage {
	// fetches (in order) server nickname, global display name, then username
	let name = message
		.member
		.clone()
		.and_then(|m| m.nick)
		.or(message.author.global_name.clone())
		.unwrap_or(message.author.name.clone());
	let user_id = message.author.id;
	// format: user (ID: <id>): <message>
	let content = format!("{} (ID: {}): {}", name, user_id, message.content);
	if message.author.bot {
		info!("bot message");
		let assistant_message = AssistantMessage::new(
			Role::Assistant,
			Option::from(Content::Text(message.content.clone())),
			Option::from(name),
			None,
			None,
			// TODO: Add Tool Message
			None
		);
		ChatMessage::Assistant(assistant_message)
	} else {
		info!("user msg");
		let mut content_part: Vec<ContentPart> = Vec::new();
		content_part.append(&mut collect_attachments(message.clone()));
		content_part.append(&mut collect_embeds(message.clone()));
		content_part.push(ContentPart::Text { text: content });
		let user_message =
			UserMessage::new(Role::User, Content::Parts(content_part), Option::from(name));
		ChatMessage::User(user_message)
	}
}

fn collect_attachments(message: Message) -> Vec<ContentPart> {
	message.attachments
	       .iter()
	       .filter_map(|a| if let Some(content_type) = a.content_type.as_deref() {
		       if content_type.contains("image") {
			       let image_url = ImageUrl::new(a.url.clone(), None);
			       Option::from(ContentPart::ImageUrl { image_url })
		       } else if content_type.contains("video") {
			       let re = Regex::new(r"https?://(?:www\.)?(?:youtube\.com/(?:watch\?(?:.*&)?v=|shorts/|live/|embed/)|youtu\.be/)([a-zA-Z0-9_-]{11})").unwrap();
			       match re.is_match(&a.url) {
				       true => {
					       let video_url = VideoUrlStruct::new(a.url.clone());
					       Option::from(ContentPart::VideoUrl { video_url })
				       }
				       false => None
			       }
		       } else {
			       None
		       }
	       } else {
		       None
	       })
	       .collect::<Vec<ContentPart>>()
}

fn collect_embeds(message: Message) -> Vec<ContentPart> {
	message
		.embeds
		.iter()
		.filter_map(|e| match e.kind == "gifv" {
			true => {
				let image_url = ImageUrl::new(e.thumbnail.as_ref()?.url.clone(), None);
				Option::from(ContentPart::ImageUrl { image_url })
			}
			false => None,
		})
		.collect::<Vec<ContentPart>>()
}


