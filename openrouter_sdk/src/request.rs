use crate::message::Message;
use crate::parameter::ModelParameters;
use serde::Serialize;
use std::collections::VecDeque;

#[derive(Serialize, Clone)]
pub struct Request {
    pub messages: VecDeque<Message>,
    #[serde(flatten)]
    pub parameters: ModelParameters,
}

impl Request {
    pub fn new(messages: VecDeque<Message>, parameters: ModelParameters) -> Self {
        Self {
            messages,
            parameters,
        }
    }
}
