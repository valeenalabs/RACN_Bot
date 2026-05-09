use crate::error::OpenRouterError;
use crate::message::Message;
use crate::parameter::ModelParameters;
use crate::request::Request;
use crate::response::OpenRouterResponse;
use bon::Builder;
use std::collections::VecDeque;
use tracing::debug;

#[derive(Builder, Debug, Clone)]
#[builder(on(String, into))]
pub struct Client {
    pub messages: VecDeque<Message>,
    pub model_parameters: ModelParameters,
    pub reqwest: reqwest::Client,
    pub api_key: String,
}

impl Client {
    pub async fn send(&self) -> anyhow::Result<OpenRouterResponse> {
        const API_URL: &str = "https://openrouter.ai/api/v1/chat/completions";

        let request = Request::new(self.messages.clone(), self.model_parameters.clone());

        let response = self
            .reqwest
            .post(API_URL)
            .bearer_auth(&self.api_key)
            .header("X-Title", "Valeenaland")
            .json(&request)
            .send()
            .await
            .map_err(OpenRouterError::Request)?;

        let body_text = response.text().await.map_err(OpenRouterError::Request)?;
        debug!(body_text);

        Ok(
            serde_json::from_str::<OpenRouterResponse>(&body_text)
                .map_err(OpenRouterError::Json)?,
        )
    }
}
