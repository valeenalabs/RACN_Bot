use serde::Deserialize;
use thiserror::Error;

#[derive(Error, Debug, Deserialize)]
pub enum SearchError {
    #[error("SearchResponse deserialization failed with code {status:?}: {err:?}")]
    DeserializeError { status: Option<u16>, err: String },
    #[error("Failed to deserialzie Error from response: {parse_err:?} (body: {body_text:?})")]
    ParseError {
        parse_err: String,
        body_text: String,
    },
}
