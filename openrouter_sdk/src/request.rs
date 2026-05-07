use crate::message::Message;
use crate::parameter::ModelParameters;
use serde::Serialize;
use std::collections::VecDeque;

#[derive(Serialize, Clone)]
pub struct OpenRouterRequest {
    pub messages: VecDeque<Message>,
    #[serde(flatten)]
    pub parameters: ModelParameters,
}

impl OpenRouterRequest {
    pub fn new(messages: VecDeque<Message>, parameters: ModelParameters) -> Self {
        Self {
            messages,
            parameters,
        }
    }
}
