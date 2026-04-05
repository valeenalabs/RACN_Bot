use crate::cache::cached_message::CachedMessage;
use crate::openrouter_sdk::messages::{AssistantMessage, ChatMessage, Content, Role, SystemMessage, UserMessage};
use crate::openrouter_sdk::request::Request;
use crate::openrouter_sdk::responses::Response;
use crate::{Bot, BotIdentity};
use anyhow::{anyhow, Result};
use std::sync::Arc;
use tracing::error;
use twilight_model::channel::message::MessageType;
use twilight_model::channel::Message;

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
	let parameters = match bot.identity {
		BotIdentity::Raccooneggs => &bot.config.raccooneggs.parameters,
		BotIdentity::Gooseeggs => &bot.config.gooseeggs.parameters
	};

	let prompt = match  bot.identity {
		BotIdentity::Raccooneggs => SystemMessage::new(Role::System, bot.config.raccooneggs.prompt.clone(),
		                                               None),
		BotIdentity::Gooseeggs => SystemMessage::new(Role::System, bot.config.gooseeggs
		                                                              .prompt.clone(), None)
	};
	chat_message.push(ChatMessage::System(prompt));
	chat_message.reverse();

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
	let name = 	message.member
	                     .and_then(|m| m.nick)
	                     .or(message.author.global_name)
	                     .unwrap_or(message.author.name);
	let content = format!("[{}] {}", name, message.content);
    if message.author.bot {
        let assistant_message = AssistantMessage::new(
            Role::Assistant,
            Option::from(Content::Text(message.content.clone())),
            Option::from(name),
            None,
            None,
        );
        ChatMessage::Assistant(assistant_message)
    } else {
        let user_message = UserMessage::new(
	        Role::User,
	        Content::Text(content),
	        Option::from(name),
        );
        ChatMessage::User(user_message)
    }
}


#[cfg(test)]
mod tests {
	use super::*;

	// ══════════════════════════════════════════════════════════════════════
	// handle_message — pure function, fully testable without mocks
	// ══════════════════════════════════════════════════════════════════════

	/// Helper to build a minimal `twilight_model::channel::Message`.
	/// We only set the fields that `handle_message` actually reads.
	fn make_message(author_name: &str, author_bot: bool, content: &str) -> Message {
		use twilight_model::channel::message::MessageType;
		use twilight_model::id::{marker::*, Id};
		use twilight_model::user::User;
		use twilight_model::util::Timestamp;

		Message {
			activity: None,
			application: None,
			application_id: None,
			attachments: vec![],
			author: User {
				accent_color: None,
				avatar: None,
				avatar_decoration: None,
				avatar_decoration_data: None,
				banner: None,
				bot: author_bot,
				discriminator: 0,
				email: None,
				flags: Default::default(),
				global_name: None,
				id: Id::<UserMarker>::new(if author_bot { 1 } else { 2 }),
				locale: None,
				mfa_enabled: None,
				name: author_name.to_string(),
				premium_type: None,
				primary_guild: None,
				public_flags: None,
				system: None,
				verified: None,
			},
			call: None,
			channel_id: Id::<ChannelMarker>::new(100),
			components: vec![],
			content: content.to_string(),
			edited_timestamp: None,
			embeds: vec![],
			flags: None,
			guild_id: Some(Id::<GuildMarker>::new(200)),
			id: Id::<MessageMarker>::new(300),
			interaction: None,
			interaction_metadata: None,
			kind: MessageType::Regular,
			member: None,
			mention_channels: vec![],
			mention_everyone: false,
			mention_roles: vec![],
			mentions: vec![],
			message_snapshots: vec![],
			pinned: false,
			poll: None,
			reactions: vec![],
			reference: None,
			referenced_message: None,
			role_subscription_data: None,
			sticker_items: vec![],
			timestamp: Timestamp::from_secs(0).unwrap(),
			thread: None,
			tts: false,
			webhook_id: None,
		}
	}

	mod handle_message_tests {
		use super::*;

		#[test]
		fn user_message_produces_user_chat_message() {
			let msg = make_message("Alice", false, "What is the meaning of life?");
			let chat = handle_message(msg);

			match chat {
				ChatMessage::User(um) => {
					assert_eq!(um.role, Role::User);
					assert_eq!(um.content.text(), "What is the meaning of life?");
					assert_eq!(um.name.as_deref(), Some("Alice"));
				}
				_ => panic!("Expected ChatMessage::User, got a different variant"),
			}
		}

		#[test]
		fn bot_message_produces_assistant_chat_message() {
			let msg = make_message("RaccoonBot", true, "Chitter chitter!");
			let chat = handle_message(msg);

			match chat {
				ChatMessage::Assistant(am) => {
					assert_eq!(am.role, Role::Assistant);
					assert_eq!(am.content.as_ref().unwrap().text(), "Chitter chitter!");
					assert_eq!(am.name.as_deref(), Some("RaccoonBot"));
				}
				_ => panic!("Expected ChatMessage::Assistant, got a different variant"),
			}
		}

