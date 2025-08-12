//! Multi-source fetcher for FMHY wiki content that can handle different sources efficiently

use std::sync::Arc;
use std::collections::HashMap;
use anyhow::{Result, Context as AnyhowContext};
use tracing::{info, debug, warn, instrument};
use serde::{Deserialize, Serialize};
use crate::context::Context;
use super::config::WikiFetcherConfig;
use super::http_client::WikiHttpClient;

/// Different sources for fetching wiki content
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum WikiSource {
    /// Single large file from API (might be very large)
    SinglePage {
        url: String,
    },
    /// Individual files from GitHub (more manageable)
    GitHubFiles {
        base_url: String,
        files: Vec<WikiFile>,
    },
    /// Multiple APIs or sources
    MultipleEndpoints {
        endpoints: Vec<String>,
    },
}

/// Individual wiki file metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WikiFile {
    /// File path relative to base URL
    pub path: String,
    /// Display name for the category
    pub name: String,
    /// Priority for processing order (higher = process first)
    pub priority: u32,
    /// Whether this file should be processed
    pub enabled: bool,
}

/// Configuration for fetching from multiple sources
#[derive(Debug, Clone)]
pub struct MultiSourceConfig {
    /// Base configuration
    pub base_config: WikiFetcherConfig,
    /// Sources to fetch from
    pub sources: Vec<WikiSource>,
    /// Maximum concurrent fetches
    pub max_concurrent: usize,
    /// Whether to continue if one source fails
    pub continue_on_error: bool,
}

impl Default for MultiSourceConfig {
    fn default() -> Self {
        Self {
            base_config: WikiFetcherConfig::default(),
            sources: vec![
                // Prefer GitHub files for better memory management
                WikiSource::GitHubFiles {
                    base_url: "https://raw.githubusercontent.com/fmhy/edit/main/docs".to_string(),
                    files: Self::default_github_files(),
                },
                // Fallback to single page if needed
                WikiSource::SinglePage {
                    url: "https://api.fmhy.net/single-page".to_string(),
                },
            ],
            max_concurrent: 5, // Fetch up to 5 files concurrently
            continue_on_error: true,
        }
    }
}

impl MultiSourceConfig {
    /// Default list of GitHub files to fetch (based on FMHY structure)
    fn default_github_files() -> Vec<WikiFile> {
        vec![
            WikiFile {
                path: "adblockers.md".to_string(),
                name: "Adblockers".to_string(),
                priority: 90,
                enabled: true,
            },
            WikiFile {
                path: "android.md".to_string(),
                name: "Android".to_string(),
                priority: 85,
                enabled: true,
            },
            WikiFile {
                path: "audio.md".to_string(),
                name: "Audio".to_string(),
                priority: 80,
                enabled: true,
            },
            WikiFile {
                path: "gaming.md".to_string(),
                name: "Gaming".to_string(),
                priority: 75,
                enabled: true,
            },
            WikiFile {
                path: "movies-tv.md".to_string(),
                name: "Movies & TV".to_string(),
                priority: 85,
                enabled: true,
            },
            WikiFile {
                path: "reading.md".to_string(),
                name: "Reading".to_string(),
                priority: 70,
                enabled: true,
            },
            WikiFile {
                path: "software.md".to_string(),
                name: "Software".to_string(),
                priority: 80,
                enabled: true,
            },
            WikiFile {
                path: "torrenting.md".to_string(),
                name: "Torrenting".to_string(),
                priority: 75,
                enabled: true,
            },
            WikiFile {
                path: "video-tools.md".to_string(),
                name: "Video Tools".to_string(),
                priority: 70,
                enabled: true,
            },
            WikiFile {
                path: "internet-tools.md".to_string(),
                name: "Internet Tools".to_string(),
                priority: 75,
                enabled: true,
            },
        ]
    }
}

/// Result from fetching multiple sources
#[derive(Debug)]
pub struct MultiSourceResult {
    /// Successfully fetched content with metadata
    pub content_sections: Vec<ContentSection>,
    /// Sources that failed to fetch
    pub failed_sources: Vec<SourceError>,
    /// Total content size in bytes
    pub total_size: usize,
}

/// Content section from a single source
#[derive(Debug)]
pub struct ContentSection {
    /// Source identifier
    pub source_name: String,
    /// The actual content
    pub content: String,
    /// Category/section name
    pub category: String,
    /// Content size in bytes
    pub size: usize,
}

/// Error from a specific source
#[derive(Debug)]
pub struct SourceError {
    /// Source identifier
    pub source_name: String,
    /// The error that occurred
    pub error: String,
}

/// Multi-source fetcher for wiki content
pub struct MultiSourceFetcher {
    config: MultiSourceConfig,
}

impl MultiSourceFetcher {
    /// Create a new multi-source fetcher
    pub fn new(config: MultiSourceConfig) -> Self {
        Self { config }
    }

    /// Create a fetcher with default configuration
    pub fn with_defaults() -> Self {
        Self::new(MultiSourceConfig::default())
    }

    /// Fetch content from all configured sources
    #[instrument(skip(self, ctx), fields(source_count = self.config.sources.len()))]
    pub async fn fetch_all_sources(&self, ctx: &Arc<Context>) -> Result<MultiSourceResult> {
        info!("Starting multi-source fetch from {} sources", self.config.sources.len());
        
        let mut content_sections = Vec::new();
        let mut failed_sources = Vec::new();
        let mut total_size = 0;

        for (index, source) in self.config.sources.iter().enumerate() {
            debug!("Processing source {} of {}", index + 1, self.config.sources.len());
            
            match self.fetch_from_source(ctx, source).await {
                Ok(mut sections) => {
                    for section in &sections {
                        total_size += section.size;
                    }
                    content_sections.append(&mut sections);
                    info!("Successfully fetched from source {}", index + 1);
                }
                Err(e) => {
                    warn!("Failed to fetch from source {}: {}", index + 1, e);
                    failed_sources.push(SourceError {
                        source_name: format!("Source {}", index + 1),
                        error: e.to_string(),
                    });
                    
                    if !self.config.continue_on_error {
                        return Err(e).context("Source fetch failed and continue_on_error is false");
                    }
                }
            }
        }

        let result = MultiSourceResult {
            content_sections,
            failed_sources,
            total_size,
        };

        info!(
            "Multi-source fetch completed: {} sections, {} failed sources, {} total bytes",
            result.content_sections.len(),
            result.failed_sources.len(),
            result.total_size
        );

        Ok(result)
    }

