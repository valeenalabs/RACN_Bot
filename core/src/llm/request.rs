use crate::Bot;
use crate::brave_sdk::llm_context::request::{LLMContextRequest, LLMContextRequestBodyBuilder};
use crate::brave_sdk::llm_context::response::LLMContextResponse;
use crate::cache::custom_cache::cache::Cacheable;
use crate::llm::user_message_handler::create_user_message;
use anyhow::Result;
use derive_new::new;
use openrouter_sdk::client::OpenRouterClient;
use openrouter_sdk::message::{Message, MessageContent};
use openrouter_sdk::response::FinishReason;
use openrouter_sdk::tool::ToolCall;
use serde::Deserialize;
use std::collections::VecDeque;
use std::sync::Arc;
use thiserror::Error;
use tracing::log::warn;
use tracing::{debug, error};
use twilight_model::channel::Message as DiscordMessage;

#[derive(Debug, Error, Deserialize)]
enum HandlerError {
    #[error(
        "OpenRouter Request failed for model={model}, identity={identity}, \
	message_id={message_id}\nStatus: {status:?}, Error: {err}"
    )]
    RequestFailed {
        model: String,
        identity: String,
        message_id: String,
        status: Option<u16>,
        err: String,
    },
    #[error(
        "OpenRouter Response for:\nmodel={model}\nidentity={identity}\nmessage_id={message_id\
	}"
    )]
    NoChoice {
        model: String,
        identity: String,
        message_id: String,
    },
    #[error("There was en error with the tool from bot={identity} for message_id={message_id}")]
    ToolCall {
        identity: String,
        message_id: String,
    },
    #[error("An invalid tool name was received. message_id={message_id}")]
    InvalidToolName { message_id: String },
    #[error(
        "There was an error while deserializing the search tool args for \
	message_id={message_id}! Error: \
	{err}"
    )]
    SearchArgsDeserialize { message_id: String, err: String },
    #[error(
        "There was an error while building the search request for message_id={message_id}: \
	\nError={err}"
    )]
    SearchRequestBuild { message_id: String, err: String },
    #[error("There was an error with the search response for message_id={message_id}\nError={err}")]
    SearchResponse { message_id: String, err: String },
}

#[derive(new)]
pub struct LLMRequestHandler {
    bot: Arc<Bot>,
    message: DiscordMessage,
}

