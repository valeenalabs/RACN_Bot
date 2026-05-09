use crate::Bot;
use crate::llm::error::HandlerError;
use anyhow::Result;
use openrouter_sdk::client::OpenRouterClient;
use openrouter_sdk::message::{
    ContentPart,
    Message as OpenRouterMessage,
    MessageContent,
    VideoInputContent,
};
use openrouter_sdk::response::FinishReason;
use std::collections::VecDeque;
use std::sync::Arc;
use tracing::debug;
use twilight_model::channel::Message as DiscordMessage;
use twilight_model::id::Id;
use twilight_model::id::marker::MessageMarker;

#[derive(Debug)]
pub struct LLMRequestHandler {
    bot: Arc<Bot>,
    placeholder_response: Option<Id<MessageMarker>>,
    chat_message: VecDeque<OpenRouterMessage>,
}

impl LLMRequestHandler {
    pub fn new(bot: Arc<Bot>) -> Self {
        Self {
            bot,
            placeholder_response: None,
            chat_message: VecDeque::new(),
        }
    }

    pub async fn create(&mut self, message: DiscordMessage) -> Result<()> {
        self.add_system_message();
        self.add_user_message(&message);
        self.build_reply_chain(message.clone()).await?;

        loop {
            let client = OpenRouterClient::builder()
                .messages(self.chat_message.clone())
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
                    message_id: message.id.to_string(),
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
                    message_id: message.id.to_string(),
                })?;

            debug!("Finish reason: {}", choice.finish_reason.to_string());
            let finish_reason = &choice.finish_reason;
            match finish_reason {
                FinishReason::Stop => {
                    self.finish_reason_stop();
                    break;
                }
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

    async fn build_reply_chain(&mut self, original_message: DiscordMessage) -> Result<()> {
        let mut current_message = original_message;
        // will loop through the reply chain
        while let Some(ref_message) = current_message.referenced_message.as_ref().to_owned() {
            let message = self
                .bot
                .get_message(ref_message.id, ref_message.channel_id)
                .await?;
            if message.author.bot {
                match message.author.id == self.bot.config.identity.id() {
                    true => self.add_assistant_message(&message.content),
                    false => self.add_user_message(&message),
                }
            }
            current_message = message;
        }

        Ok(())
    }

    fn add_user_message(&mut self, message: &DiscordMessage) {
        let name = self.bot.get_user_nickname(message.author.id);
        let text = format!("{} (ID: {}): {}", name, message.author.id, message.content);
        let mut content_part_vec: Vec<ContentPart> = Vec::new();

        for att in &message.attachments {
            if let Some(content_type) = att.content_type.as_ref() {
                if content_type.contains("image") {
                    content_part_vec.push(ContentPart::image(&att.url));
                }
                if content_type.contains("video") {
                    content_part_vec.push(ContentPart::video(&att.url))
                }
            }
        }

        for emb in &message.embeds {
            if emb.kind == "gifv" {
                content_part_vec.push(ContentPart::image(&emb.thumbnail.as_ref().unwrap().url));
            }
        }

        let message_content = MessageContent::new(text, content_part_vec);
        self.chat_message
            .push_back(OpenRouterMessage::user(message_content));
    }

    fn add_tool_message(&mut self, msg: impl Into<String>) {}

    fn add_assistant_message(&mut self, msg: impl Into<String>) {}

    fn add_system_message(&mut self) {
        // TODO: push system message to front
    }

    fn add_developer_message(&mut self, msg: impl Into<String>) {}
}