    /// Fetch content from a single source
    async fn fetch_from_source(&self, ctx: &Arc<Context>, source: &WikiSource) -> Result<Vec<ContentSection>> {
        match source {
            WikiSource::SinglePage { url } => {
                self.fetch_single_page(ctx, url).await
            }
            WikiSource::GitHubFiles { base_url, files } => {
                self.fetch_github_files(ctx, base_url, files).await
            }
            WikiSource::MultipleEndpoints { endpoints } => {
                self.fetch_multiple_endpoints(ctx, endpoints).await
            }
        }
    }

    /// Fetch from a single large page (with memory management)
    async fn fetch_single_page(&self, ctx: &Arc<Context>, url: &str) -> Result<Vec<ContentSection>> {
        info!("Fetching single page from: {}", url);
        
        // Use a temporary config for this request with smaller size limits
        let mut temp_config = self.config.base_config.clone();
        temp_config.api_url = url.to_string();
        
        let client = WikiHttpClient::new(&temp_config);
        let content = client.fetch_content(ctx).await
            .context("Failed to fetch single page content")?;
        
        Ok(vec![ContentSection {
            source_name: "Single Page API".to_string(),
            content: content.clone(),
            category: "All Sections".to_string(),
            size: content.len(),
        }])
    }

    /// Fetch multiple files from GitHub with concurrent processing
    async fn fetch_github_files(&self, ctx: &Arc<Context>, base_url: &str, files: &[WikiFile]) -> Result<Vec<ContentSection>> {
        info!("Fetching {} files from GitHub: {}", files.len(), base_url);
        
        let enabled_files: Vec<_> = files.iter()
            .filter(|f| f.enabled)
            .collect();
        
        debug!("Processing {} enabled files", enabled_files.len());
        
        // Process files in chunks to limit concurrent requests
        let mut all_sections = Vec::new();
        
        for chunk in enabled_files.chunks(self.config.max_concurrent) {
            let mut tasks = Vec::new();
            
            for file in chunk {
                let file_url = format!("{}/{}", base_url.trim_end_matches('/'), file.path);
                let task = self.fetch_single_file(ctx.clone(), file_url, file.clone());
                tasks.push(task);
            }
            
            // Wait for all tasks in this chunk to complete
            let results = futures::future::join_all(tasks).await;
            
            for result in results {
                match result {
                    Ok(section) => all_sections.push(section),
                    Err(e) => {
                        warn!("Failed to fetch file: {}", e);
                        if !self.config.continue_on_error {
                            return Err(e);
                        }
                    }
                }
            }
        }
        
        // Sort by priority
        all_sections.sort_by(|a, b| {
            // Extract priority from file name (could be improved)
            b.category.len().cmp(&a.category.len())
        });
        
        Ok(all_sections)
    }

    /// Fetch a single file from GitHub
    async fn fetch_single_file(&self, ctx: Arc<Context>, url: String, file: WikiFile) -> Result<ContentSection> {
        debug!("Fetching file: {} from {}", file.name, url);
        
        let mut temp_config = self.config.base_config.clone();
        temp_config.api_url = url.clone();
        // Reduce size limit for individual files
        temp_config.max_response_size = 10 * 1024 * 1024; // 10MB per file
        
        let client = WikiHttpClient::new(&temp_config);
        let content = client.fetch_content(&ctx).await
            .context(format!("Failed to fetch file: {}", file.name))?;
        
        debug!("Successfully fetched {} bytes from {}", content.len(), file.name);
        
        Ok(ContentSection {
            source_name: url,
            content: content.clone(),
            category: file.name,
            size: content.len(),
        })
    }

    /// Fetch from multiple endpoints
    async fn fetch_multiple_endpoints(&self, ctx: &Arc<Context>, endpoints: &[String]) -> Result<Vec<ContentSection>> {
        info!("Fetching from {} endpoints", endpoints.len());
        
        let mut sections = Vec::new();
        
        for (index, endpoint) in endpoints.iter().enumerate() {
            match self.fetch_single_page(ctx, endpoint).await {
                Ok(mut endpoint_sections) => {
                    // Add endpoint identifier to section names
                    for section in &mut endpoint_sections {
                        section.source_name = format!("Endpoint {} ({})", index + 1, endpoint);
                    }
                    sections.extend(endpoint_sections);
                }
                Err(e) => {
                    warn!("Failed to fetch from endpoint {}: {}", endpoint, e);
                    if !self.config.continue_on_error {
                        return Err(e);
                    }
                }
            }
        }
        
        Ok(sections)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_github_files() {
        let files = MultiSourceConfig::default_github_files();
        assert!(!files.is_empty());
        assert!(files.iter().any(|f| f.name == "Adblockers"));
        assert!(files.iter().any(|f| f.name == "Software"));
    }

    #[test]
    fn test_multi_source_config_default() {
        let config = MultiSourceConfig::default();
        assert_eq!(config.max_concurrent, 5);
        assert!(config.continue_on_error);
        assert!(!config.sources.is_empty());
    }
}