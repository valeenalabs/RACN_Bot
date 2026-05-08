use serde::Deserialize;
use thiserror::Error;

#[derive(Debug, Error, Deserialize)]
pub(crate) enum HandlerError {
    #[error("There was an error while processing the JSON: {0}")]
    Json(#[from] serde_json::Error),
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