impl LLMRequestHandler {
    pub async fn create(&mut self) -> Result<()> {
        let mut response_sent = false;

        let mut chat_message_vec: VecDeque<Message> = VecDeque::new();
        chat_message_vec.push_back(Message::user(self.message.content.clone()));

        for msg in self.build_reply_chain().await? {
            chat_message_vec.push_front(msg);
        }

        chat_message_vec.push_front(Message::system(self.bot.config.prompt.clone()));

        loop {
            let client = OpenRouterClient::builder()
                .messages(chat_message_vec.clone())
                .model_parameters(self.bot.config.parameters.clone())
                .reqwest(self.bot.reqwest.clone())
                .api_key(String::new()) // TODO: implement API key retrieval
                .build();

            // Response received from OpenRouter.
            let response = client.send().await.map_err(|e| HandlerError::RequestFailed {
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
            if choice.finish_reason == FinishReason::ToolCalls {
                self.message.id = self
                    .bot
                    .send_response(
                        "*cooking your answer...*",
                        self.message.id,
                        self.message.channel_id,
                    )
                    .await?;
                response_sent = true;

                chat_message_vec.push_back(choice.message.clone());
                if let Message::Assistant { tool_calls, .. } = &choice.message {
                    for tool_call in tool_calls.iter().flatten() {
                        chat_message_vec.push_back(self.handle_tool_call(tool_call).await?);
                    }
                }
            } else if choice.finish_reason == FinishReason::Stop {
                if let Message::Assistant {
                    content: Some(MessageContent::Text(msg)),
                    ..
                } = &choice.message
                {
                    if response_sent {
                        self.bot
                            .edit_message(msg.clone(), self.message.id, self.message.channel_id)
                            .await?;
                    } else {
                        self.bot
                            .send_response(msg.clone(), self.message.id, self.message.channel_id)
                            .await?;
                    }
                } else {
                    warn!("AssistantMessage was empty!");
                }
                break;
            } else {
                error!(
                    "OpenRouter Response finish reason was incorrect! Finish reason: {}",
                    choice.finish_reason.to_string()
                );
                if let Message::Assistant { content: None, .. } = &choice.message {
                    chat_message_vec.push_back(Message::assistant("I'm a bot and I borked! :D"));
                }
                break;
            }
        }

        Ok(())
    }

    async fn build_reply_chain(&self) -> Result<VecDeque<Message>> {
        // container for the reply chain
        let mut reply_chain: VecDeque<DiscordMessage> = VecDeque::new();
        let mut chat_message_vec: VecDeque<Message> = VecDeque::new();

        let mut current_message = self.message.clone();
        // will loop through the reply chain
        while let Some(ref_message) = current_message.referenced_message.as_ref() {
            if let Some(cached_message) = self.bot.custom_cache.get_message(ref_message.id).await {
                reply_chain.push_back(cached_message.into());
            } else {
                let msg = self
                    .bot
                    .get_message(ref_message.id, self.message.channel_id)
                    .await?;
                reply_chain.push_back(msg);
            }
            current_message = ref_message.as_ref().clone();
        }

        for msg in reply_chain {
            if msg.author.bot {
                chat_message_vec.push_back(Message::assistant(msg.content));
            } else {
                chat_message_vec.push_back(Message::user(create_user_message(msg)?));
            }
        }

        Ok(chat_message_vec)
    }

    async fn handle_tool_call(&self, tool: &ToolCall) -> Result<Message> {
        let tool = tool.clone();
        let function = tool.function.name;

        debug!("Tool Name: {function}");
        if function.contains("search") {
            let result = self
                .handle_tool_web_search(tool.function.arguments.clone())
                .await?;
            if let Some(res) = result {
                return Ok(Message::tool_result(tool.id, res));
            } else {
                error!("Cannot send empty search results!");
            }
        } else {
            error!("An invalid tool name was requested: {function}");
        }

        Err(HandlerError::ToolCall {
            identity: self.bot.config.identity.to_string(),
            message_id: self.message.id.to_string(),
        }
        .into())
    }

    async fn handle_tool_web_search(&self, args: String) -> Result<Option<String>> {
        debug!("Entering handle_tool_web_search...");
        debug!(args);
        let mut args = serde_json::from_str::<LLMContextRequest>(&args)
            .inspect_err(|e| error!("There was an error while serializing the search ags: {e}"))?;

        if args.query.is_none() {
            args.query = args.queries.take().unwrap_or_default().into_iter().next();
        }

        debug!(args.query);
        let request = LLMContextRequestBodyBuilder::default()
            .query(args.query.unwrap_or_default())
            .build()?;

        debug!("Sending the search request...");
        let search = request.send(self.bot.reqwest.clone()).await?;
        let formatted_results = self.format_search_results(search).await?;
        if formatted_results.is_empty() {
            warn!("Formatted Results for Search are empty!");
            Ok(None)
        } else {
            Ok(Option::from(formatted_results))
        }
    }

    async fn format_search_results(&self, results: LLMContextResponse) -> Result<String> {
        let mut parts = Vec::new();
        /* let mut source: HashMap<String, serde_json::Value> = HashMap::new();
        if let Some(_source) = results.sources {
            source = _source;
        }*/
        if let Some(items) = results.grounding {
            if let Some(generic) = items.generic {
                for i in generic {
                    let title = i.title.as_deref().unwrap_or("Unknown");
                    let url = i.url.as_deref().unwrap_or("");
                    let snippets = i.snippets.as_deref().unwrap_or(&[]);
                    parts.push(format!("[{title}]({url})\n{}", snippets.join("\n")));
                }
            } else {
                warn!("Empty 'generic' results received!");
                parts.push("Empty results!".to_string());
            }
            let result = parts.join("\n\n");
            // debug!("Formatted results: {result}");
            Ok(result)
        } else {
            error!("Error while formatting the search results!");
            Ok(String::from(
                "There was an error with the request. Please inform the user.",
            ))
        }
    }
}
