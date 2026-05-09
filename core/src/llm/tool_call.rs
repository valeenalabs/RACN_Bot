use crate::llm::error::HandlerError;
use anyhow::Result;
use racn_brave_sdk::client::{BraveClient, BraveRequest};
use racn_brave_sdk::llm_context::BraveResponse;

#[derive(Debug)]
pub struct ToolCallHandler {
    reqwest: reqwest::Client,
}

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

        let formatted_results = format_search_results(results);
        Ok(formatted_results)
    }
}

fn format_search_results(results: Vec<BraveResponse>) -> String {
    let mut formatted_results: Vec<String> = Vec::new();
    for res in results {
        let mut parts: Vec<String> = Vec::new();
        if let Some(vec_generic) = res.generic {
            let mut generic_parts: Vec<String> = Vec::new();
            for i in vec_generic {
                let title = i.title.as_deref().unwrap_or("Unknown");
                let url = i.url.as_deref().unwrap_or("");
                let snippets = i.snippets.as_deref().unwrap_or(&[]);
                generic_parts.push(format!("[{title}]({url})\n{}", snippets.join("\n")));
            }
            parts.push(generic_parts.join("\n"));
        }
        formatted_results.push(parts.join("\n\n"));
    }
    formatted_results.join("")
}

#[cfg(test)]
mod tests {
    use super::*;
    use racn_brave_sdk::llm_context::response::GroundingItem;

    #[test]
    fn format_search_results_empty() {
        let results = format_search_results(vec![]);
        assert_eq!(results, "");
    }

    #[test]
    fn format_search_results_generic_none() {
        let grounding = BraveResponse {
            generic: None,
            poi: None,
            map: None,
        };

        let results = format_search_results(vec![grounding]);

        assert_eq!(results, "");
    }

    #[test]
    fn format_search_results_grounding_item_no_fields() {
        let grounding_item = GroundingItem {
            url: None,
            title: None,
            snippets: None,
        };

        let grounding = BraveResponse {
            generic: Some(vec![grounding_item]),
            poi: None,
            map: None,
        };

        let results = format_search_results(vec![grounding]);

        assert!(results.contains("Unknown"));
        assert!(results.contains("()"));
    }

    #[test]
    fn format_search_results_grounding_item_with_fields() {
        let grounding_item = GroundingItem {
            url: Some("https://example.com".to_string()),
            title: Some("Example".to_string()),
            snippets: Some(vec!["a snippet".to_string()]),
        };

        let grounding = BraveResponse {
            generic: Some(vec![grounding_item]),
            poi: None,
            map: None,
        };

        let results = format_search_results(vec![grounding]);
        assert_eq!(results, "[Example](https://example.com)\na snippet");
    }
}
