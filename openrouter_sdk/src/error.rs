use thiserror::Error;

#[derive(Error, Debug)]
pub(crate) enum OpenRouterError {
    #[error("There was an error serving the request: {0}")]
    Request(#[from] reqwest::Error),
    #[error("There was an error with the (de)serialization: {0}")]
    Json(#[from] serde_json::Error),
}
