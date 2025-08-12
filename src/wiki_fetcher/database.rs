//! Database operations for storing wiki data

use std::sync::Arc;
use anyhow::Result;
use tracing::{debug, info, warn, instrument};
use crate::context::Context;
use crate::db_operations::DbEntry;
use super::config::WikiFetcherConfig;

/// Simple database manager for wiki data operations
pub struct WikiDatabaseManager<'a> {
    config: &'a WikiFetcherConfig,
}

impl<'a> WikiDatabaseManager<'a> {
    /// Create a new database manager
    pub fn new(config: &'a WikiFetcherConfig) -> Self {
        Self { config }
    }

    /// Store links to database in batches with error handling
    #[instrument(skip(self, ctx, links), fields(link_count = links.len()))]
    pub async fn store_links(&self, ctx: Arc<Context>, links: Vec<DbEntry>) -> Result<usize> {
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
            
            match self.store_batch(ctx.clone(), chunk.to_vec()).await {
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
    async fn store_batch(&self, ctx: Arc<Context>, links: Vec<DbEntry>) -> Result<usize> {
        // Use existing database function
        crate::db_operations::insert_wiki_urls(ctx, links.clone()).await?;
        
        Ok(links.len())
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

    #[test]
    fn test_database_stats() {
        let mut stats = DatabaseStats::default();
        stats.total_links = 100;
        stats.stored = 95;
        stats.failed = 5;
        
        assert_eq!(stats.success_rate(), 95.0);
    }
}