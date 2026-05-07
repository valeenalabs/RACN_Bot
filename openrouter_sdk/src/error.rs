use serde::{Deserialize, Serialize};
use serde_json::Value;

// TODO: switch to thiserror and complete it
#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct Error {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<u16>,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Value>,
}
