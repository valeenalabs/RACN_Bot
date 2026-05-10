use crate::Bot;
use crate::llm::error::HandlerError;
use crate::llm::tool_call::ToolCallHandler;
use anyhow::Result;
use openrouter_sdk::client::Client as OpenRouterClient;
use openrouter_sdk::message::{
    AssistantMessage,
    ContentPart,
    Message as OpenRouterMessage,
    MessageContent,
    SystemMessage,
    ToolMessage,
    UserMessage,
};
use openrouter_sdk::response::FinishReason;
use openrouter_sdk::tool::ToolCall;
use std::collections::VecDeque;
use std::sync::{Arc, LazyLock};
use tracing::{Instrument, debug, error, warn};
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
        let span = tracing::info_span!(
            "llm_request",
            session_id = %message.id,
            channel_id = %message.channel_id,
            bot = %self.bot.config.identity
        );

        async move {
            debug!("Received request from {}", message.author.id);
            let message_id = &message.id;
            let channel_id = &message.channel_id;

            self.chat_message.push_front(
                SystemMessage::builder()
                    .content(self.bot.config.prompt.clone().into())
                    .build()
                    .into_message(),
            );
            self.build_reply_chain(&message).await?;
            let user_msg_tuple = self.build_user_message_content(&message).await;
            self.chat_message.push_back(
                UserMessage::builder()
                    .content(user_msg_tuple.0)
                    .name(user_msg_tuple.1)
                    .build()
                    .into_message(),
            );

            let mut iteration = 0_u32;
            loop {
                iteration += 1;
                let loop_span = tracing::debug_span!("llm_loop_operation", iteration);
                let _guard = loop_span.enter();

                debug!("Entering the loop");
                let client = OpenRouterClient::builder()
                    .messages(self.chat_message.clone())
                    .model_parameters(self.bot.config.parameters.clone())
                    .reqwest(self.bot.reqwest.clone())
                    .api_key(&*OPENROUTER_API_KEY)
                    .build();

                // Response received from OpenRouter.
                let response = client
                    .send()
                    .instrument(tracing::debug_span!("openrouter_send"))
                    .await
                    .inspect_err(|e| error!("{e}"))?;

                // The LLM choice. Will always be the first.
                let choice = response
                    .choices
                    .first()
                    .ok_or_else(|| HandlerError::NoChoice {
                        model: self.bot.config.parameters.model.clone(),
                        identity: self.bot.config.identity.to_string(),
                        message_id: message.id.to_string(),
                    })
                    .inspect_err(|e| error!("{e}"))?;

                debug!("Finish reason: {}", choice.finish_reason.to_string());
                let finish_reason = &choice.finish_reason;
                match finish_reason {
                    FinishReason::Stop => {
                        let message_content = choice.message.content.to_owned().unwrap();
                        let text = message_content.get_text();
                        // if a placeholder response has been sent (like for tool call), we update it.
                        // otherwise, send a new message
                        if let Some(response_id) = self.placeholder_response {
                            let _ = self.bot.edit_message(text, response_id, *channel_id).await;
                        } else {
                            let _ = self.bot.send_response(text, *message_id, *channel_id).await;
                        }
                        break;
                    }
                    FinishReason::ToolCalls => {
                        // sending a placeholder response that will be edited later
                        if self.placeholder_response.is_none() {
                            self.placeholder_response = Some(
                                self.bot
                                    .send_response(PLACEHOLDER_RESPONSE, *message_id, *channel_id)
                                    .await?,
                            );
                        }

                        self.finish_reason_tool_call(choice.message.tool_calls.to_owned())
                            .await?
                    }
                    // some catch-all
                    FinishReason::Error | FinishReason::ContentFilter => self.finish_reason_error(),
                    FinishReason::Length => self.finish_reason_length(),
                }
            }

            Ok(())
        }
        .instrument(span)
        .await
    }

    async fn finish_reason_tool_call(&mut self, tool_call: Option<Vec<ToolCall>>) -> Result<()> {
        let tool_calls = &tool_call.unwrap_or_default();
        let tool_call_handler = ToolCallHandler::new(self.bot.reqwest.clone());

        // since we receive a Vec, we'll iterate, even if the chances of having multiple tools in
        // one call are low
        let mut tool_results: Vec<(String, String)> = vec![];
        for tool in tool_calls.iter().take(2) {
            let function = &tool.function;
            let tool_id = &tool.id;
            let args = &function.arguments;
            let result = match function.name.as_str() {
                "google_search" | "brave_search" | "search" => tool_call_handler
                    .web_search(args, &BRAVE_API_KEY)
                    .await
                    .unwrap_or_else(|e| format!("Tool error: {e}")),
                _ => {
                    warn!("Unknown tool name: {}", function.name);
                    "Unknown tool name".to_string()
                }
            };
            tool_results.push((result, tool_id.to_owned()));
        }
        let assistant_message = AssistantMessage::builder()
            .tool_calls(tool_calls.to_owned())
            .build()
            .into_message();
        self.chat_message.push_back(assistant_message);

        for (content, id) in tool_results {
            let tool_message = ToolMessage::builder()
                .content(content.into())
                .tool_call_id(id)
                .build()
                .into_message();
            self.chat_message.push_back(tool_message);
        }

        Ok(())
    }

    /// When the finish reason received from OpenRouter is [`FinishReason::Error`] or
    /// [`FinishReason::ContentFilter`]
    fn finish_reason_error(&mut self) {}

    /// When the finish reason received from OpenRouter is [`FinishReason::Length`]
    fn finish_reason_length(&mut self) {}

    /// Builds the reply chain from the message at the origin of the request
    async fn build_reply_chain(&mut self, original_message: &DiscordMessage) -> Result<()> {
        let mut current_message = original_message.to_owned();
        let mut reply_chain: Vec<OpenRouterMessage> = vec![];

        // starts with the OG message received from the user, then checks if there's a reply
        // if there is one, we update the current_message and we check again
        while let Some(ref_message) = current_message.referenced_message.as_ref() {
            let ref_id = ref_message.id;
            let ref_channel_id = ref_message.channel_id;
            let message = self.bot.get_message(ref_id, ref_channel_id).await?;
            if message.author.bot {
                match message.author.id == self.bot.config.identity.id() {
                    true => reply_chain.push(
                        AssistantMessage::builder()
                            .content(MessageContent::from_text(&message.content))
                            .build()
                            .into_message(),
                    ),
                    false => {
                        let (content, name) = self.build_user_message_content(&message).await;
                        let user_message = UserMessage::builder()
                            .content(content)
                            .name(name)
                            .build()
                            .into_message();
                        reply_chain.push(user_message);
                    }
                }
            } else {
                let (content, name) = self.build_user_message_content(&message).await;
                let user_message = UserMessage::builder()
                    .content(content)
                    .name(name)
                    .build()
                    .into_message();
                reply_chain.push(user_message);
            }
            current_message = message;
        }

        // Current the reply chain starts with the more recent messages. But we wanna send it in
        // the natural reading order to the LLM so we reverse the chain.
        reply_chain.reverse();
        for reply in reply_chain {
            // Now that the reply chain has been constructed in the right order, we can do a
            // simple "push back" in the VecDeque
            self.chat_message.push_back(reply)
        }
        Ok(())
    }

    async fn build_user_message_content(
        &self,
        message: &DiscordMessage,
    ) -> (MessageContent, String) {
        let mut content_part_vec: Vec<ContentPart> = Vec::new();
        let name = self
            .bot
            .get_user_nickname(message.author.id)
            .await
            .unwrap_or("".to_string());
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

        (MessageContent::from_parts(content_part_vec), name)
    }
}
