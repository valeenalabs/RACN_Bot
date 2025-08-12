//! Enhanced wiki URL fetcher module for the FMHY Discord bot.
//! 
//! This module provides robust, scalable fetching of URLs from FMHY wiki content
//! with support for multiple sources, advanced parsing, and proper error handling.

pub mod config;
pub mod http_client;
pub mod parser;
pub mod database;
pub mod multi_source;

use std::sync::Arc;
use std::time::Instant;
use anyhow::{Result, Context as AnyhowContext};
use tracing::{info, error, instrument};

use crate::context::Context;
use config::{WikiFetcherConfig, WikiFetchResult};
use multi_source::{MultiSourceConfig, MultiSourceFetcher};
use parser::WikiMarkdownParser;
use database::WikiDatabaseManager;

/// Main orchestrator for wiki fetching operations
pub struct WikiFetcher {
    config: WikiFetcherConfig,
    multi_source_config: MultiSourceConfig,
}

impl WikiFetcher {
    /// Create a new WikiFetcher with default configuration
    pub fn new() -> Self {
        Self {
            config: WikiFetcherConfig::default(),
            multi_source_config: MultiSourceConfig::default(),
        }
    }

    /// Create a WikiFetcher with custom configuration
    pub fn with_config(config: WikiFetcherConfig) -> Self {
        let mut multi_source_config = MultiSourceConfig::default();
        multi_source_config.base_config = config.clone();
        
        Self {
            config,
            multi_source_config,
        }
    }

    /// Create a WikiFetcher with both configurations
    pub fn with_full_config(config: WikiFetcherConfig, multi_source_config: MultiSourceConfig) -> Self {
        Self {
            config,
            multi_source_config,
        }
    }

    /// Fetch and store wiki URLs using the enhanced multi-source approach
    #[instrument(skip(self, ctx))]
    pub async fn fetch_and_store_wiki_urls(&self, ctx: Arc<Context>) -> Result<WikiFetchResult> {
        let start_time = Instant::now();
        info!("Starting enhanced wiki URL fetch operation");

        let mut result = WikiFetchResult::new();

        // Step 1: Fetch content from multiple sources
        let multi_fetcher = MultiSourceFetcher::new(self.multi_source_config.clone());
        let fetch_result = multi_fetcher.fetch_all_sources(&ctx).await
            .context("Failed to fetch content from sources")?;

        info!(
            "Fetched {} content sections totaling {} bytes",
            fetch_result.content_sections.len(),
            fetch_result.total_size
        );

        // Add warnings for failed sources
        for failed_source in &fetch_result.failed_sources {
            result.add_warning(format!(
                "Failed to fetch from {}: {}",
                failed_source.source_name,
                failed_source.error
            ));
        }

        // Step 2: Parse URLs from all content sections
        let parser = WikiMarkdownParser::new()
            .include_redirects(true)
            .include_internal_links(false); // Skip internal wiki links

        let mut all_extracted_links = Vec::new();

        for section in &fetch_result.content_sections {
            info!("Parsing {} bytes from {}", section.size, section.category);
            
            match parser.parse_links(&section.content) {
                Ok(mut links) => {
                    // Add source category to all links
                    for link in &mut links {
                        if link.category.is_empty() || link.category == "General" {
                            link.category = section.category.clone();
                        }
                    }
                    
                    result.urls_parsed += links.len();
                    all_extracted_links.extend(links);
                }
                Err(e) => {
                    error!("Failed to parse content from {}: {}", section.category, e);
                    result.add_warning(format!(
                        "Failed to parse {}: {}",
                        section.category,
                        e
                    ));
                }
            }
        }

        info!("Successfully parsed {} total URLs from all sources", all_extracted_links.len());

        // Step 3: Store URLs to database
        if !all_extracted_links.is_empty() {
            let db_manager = WikiDatabaseManager::new(&self.config);
            
            match db_manager.store_links(ctx, all_extracted_links).await {
                Ok(stored_count) => {
                    result.urls_stored = stored_count;
                    info!("Successfully stored {} URLs to database", stored_count);
                }
                Err(e) => {
                    error!("Failed to store URLs to database: {}", e);
                    result.add_warning(format!("Database storage failed: {}", e));
                }
            }
        }

        // Finalize result
        result.duration = start_time.elapsed();
        
        info!(
            "Enhanced wiki fetch completed in {:?}: {} URLs parsed, {} URLs stored",
            result.duration,
            result.urls_parsed,
            result.urls_stored
        );

        Ok(result)
    }

