use thiserror::Error;

#[derive(Debug, Error)]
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
}
