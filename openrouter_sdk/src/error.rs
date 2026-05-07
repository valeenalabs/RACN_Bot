use derive_new::new;
use serde::{Deserialize, Serialize};
use serde_json::Value;

// Eventually switch this to use thiserror
#[derive(new, Serialize, Deserialize, Debug, PartialEq)]
pub struct Error {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<u16>,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Value>,
}

impl From<reqwest::Error> for Error {
    fn from(error: reqwest::Error) -> Self {
        Self::new(error.status().map(|i| i.as_u16()), error.to_string(), None)
    }
}

impl From<serde_json::Error> for Error {
    fn from(value: serde_json::Error) -> Self {
        Self::new(None, value.to_string(), None)
    }
}
