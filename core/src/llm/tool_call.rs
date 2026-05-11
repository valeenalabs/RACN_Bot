use crate::llm::error::HandlerError;
use anyhow::Result;
use racn_brave_sdk::client::{BraveClient, BraveRequest};
use racn_brave_sdk::llm_context::request::QueryParameters;
use racn_brave_sdk::llm_context::response::GroundingItem;
use racn_brave_sdk::llm_context::{BraveResponse, Country, SearchLang};
use serde::Deserialize;
use tracing::debug;

#[allow(unused)]
#[derive(Deserialize)]
struct SearchArgs {
    query: Option<String>,
    queries: Option<Vec<String>>,
    country: Option<Country>,
    search_lang: Option<SearchLang>,
}

#[derive(Debug)]
pub struct ToolCallHandler {
    reqwest: reqwest::Client,
}

impl ToolCallHandler {
    pub fn new(reqwest: reqwest::Client) -> ToolCallHandler {
        Self { reqwest }
    }
    pub async fn web_search(&self, args: &str, api_key: &str) -> Result<String> {
        debug!(args);
        let brave_client = BraveClient::new(self.reqwest.clone(), api_key);
        let req = serde_json::from_str::<SearchArgs>(args).map_err(HandlerError::Json)?;
        let mut queries: Vec<String> = vec![];
        if let Some(query) = req.query {
            queries = vec![query]
        } else if let Some(q) = req.queries {
            queries = q
        };

        let mut results: Vec<BraveResponse> = Vec::new();
        for q in queries {
            let param = QueryParameters::builder().query(q).build();
            let req = BraveRequest::builder().query(param).build();
            let result = brave_client.search(&req).await?;
            results.push(result);
        }
        //    debug!("{}", results.len());

        let formatted_results = format_search_results(results);
        //   debug!(formatted_results);
        Ok(formatted_results)
    }
}

fn format_search_results(results: Vec<BraveResponse>) -> String {
    let mut formatted_results: Vec<String> = Vec::new();
    for res in results {
        let mut parts: Vec<String> = Vec::new();
        let grounding = res.grounding;
        if let Some(generic) = grounding.generic {
            let res = format_grounding_items(generic);
            parts.push(res.join("[Generic]\n"));
        }
        if let Some(poi) = grounding.poi {
            let res = format_grounding_items(vec![poi]);
            parts.push(res.join("[POI]\n"));
        }
        if let Some(map) = grounding.map {
            let res = format_grounding_items(map);
            parts.push(res.join("[MAP]\n"));
        }
        formatted_results.push(parts.join("\n\n"));
    }
    formatted_results.join("")
}

fn format_grounding_items(items: Vec<GroundingItem>) -> Vec<String> {
    let mut parts: Vec<String> = vec![];
    for i in items {
        let title = i.title.as_deref().unwrap_or("Unknown Title");
        let url = i.url.as_deref().unwrap_or("No URL available");
        let snippets = i.snippets.as_deref().unwrap_or(&[]);
        parts.push(format!("[{title}]({url})\n{}", snippets.join("\n")));
    }

    parts
}
