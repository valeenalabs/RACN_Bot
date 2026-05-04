use crate::brave_sdk::search::{Country, SearchLang, SearchRequestBuilder, SearchResponse};
use crate::cache::custom_cache::cache::Cacheable;
use crate::llm::user_message_handler::create_user_message;
use crate::openrouter_sdk::messages::{
	AssistantMessageBuilder, ChatMessage, SystemMessageBuilder, ToolMessageBuilder,
};
use crate::openrouter_sdk::request::OpenRouterRequestBuilder;
use crate::openrouter_sdk::responses::ChatChoice;
use crate::openrouter_sdk::tools::SearchToolArgs;
use crate::Bot;
use anyhow::Result;
use serde::Deserialize;
use std::collections::VecDeque;
use std::sync::Arc;
use derive_new::new;
use thiserror::Error;
use tracing::error;
use twilight_model::channel::Message;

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
    message: Message,
}

impl LLMRequestHandler {
    pub async fn create(&self) -> Result<()> {
        let mut or_req = OpenRouterRequestBuilder::default();
        or_req.parameters(self.bot.config.parameters.clone());

        let mut chat_message_vec: VecDeque<ChatMessage> = VecDeque::new();
        chat_message_vec.push_front(ChatMessage::System(
            SystemMessageBuilder::default()
                .content(self.bot.config.prompt.clone())
                .build()?,
        ));
        chat_message_vec.push_back(ChatMessage::User(create_user_message(
            self.message.clone(),
        )?));

        for msg in self.build_reply_chain().await? {
            chat_message_vec.push_back(msg);
        }

        loop {
            let request = OpenRouterRequestBuilder::default()
                .parameters(self.bot.config.parameters.clone())
                .messages(chat_message_vec.clone())
                .build()?;

            // Response received from OpenRouter.
            let response = request.send(self.bot.reqwest.clone()).await.map_err(|e| {
                HandlerError::RequestFailed {
                    model: request.parameters.model.clone(),
                    identity: self.bot.config.identity.to_string(),
                    message_id: self.message.id.to_string(),
                    status: e.code.map(|s| s),
                    err: e.message,
                }
            })?;

            // The LLM choice. Will always be the first.
            let choice = response
                .choices
                .first()
                .ok_or_else(|| HandlerError::NoChoice {
                    model: request.parameters.model.clone(),
                    identity: self.bot.config.identity.to_string(),
                    message_id: self.message.id.to_string(),
                })?;

            let finish_reason = choice.finish_reason.as_str();
            if finish_reason == "tool_calls" {
                chat_message_vec.push_back(self.handle_tool_call(choice).await?);
                chat_message_vec.push_back(ChatMessage::Assistant(choice.message.clone()));
            } else if finish_reason != "stop" {
                error!(
                    "OpenRouter Response finish reason was incorrect! Finish reason: {}",
                    finish_reason
                );
                if choice.message.content.is_empty() {
                    chat_message_vec.push_back(ChatMessage::Assistant(
                        AssistantMessageBuilder::default()
                            .content("I'm a bot and I borked! :D")
                            .build()?,
                    ));
                }
            }
        }
    }

    async fn build_reply_chain(&self) -> Result<VecDeque<ChatMessage>> {
        // container for the reply chain
        let mut reply_chain: VecDeque<Message> = VecDeque::new();
        let mut chat_message_vec: VecDeque<ChatMessage> = VecDeque::new();

        let mut current_message = self.message.clone();
        // will loop through the reply chain
        while let Some(ref_message) = current_message.referenced_message.as_ref() {
            if let Some(cached_message) = self.bot.custom_cache.get_message(ref_message.id).await {
                reply_chain.push_back(cached_message.into());
            } else {
                let messages = self
                    .bot
                    .http
                    .channel_messages(ref_message.channel_id)
                    .before(ref_message.id)
                    .limit(50)
                    .await?
                    .model()
                    .await?;
                self.bot.custom_cache.bulk_cache_messages(messages).await?;
                let fetched = self
                    .bot
                    .http
                    .message(ref_message.channel_id, ref_message.id)
                    .await
                    .unwrap()
                    .model()
                    .await?;
                self.bot.custom_cache.cache_message(fetched.clone()).await?;
            }
            current_message = ref_message.as_ref().clone();
        }

        for msg in reply_chain {
            if msg.author.bot {
                let assistant_message = ChatMessage::Assistant(
                    AssistantMessageBuilder::default()
                        .content(msg.content)
                        .build()?,
                );
                chat_message_vec.push_back(assistant_message);
            } else {
                let user_message = ChatMessage::User(create_user_message(msg)?);
                chat_message_vec.push_back(user_message);
            }
        }

        Ok(chat_message_vec)
    }

    async fn handle_tool_call(&self, choice: &ChatChoice) -> Result<ChatMessage> {
        let function = choice
            .message
            .tool_calls
            .clone()
            .ok_or_else(|| HandlerError::ToolCall {
                identity: self.bot.config.identity.to_string(),
                message_id: self.message.id.to_string(),
            })?;

        let mut tool_message_builder = ToolMessageBuilder::default();
        for tool in function.iter() {
            if tool.function.name.as_str() == "web_search" {
                let result = self
                    .handle_tool_web_search(tool.function.arguments.clone())
                    .await?;
                if let Some(res) = result {
                    tool_message_builder.content(res);
                }
            } else {
                // TODO: send the error
                HandlerError::InvalidToolName {
                    message_id: self.message.id.to_string(),
                };
            }
        }

        Ok(ChatMessage::Tool(tool_message_builder.build()?))
    }

    async fn handle_tool_web_search(&self, args: String) -> Result<Option<String>> {
        let args = serde_json::from_str::<SearchToolArgs>(&args).map_err(|err| {
            HandlerError::SearchArgsDeserialize {
                message_id: self.message.id.to_string(),
                err: err.to_string(),
            }
        })?;

        let search = SearchRequestBuilder::default()
            .query(args.query)
            .country(Some(Country::from(args.country.parse()?)))
            .search_lang(Some(SearchLang::from(args.search_lang.parse()?)))
            .build()
            .map_err(|e| HandlerError::SearchRequestBuild {
                message_id: self.message.id.to_string(),
                err: e.to_string(),
            })?
            .send(self.bot.reqwest.clone())
            .await
            .map_err(|e| HandlerError::SearchResponse {
                message_id: self.message.id.to_string(),
                err: e.to_string(),
            })?;

        let formatted_results = self.format_search_results(search).await?;
        if formatted_results.is_empty() {
            Ok(None)
        } else {
            Ok(Option::from(formatted_results))
        }
    }

    async fn format_search_results(&self, search: SearchResponse) -> Result<String> {
        let results = search.web.unwrap().results;

        let mut formatted_results: Vec<String> = Vec::new();
        formatted_results.push(format!("Search results for: {}", search.query.original));

        let mut count = 0;
        for res in results.iter() {
            let string = format!(
                "[] Title: {}\nURL: {}\nDescription: {}",
                res.title,
                res.url,
                res.description.clone().unwrap()
            );
            formatted_results.push(string);
            count = count + 1;
        }

        Ok(formatted_results.join("\n"))
    }
}
