//! Wiki URL fetcher module for the FMHY Discord bot.
//! 
//! This module is responsible for fetching, parsing, and storing URLs from the FMHY wiki.
//! It provides robust error handling and timeout management.

use std::sync::Arc;
use anyhow::Result;
use tracing::{info, instrument};
use crate::context::Context;
use crate::db_operations::{insert_wiki_urls, DbEntry};

// Sub-modules
pub mod config;
pub mod http_client;
pub mod database;

// Re-exports for convenience  
pub use config::{WikiFetcherConfig, WikiFetchResult};

/// Simple URL parser for basic markdown parsing
pub struct SimpleUrlParser;

impl SimpleUrlParser {
    /// Extract URLs from markdown content using a basic approach
    pub fn parse_urls(&self, content: &str) -> Result<Vec<DbEntry>> {
        use pulldown_cmark::{Event, Tag, TagEnd};
        
        let parser = pulldown_cmark::Parser::new(content);
        let mut urls_vec = Vec::new();
        let mut current_url = String::new();
        let mut current_text = String::new();
        let mut in_link = false;
        
        for event in parser {
            match event {
                Event::Start(Tag::Link { dest_url, .. }) => {
                    current_url = dest_url.to_string();
                    current_text.clear();
                    in_link = true;
                }
                Event::End(TagEnd::Link) => {
                    if in_link {
                        in_link = false;
                        
                        if let Some(entry) = self.process_url(&current_url, &current_text) {
                            urls_vec.push(entry);
                        }
                    }
                }
                Event::Text(text) if in_link => {
                    current_text.push_str(&text);
                }
                _ => {}
            }
        }
        
        Ok(urls_vec)
    }
    
    /// Process a single URL and create a database entry if valid
    fn process_url(&self, url: &str, text: &str) -> Option<DbEntry> {
        // Skip empty URLs
        if url.trim().is_empty() {
            return None;
        }
        
        // Clean the URL
        let cleaned_url = crate::util::clean_url(url).to_string();
        
        // Basic validation
        if !cleaned_url.starts_with("http://") && !cleaned_url.starts_with("https://") {
            return None;
        }
        
        Some(DbEntry::new()
            .with_url(cleaned_url)
            .with_name(text.trim().to_string()))
    }
}

/// Enhanced wiki fetcher
pub struct WikiFetcher {
    config: WikiFetcherConfig,
    parser: SimpleUrlParser,
}

impl WikiFetcher {
    /// Create a new WikiFetcher with default configuration
    pub fn new() -> Self {
        Self {
            config: WikiFetcherConfig::default(),
            parser: SimpleUrlParser,
        }
    }

    /// Simple fetch using the original single-page method
    #[instrument(skip(self, ctx))]
    pub async fn fetch_and_store_wiki_urls(&self, ctx: Arc<Context>) -> Result<WikiFetchResult> {
        info!("Starting simple wiki URL fetch operation");
        
        // Use the original fetch_wiki_urls implementation from url_submission_handler.rs
        // but with proper error handling
        let start_time = std::time::Instant::now();
        
        let client = &ctx.rqc;
        let content = client
            .get(&self.config.api_url)
            .timeout(std::time::Duration::from_secs(self.config.timeout_seconds))
            .send()
            .await?
            .text()
            .await?;
        
        let urls = self.parser.parse_urls(&content)?;
        let urls_parsed = urls.len();
        
        // Store to database
        insert_wiki_urls(ctx, urls).await?;
        
        let result = WikiFetchResult {
            urls_parsed,
            urls_stored: urls_parsed,
            urls_skipped: 0,
            warnings: Vec::new(),
            duration: start_time.elapsed(),
        };
        
        info!("Wiki fetch completed: {} URLs stored", result.urls_stored);
        Ok(result)
    }
}

impl Default for WikiFetcher {
    fn default() -> Self {
        Self::new()
    }
}

/// Convenience function to fetch wiki URLs with default configuration
pub async fn fetch_wiki_urls(ctx: Arc<Context>) -> Result<WikiFetchResult> {
    let fetcher = WikiFetcher::new();
    fetcher.fetch_and_store_wiki_urls(ctx).await
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_simple_url_parser() {
        let parser = SimpleUrlParser;
        let markdown = "[Example Site](https://example.com)";
        
        let result = parser.parse_urls(markdown).unwrap();
        assert_eq!(result.len(), 1);
    }
}