		#[test]
		fn empty_content_user_message() {
			let msg = make_message("Bob", false, "");
			let chat = handle_message(msg);
			match chat {
				ChatMessage::User(um) => {
					assert_eq!(um.content.text(), "");
				}
				_ => panic!("Expected ChatMessage::User"),
			}
		}

		#[test]
		fn empty_content_bot_message() {
			let msg = make_message("GooseBot", true, "");
			let chat = handle_message(msg);
			match chat {
				ChatMessage::Assistant(am) => {
					assert_eq!(am.content.as_ref().unwrap().text(), "");
				}
				_ => panic!("Expected ChatMessage::Assistant"),
			}
		}

		#[test]
		fn long_multiline_user_message() {
			let content = "Line 1\nLine 2\nLine 3\nThis is a very long message with lots of text.";
			let msg = make_message("Charlie", false, content);
			let chat = handle_message(msg);
			match chat {
				ChatMessage::User(um) => {
					assert_eq!(um.content.text(), content);
				}
				_ => panic!("Expected ChatMessage::User"),
			}
		}

		#[test]
		fn special_characters_in_content() {
			let content = "Hello 🦝! <@123456> here's some \"quoted\" text & emojis 🎉";
			let msg = make_message("UserWithEmoji", false, content);
			let chat = handle_message(msg);
			match chat {
				ChatMessage::User(um) => {
					assert_eq!(um.content.text(), content);
				}
				_ => panic!("Expected ChatMessage::User"),
			}
		}

		#[test]
		fn message_with_unicode_author_name() {
			let msg = make_message("日本語ユーザー", false, "Hello");
			let chat = handle_message(msg);
			match chat {
				ChatMessage::User(um) => {
					assert_eq!(um.name.as_deref(), Some("日本語ユーザー"));
				}
				_ => panic!("Expected ChatMessage::User"),
			}
		}

		#[test]
		fn bot_message_preserves_assistant_name() {
			let msg = make_message("ClaudeBot", true, "I am Claude.");
			let chat = handle_message(msg);
			match chat {
				ChatMessage::Assistant(am) => {
					assert_eq!(am.name.as_deref(), Some("ClaudeBot"));
				}
				_ => panic!("Expected ChatMessage::Assistant"),
			}
		}

		#[test]
		fn user_message_has_no_refusal_or_reasoning() {
			let msg = make_message("Dave", false, "test");
			let chat = handle_message(msg);
			match chat {
				ChatMessage::User(um) => {
					// UserMessage doesn't have refusal/reasoning fields, but we verify
					// the message serializes correctly
					let val = serde_json::to_value(&um).unwrap();
					assert_eq!(val["role"], "user");
					assert_eq!(val["content"], "test");
				}
				_ => panic!("Expected ChatMessage::User"),
			}
		}

		#[test]
		fn bot_message_serialization_roundtrip() {
			let msg = make_message("TestBot", true, "Beep boop");
			let chat = handle_message(msg);
			let json = serde_json::to_value(&chat).unwrap();
			assert_eq!(json["role"], "assistant");
			assert_eq!(json["content"], "Beep boop");
			assert_eq!(json["name"], "TestBot");
		}
	}

	// ══════════════════════════════════════════════════════════════════════
	// Integration: conversation building
	// ══════════════════════════════════════════════════════════════════════

	mod conversation_building_tests {
		use super::*;

		#[test]
		fn build_simple_conversation() {
			let user_msg = make_message("Alice", false, "Hello!");
			let bot_msg = make_message("RaccoonBot", true, "Hi Alice!");
			let user_msg2 = make_message("Alice", false, "How are you?");

			let messages: Vec<ChatMessage> = vec![
				handle_message(user_msg),
				handle_message(bot_msg),
				handle_message(user_msg2),
			];

			assert_eq!(messages.len(), 3);
		//	assert_eq!(messages[0].role(), Role::User);
		//	assert_eq!(messages[1].role(), Role::Assistant);
		//	assert_eq!(messages[2].role(), Role::User);
		}

		#[test]
		fn conversation_serializes_correctly() {
			let messages = vec![
				handle_message(make_message("User", false, "What is 2+2?")),
				handle_message(make_message("Bot", true, "The answer is 4.")),
			];
			let json = serde_json::to_value(&messages).unwrap();
			assert_eq!(json[0]["role"], "user");
			assert_eq!(json[0]["content"], "What is 2+2?");
			assert_eq!(json[0]["name"], "User");
			assert_eq!(json[1]["role"], "assistant");
			assert_eq!(json[1]["content"], "The answer is 4.");
			assert_eq!(json[1]["name"], "Bot");
		}
	}
}
