use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum HandlerError {
    #[error("There was an error while processing the JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Request failed {0}")]
    RequestFailed(#[from] anyhow::Error),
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
