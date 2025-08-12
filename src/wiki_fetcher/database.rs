//! Database operations for storing wiki data with enhanced metadata

use std::sync::Arc;
use anyhow::Result;
use tracing::{debug, info, warn, instrument};
use crate::context::Context;
use crate::db_operations::DbEntry;
use super::config::WikiFetcherConfig;
use super::parser::{ExtractedLink, LinkType};

/// Database manager for wiki data operations
pub struct WikiDatabaseManager<'a> {
    config: &'a WikiFetcherConfig,
}

impl<'a> WikiDatabaseManager<'a> {
    /// Create a new database manager
    pub fn new(config: &'a WikiFetcherConfig) -> Self {
        Self { config }
    }

    /// Store links to database in batches with enhanced error handling
    #[instrument(skip(self, ctx, links), fields(link_count = links.len()))]
    pub async fn store_links(&self, ctx: Arc<Context>, links: Vec<ExtractedLink>) -> Result<usize> {
        if links.is_empty() {
            debug!("No links to store");
            return Ok(0);
        }

        info!("Storing {} links to database in batches of {}", links.len(), self.config.batch_size);
        
        let mut total_stored = 0;
        let mut failed_count = 0;
        
        // Process in batches to avoid overwhelming the database
        for (batch_num, chunk) in links.chunks(self.config.batch_size).enumerate() {
            debug!("Processing batch {} with {} links", batch_num + 1, chunk.len());
            
            match self.store_batch(ctx.clone(), chunk).await {
                Ok(stored) => {
                    total_stored += stored;
                    debug!("Successfully stored {} links in batch {}", stored, batch_num + 1);
                }
                Err(e) => {
                    warn!("Failed to store batch {}: {}", batch_num + 1, e);
                    failed_count += chunk.len();
                }
            }
        }

        if failed_count > 0 {
            warn!("{} links failed to store", failed_count);
        }

        info!("Database storage completed: {} links stored, {} failed", total_stored, failed_count);
        Ok(total_stored)
    }

    /// Store a single batch of links
    async fn store_batch(&self, ctx: Arc<Context>, links: &[ExtractedLink]) -> Result<usize> {
        // Convert links to database entries
        let db_entries: Vec<DbEntry> = links.iter()
            .map(|link| self.create_enhanced_db_entry(link))
            .collect();

        // Use existing database function
        crate::db_operations::insert_wiki_urls(ctx, db_entries).await?;
        
        Ok(links.len())
    }

    /// Create an enhanced database entry with metadata
    fn create_enhanced_db_entry(&self, link: &ExtractedLink) -> DbEntry {
        // Create a rich name that includes category and description
        let name = self.build_enhanced_name(link);
        
        DbEntry::new()
            .with_url(link.url.clone())
            .with_name(name)
    }

    /// Build an enhanced name that includes category context and description
    fn build_enhanced_name(&self, link: &ExtractedLink) -> String {
        let mut parts = Vec::new();
        
        // Add priority indicator for starred items
        if matches!(link.link_type, super::parser::LinkType::Starred) {
            parts.push("⭐".to_string());
        }
        
        // Add category context if meaningful
        if !link.category.is_empty() && link.category != "General" {
            parts.push(format!("[{}]", link.category));
        }
        
        // Add subcategory if present
        if let Some(ref subcategory) = link.subcategory {
            if !subcategory.is_empty() {
                parts.push(format!("[{}]", subcategory));
            }
        }
        
        // Add the link text
        parts.push(link.text.clone());
        
        // Add description if present and meaningful
        if !link.description.is_empty() && link.description.len() > 3 {
            parts.push(format!("- {}", link.description));
        }
        
        parts.join(" ")
    }
}

/// Statistics about database operations
#[derive(Debug, Default)]
pub struct DatabaseStats {
    /// Total number of links processed
    pub total_links: usize,
    /// Number of links successfully stored
    pub stored: usize,
    /// Number of links that failed to store
    pub failed: usize,
    /// Number of duplicate links skipped
    pub duplicates_skipped: usize,
}

impl DatabaseStats {
    /// Calculate success rate as a percentage
    pub fn success_rate(&self) -> f64 {
        if self.total_links == 0 {
            0.0
        } else {
            (self.stored as f64 / self.total_links as f64) * 100.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wiki_fetcher::parser::{ExtractedLink, LinkType};

    fn create_test_link() -> ExtractedLink {
        ExtractedLink {
            url: "https://example.com".to_string(),
            text: "Example Site".to_string(),
            description: "A test website".to_string(),
            link_type: LinkType::Starred,
            category: "Tools".to_string(),
            subcategory: Some("Web Tools".to_string()),
            priority: 100,
        }
    }

    #[test]
    fn test_build_enhanced_name() {
        let config = WikiFetcherConfig::default();
        let manager = WikiDatabaseManager::new(&config);
        let link = create_test_link();
        
        let name = manager.build_enhanced_name(&link);
        assert!(name.contains("⭐"));
        assert!(name.contains("[Tools]"));
        assert!(name.contains("[Web Tools]"));
        assert!(name.contains("Example Site"));
        assert!(name.contains("- A test website"));
    }

    #[test]
    fn test_database_stats() {
        let mut stats = DatabaseStats::default();
        stats.total_links = 100;
        stats.stored = 95;
        stats.failed = 5;
        
        assert_eq!(stats.success_rate(), 95.0);
    }
}