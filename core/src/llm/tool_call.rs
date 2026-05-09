use crate::llm::error::HandlerError;
use anyhow::Result;
use openrouter_sdk::tool::ToolCall;
use racn_brave_sdk::client::{BraveClient, BraveRequest};
use racn_brave_sdk::llm_context::BraveResponse;
use serde::Deserialize;

#[derive(Deserialize)]
struct SearchArgs {
    query: Option<BraveRequest>,
    queries: Option<Vec<BraveRequest>>,
}

impl SearchArgs {
    pub fn new(query: Option<BraveRequest>, queries: Option<Vec<BraveRequest>>) -> Self {
        Self { query, queries }
    }
}

#[derive(Debug)]
pub struct ToolCallHandler {
    reqwest: reqwest::Client,
}

pub struct ToolCallResult {}

impl ToolCallHandler {
    pub fn new(reqwest: reqwest::Client) -> ToolCallHandler {
        Self { reqwest }
    }
    pub async fn web_search(&self, args: &str, api_key: &str) -> Result<String> {
        let brave_client = BraveClient::new(self.reqwest.clone(), api_key);
        let req_vec =
            serde_json::from_str::<Vec<BraveRequest>>(args).map_err(HandlerError::Json)?;

        let mut results: Vec<BraveResponse> = Vec::new();

        for req in &req_vec {
            let result = brave_client.search(req).await?;
            results.push(result);
        }

        let mut formatted_results: Vec<String> = Vec::new();
        for res in results {
            let mut parts: Vec<String> = Vec::new();
            if let Some(vec_generic) = res.generic {
                let mut generic_parts: Vec<String> = Vec::new();
                for i in vec_generic {
                    let title = i.title.as_deref().unwrap_or("Unknwon");
                    let url = i.url.as_deref().unwrap_or("");
                    let snippets = i.snippets.as_deref().unwrap_or(&[]);
                    generic_parts.push(format!("[{title}]({url})\n{}", snippets.join("\n")));
                }
                parts.push(generic_parts.join("\n"));
            }
            formatted_results.push(parts.join("\n\n"));
        }

        Ok(formatted_results.join(""))
    }
}