    /// Get configuration summary for debugging
    pub fn get_config_summary(&self) -> String {
        format!(
            "WikiFetcher Config: API timeout={}s, max_retries={}, batch_size={}, sources={}",
            self.config.timeout_seconds,
            self.config.max_retries,
            self.config.batch_size,
            self.multi_source_config.sources.len()
        )
    }
}

impl Default for WikiFetcher {
    fn default() -> Self {
        Self::new()
    }
}

/// Convenience function to fetch wiki URLs with default configuration
/// This replaces the old `fetch_wiki_urls` function with enhanced functionality
pub async fn fetch_wiki_urls(ctx: Arc<Context>) -> Result<WikiFetchResult> {
    let fetcher = WikiFetcher::new();
    fetcher.fetch_and_store_wiki_urls(ctx).await
}

/// Create a fetcher optimized for memory efficiency (smaller files only)
pub fn create_memory_efficient_fetcher() -> WikiFetcher {
    let mut config = WikiFetcherConfig::default();
    config.max_response_size = 5 * 1024 * 1024; // 5MB limit
    config.batch_size = 500; // Smaller batches
    
    let mut multi_config = MultiSourceConfig::default();
    multi_config.base_config = config.clone();
    multi_config.max_concurrent = 3; // Fewer concurrent requests
    
    // Remove single-page source to avoid large downloads
    multi_config.sources.retain(|source| {
        !matches!(source, multi_source::WikiSource::SinglePage { .. })
    });
    
    WikiFetcher::with_full_config(config, multi_config)
}

/// Create a fetcher optimized for speed (more concurrent operations)
pub fn create_high_performance_fetcher() -> WikiFetcher {
    let mut config = WikiFetcherConfig::default();
    config.timeout_seconds = 60; // Longer timeout for stability
    config.max_retries = 5; // More retries
    config.batch_size = 2000; // Larger batches
    
    let mut multi_config = MultiSourceConfig::default();
    multi_config.base_config = config.clone();
    multi_config.max_concurrent = 10; // More concurrent requests
    
    WikiFetcher::with_full_config(config, multi_config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wiki_fetcher_new() {
        let fetcher = WikiFetcher::new();
        assert_eq!(fetcher.config.timeout_seconds, 30);
        assert_eq!(fetcher.config.max_retries, 3);
    }

    #[test]
    fn test_memory_efficient_fetcher() {
        let fetcher = create_memory_efficient_fetcher();
        assert_eq!(fetcher.config.max_response_size, 5 * 1024 * 1024);
        assert_eq!(fetcher.config.batch_size, 500);
        assert_eq!(fetcher.multi_source_config.max_concurrent, 3);
    }

    #[test]
    fn test_high_performance_fetcher() {
        let fetcher = create_high_performance_fetcher();
        assert_eq!(fetcher.config.timeout_seconds, 60);
        assert_eq!(fetcher.config.batch_size, 2000);
        assert_eq!(fetcher.multi_source_config.max_concurrent, 10);
    }

    #[test]
    fn test_config_summary() {
        let fetcher = WikiFetcher::new();
        let summary = fetcher.get_config_summary();
        assert!(summary.contains("timeout=30s"));
        assert!(summary.contains("max_retries=3"));
    }
}