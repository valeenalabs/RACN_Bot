use thiserror::Error;

#[derive(Error, Debug)]
pub(crate) enum BraveAPIError {
    #[error("There was an error while processing the requesting: {0}")]
    Request(#[from] reqwest::Error),
    #[error("There was an error while processing the JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("There was an unexpected error: {0}")]
    Unexpected(#[from] anyhow::Error),
}
