use crate::Bot;
use crate::cache::custom_cache::cache::Cacheable;
use crate::llm::error::HandlerError;
use crate::llm::user_message_handler::create_user_message;
use anyhow::Result;
use derive_new::new;
use openrouter_sdk::client::OpenRouterClient;
use openrouter_sdk::message::{Message, MessageContent};
use openrouter_sdk::response::FinishReason;
use openrouter_sdk::tool::ToolCall;
use racn_brave_sdk::client::{BraveClient, BraveRequest};
use racn_brave_sdk::llm_context::{request::QueryParameters, response::Grounding};
use serde::Deserialize;
use std::collections::VecDeque;
use std::sync::Arc;
use tracing::log::warn;
use tracing::{debug, error};
use twilight_model::channel::Message as DiscordMessage;
use twilight_model::id::Id;
use twilight_model::id::marker::MessageMarker;

#[derive(Debug)]
pub struct LLMRequestHandler {
    bot: Arc<Bot>,
    message: DiscordMessage,
    placeholder_response: Option<Id<MessageMarker>>,
    chat_message: VecDeque<Message>,
}

impl LLMRequestHandler {
    pub fn new(bot: Arc<Bot>, message: DiscordMessage) -> Self {
        Self {
            bot,
            message,
            placeholder_response: None,
            chat_message: VecDeque::new(),
        }
    }

    pub async fn create(&mut self) -> Result<()> {
        self.add_system_message();
        self.add_user_message(self.message);
        self.build_reply_chain().await?;

        loop {
            let client = OpenRouterClient::builder()
                .messages(self.chat_message)
                .model_parameters(self.bot.config.parameters.clone())
                .reqwest(self.bot.reqwest.clone())
                .api_key(String::new()) // TODO: implement API key retrieval
                .build();

            // Response received from OpenRouter.
            let response = client
                .send()
                .await
                .map_err(|e| HandlerError::RequestFailed {
                    model: self.bot.config.parameters.model.clone(),
                    identity: self.bot.config.identity.to_string(),
                    message_id: self.message.id.to_string(),
                    status: None,
                    err: e.to_string(),
                })?;

            // The LLM choice. Will always be the first.
            let choice = response
                .choices
                .first()
                .ok_or_else(|| HandlerError::NoChoice {
                    model: self.bot.config.parameters.model.clone(),
                    identity: self.bot.config.identity.to_string(),
                    message_id: self.message.id.to_string(),
                })?;

            debug!("Finish reason: {}", choice.finish_reason.to_string());
            let finish_reason = &choice.finish_reason;
            match finish_reason {
                FinishReason::Stop => self.finish_reason_stop(),
                FinishReason::ToolCalls => self.finish_reason_tool_call(),
                FinishReason::Error | FinishReason::ContentFilter => self.finish_reason_error(),
                FinishReason::Length => self.finish_reason_length(),
            }
        }

        Ok(())
    }

    fn finish_reason_stop(&mut self) {}

    fn finish_reason_tool_call(&mut self) {}

    fn finish_reason_error(&mut self) {}

    fn finish_reason_length(&mut self) {}

    async fn build_reply_chain(&mut self) -> Result<()> {
        let mut current_message = self.message.clone();
        // will loop through the reply chain
        while let Some(ref_message) = current_message.referenced_message.as_ref() {
            let message = self
                .bot
                .get_message(ref_message.id, ref_message.channel_id)
                .await?;
            self.add_user_message(message);
        }

        Ok(())
    }

    fn add_user_message(&mut self, message: DiscordMessage) {}
    fn add_tool_message(&mut self, msg: impl Into<String>) {}

    fn add_assistant_message(&mut self, msg: impl Into<String>) {}

    fn add_system_message(&mut self) {
        // TODO: push system message to front
    }

    fn add_developer_message(&mut self, msg: impl Into<String>) {}
}
