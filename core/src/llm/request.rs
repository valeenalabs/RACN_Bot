use crate::Bot;
use crate::llm::error::HandlerError;
use crate::llm::tool_call::ToolCallHandler;
use anyhow::Result;
use openrouter_sdk::client::Client as OpenRouterClient;
use openrouter_sdk::message::{ContentPart, Message as OpenRouterMessage, MessageContent};
use openrouter_sdk::response::FinishReason;
use openrouter_sdk::tool::ToolCall;
use std::collections::VecDeque;
use std::sync::{Arc, LazyLock};
use tracing::debug;
use twilight_model::channel::Message as DiscordMessage;
use twilight_model::id::Id;
use twilight_model::id::marker::MessageMarker;

// Yes it's not really a good way to do so. Do I care for now? No.
static OPENROUTER_API_KEY: LazyLock<String> =
    LazyLock::new(|| dotenvy::var("OPENROUTER_API_KEY").unwrap());
static BRAVE_API_KEY: LazyLock<String> = LazyLock::new(|| dotenvy::var("BRAVE_API_KEY").unwrap());
const PLACEHOLDER_RESPONSE: &str = "*cooking your answer...*";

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
                .api_key(&*OPENROUTER_API_KEY)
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
                    let message_content = choice.message.content.to_owned().unwrap();
                    let text = message_content.get_text();
                    // if a placeholder response has been sent (like for tool call), we update it.
                    // otherwise, send a new message
                    if let Some(response_id) = self.placeholder_response {
                        let _ = self
                            .bot
                            .send_response(text, response_id, message.channel_id)
                            .await;
                    } else {
                        let _ = self
                            .bot
                            .send_response(text, message.id, message.channel_id)
                            .await;
                    }
                    break;
                }
                FinishReason::ToolCalls => {
                    // sending a placeholder response that will be edited later
                    self.placeholder_response = Some(
                        self.bot
                            .send_response(PLACEHOLDER_RESPONSE, message.id, message.channel_id)
                            .await?,
                    );
                    self.finish_reason_tool_call(choice.message.tool_calls.to_owned())
                        .await
                }
                // some catch-all
                FinishReason::Error | FinishReason::ContentFilter => self.finish_reason_error(),
                FinishReason::Length => self.finish_reason_length(),
            }
        }

        Ok(())
    }

    async fn finish_reason_tool_call(&mut self, tool_call: Option<Vec<ToolCall>>) {
        let tool_call = tool_call.unwrap_or_default();
        let tool_call_handler = ToolCallHandler::new(self.bot.reqwest.clone());
        // since we receive a Vec, we'll iterate, even if the chances of having multiple tools in
        // one call are low
        for tool in tool_call {
            let args = tool.function.arguments;
            if tool.id.contains("search") {
                let result = tool_call_handler
                    .web_search(&args, &BRAVE_API_KEY)
                    .await
                    .unwrap_or(String::from("Empty results or tool error"));
                self.add_tool_message(result, tool.id);
            }
        }
    }

    /// When the finish reason received from OpenRouter is [`FinishReason::Error`] or
    /// [`FinishReason::ContentFilter`]
    fn finish_reason_error(&mut self) {}

    /// When the finish reason received from OpenRouter is [`FinishReason::Length`]
    fn finish_reason_length(&mut self) {}

    /// Builds the reply chain from the message at the origin of the request
    async fn build_reply_chain(&mut self, original_message: DiscordMessage) -> Result<()> {
        let mut current_message = original_message;
        // starts with the OG message received from the user, then checks if there's a reply
        // if there is one, we update the current_message and we check again
        while let Some(ref_message) = current_message.referenced_message.as_ref().to_owned() {
            let message = self
                .bot
                .get_message(ref_message.id, ref_message.channel_id)
                .await?;
            if message.author.bot {
                match message.author.id == self.bot.config.identity.id() {
                    true => self.add_assistant_message(&message.content, None, None, None),
                    false => self.add_user_message(&message),
                }
            }
            current_message = message;
        }

        Ok(())
    }

    /// Adds a [`OpenRouterUserMessage`] to the message chain of messages sent to the LLM
    fn add_user_message(&mut self, message: &DiscordMessage) {
        let name = self.bot.get_user_nickname(message.author.id);
        let mut content_part_vec: Vec<ContentPart> = Vec::new();
        content_part_vec.push(ContentPart::from_text(format!(
            "{} (ID: {}): {}",
            name, message.author.id, message.content
        )));

        // will collect all the possible attachments (audio or video) from the message
        for att in &message.attachments {
            if let Some(content_type) = att.content_type.as_ref() {
                if content_type.contains("image") {
                    content_part_vec.push(ContentPart::from_image(&att.url));
                }
                if content_type.contains("video") {
                    content_part_vec.push(ContentPart::from_video(&att.url))
                }
            }
        }

        // will collect all the possible GIF from the message
        // since the bot can't "see" a GIF, we only send the thumbnail
        for emb in &message.embeds {
            if emb.kind == "gifv" {
                content_part_vec.push(ContentPart::from_image(
                    &emb.thumbnail.as_ref().unwrap().url,
                ));
            }
        }

        let message_content = MessageContent::from_parts(content_part_vec);
        self.chat_message
            .push_back(OpenRouterMessage::user(message_content, Some(name)));
    }

    /// Adds a [`OpenRouterToolMessage`] to the chain of messages sent to the LLM
    fn add_tool_message(&mut self, msg: impl Into<String>, id: impl Into<String>) {
        let tool_message = OpenRouterMessage::tool(msg.into(), id.into());
        self.chat_message.push_back(tool_message)
    }

    /// Adds a [`OpenRouterAssistantMessage`] to the chain of messages sent to the LLM
    fn add_assistant_message(
        &mut self,
        msg: impl Into<String>,
        tool_calls: Option<Vec<ToolCall>>,
        reasoning: Option<String>,
        name: Option<String>,
    ) {
        let message_content = MessageContent::from_text(msg);
        self.chat_message.push_back(OpenRouterMessage::assistant(
            message_content,
            tool_calls,
            reasoning,
            name,
        ));
    }

    /// Adds a [`OpenRouterSystemMessage`] to the chain of messages sent to the LLM
    fn add_system_message(&mut self) {
        let prompt = self.bot.config.prompt.clone();
        self.chat_message
            .push_front(OpenRouterMessage::system(prompt))
    }

    //fn add_developer_message(&mut self, msg: impl Into<String>) {}
}
