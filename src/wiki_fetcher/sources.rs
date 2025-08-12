//! Multi-source wiki fetcher that can handle individual files from GitHub

use std::collections::HashMap;
use anyhow::{Result, Context as AnyhowContext};
use serde::{Deserialize, Serialize};
use tracing::{info, debug, warn, instrument};
use super::config::WikiFetcherConfig;

/// GitHub API endpoint for the FMHY docs directory
const GITHUB_API_BASE: &str = "https://api.github.com/repos/fmhy/edit/contents/docs";

/// Represents a file or directory in the GitHub repository
#[derive(Debug, Deserialize, Clone)]
pub struct GitHubContent {
    pub name: String,
    pub path: String,
    #[serde(rename = "type")]
    pub content_type: String,
    pub download_url: Option<String>,
    pub size: Option<u64>,
}

/// Represents a wiki page with its metadata
#[derive(Debug, Clone)]
pub struct WikiPage {
    /// File name (e.g., "adblocking.md")
    pub name: String,
    /// Full path in the repository
    pub path: String,
    /// Category based on directory structure
    pub category: String,
    /// Download URL for the raw content
    pub download_url: String,
    /// File size in bytes
    pub size: u64,
    /// Priority for processing order
    pub priority: u32,
}

/// Source configuration for fetching wiki content
#[derive(Debug, Clone)]
pub enum WikiSource {
    /// Single-page API (large file, memory intensive)
    SinglePage {
        url: String,
    },
    /// Individual GitHub files (smaller, more efficient)
    GitHub {
        base_url: String,
        /// Optional list of specific files to fetch
        file_filter: Option<Vec<String>>,
        /// Maximum file size to process (in bytes)
        max_file_size: u64,
    },
}

impl Default for WikiSource {
    fn default() -> Self {
        WikiSource::GitHub {
            base_url: GITHUB_API_BASE.to_string(),
            file_filter: None,
            max_file_size: 5 * 1024 * 1024, // 5MB per file
        }
    }
}

/// Manager for fetching content from multiple sources
pub struct MultiSourceFetcher {
    sources: Vec<WikiSource>,
    http_client: reqwest::Client,
}

impl MultiSourceFetcher {
    /// Create a new multi-source fetcher
    pub fn new() -> Self {
        Self {
            sources: vec![WikiSource::default()],
            http_client: reqwest::Client::builder()
                .user_agent("FMHY-Discord-Bot/1.0")
                .timeout(std::time::Duration::from_secs(30))
                .build()
                .expect("Failed to create HTTP client"),
        }
    }

    /// Add a source to the fetcher
    pub fn add_source(mut self, source: WikiSource) -> Self {
        self.sources.push(source);
        self
    }

    /// Discover all available wiki pages from GitHub
    #[instrument(skip(self))]
    pub async fn discover_wiki_pages(&self) -> Result<Vec<WikiPage>> {
        info!("Discovering wiki pages from GitHub");
        
        let mut all_pages = Vec::new();
        
        for source in &self.sources {
            match source {
                WikiSource::GitHub { base_url, file_filter, max_file_size } => {
                    let pages = self.discover_github_pages(base_url, file_filter, *max_file_size).await?;
                    all_pages.extend(pages);
                }
                WikiSource::SinglePage { .. } => {
                    // Single page doesn't need discovery
                    continue;
                }
            }
        }
        
        // Sort by priority and size (smaller files first for testing)
        all_pages.sort_by(|a, b| {
            b.priority.cmp(&a.priority)
                .then(a.size.cmp(&b.size))
        });
        
        info!("Discovered {} wiki pages", all_pages.len());
        Ok(all_pages)
    }

    /// Discover pages from GitHub API
    async fn discover_github_pages(
        &self,
        base_url: &str,
        file_filter: &Option<Vec<String>>,
        max_file_size: u64,
    ) -> Result<Vec<WikiPage>> {
        debug!("Fetching GitHub directory listing from: {}", base_url);
        
        let response = self.http_client
            .get(base_url)
            .header("Accept", "application/vnd.github.v3+json")
            .send()
            .await
            .context("Failed to fetch GitHub directory")?;
        
        if !response.status().is_success() {
            anyhow::bail!("GitHub API request failed with status: {}", response.status());
        }
        
        let contents: Vec<GitHubContent> = response
            .json()
            .await
            .context("Failed to parse GitHub API response")?;
        
        let mut pages = Vec::new();
        
        for item in contents {
            // Process markdown files only
            if item.content_type == "file" && item.name.ends_with(".md") {
                if let Some(page) = self.process_github_file(item, file_filter, max_file_size) {
                    pages.push(page);
                }
            }
            // Recursively process directories
            else if item.content_type == "dir" {
                let subdir_url = format!("{}/{}", base_url, item.name);
                match self.discover_github_pages(&subdir_url, file_filter, max_file_size).await {
                    Ok(subpages) => pages.extend(subpages),
                    Err(e) => warn!("Failed to process subdirectory {}: {}", item.name, e),
                }
            }
        }
        
        Ok(pages)
    }

    /// Process a single GitHub file entry
    fn process_github_file(
        &self,
        item: GitHubContent,
        file_filter: &Option<Vec<String>>,
        max_file_size: u64,
    ) -> Option<WikiPage> {
        // Check file filter if specified
        if let Some(filter) = file_filter {
            if !filter.iter().any(|f| item.name.contains(f)) {
                debug!("Skipping filtered file: {}", item.name);
                return None;
            }
        }
        
        // Check file size
        let size = item.size.unwrap_or(0);
        if size > max_file_size {
            warn!("Skipping large file: {} ({} bytes)", item.name, size);
            return None;
        }
        
        let download_url = item.download_url?;
        
        // Extract category from path
        let category = self.extract_category_from_path(&item.path);
        
        // Determine priority based on file name and category
        let priority = self.calculate_file_priority(&item.name, &category);
        
        Some(WikiPage {
            name: item.name,
            path: item.path,
            category,
            download_url,
            size,
            priority,
        })
    }

    /// Extract category from file path
    fn extract_category_from_path(&self, path: &str) -> String {
        // Extract directory structure: docs/category/file.md -> category
        let parts: Vec<&str> = path.split('/').collect();
        if parts.len() > 2 {
            parts[parts.len() - 2].to_string()
        } else {
            "general".to_string()
        }
    }

    /// Calculate priority for a file based on its name and category
    fn calculate_file_priority(&self, name: &str, category: &str) -> u32 {
        let mut priority = 10;
        
        // Higher priority for important categories
        match category.to_lowercase().as_str() {
            "adblocking" | "privacy" | "security" => priority += 50,
            "software" | "games" | "android" => priority += 30,
            "streaming" | "torrenting" => priority += 20,
            _ => {}
        }
        
        // Higher priority for index/main files
        if name.contains("index") || name.contains("readme") {
            priority += 25;
        }
        
        // Lower priority for very specific files
        if name.contains("non-eng") || name.contains("nsfw") {
            priority = priority.saturating_sub(20);
        }
        
        priority
    }

    /// Fetch content for a specific wiki page
    #[instrument(skip(self), fields(page_name = %page.name, page_size = page.size))]
    pub async fn fetch_page_content(&self, page: &WikiPage) -> Result<String> {
        debug!("Fetching content for page: {}", page.name);
        
        let response = self.http_client
            .get(&page.download_url)
            .send()
            .await
            .with_context(|| format!("Failed to fetch page: {}", page.name))?;
        
        if !response.status().is_success() {
            anyhow::bail!("Failed to fetch page {} with status: {}", page.name, response.status());
        }
        
        let content = response
            .text()
            .await
            .with_context(|| format!("Failed to read content for page: {}", page.name))?;
        
        debug!("Successfully fetched {} bytes for page: {}", content.len(), page.name);
        Ok(content)
    }
}

impl Default for MultiSourceFetcher {
    fn default() -> Self {
        Self::new()
    }
}

/// Helper function to create a GitHub source with specific files
pub fn github_source_with_files(files: Vec<String>) -> WikiSource {
    WikiSource::GitHub {
        base_url: GITHUB_API_BASE.to_string(),
        file_filter: Some(files),
        max_file_size: 5 * 1024 * 1024,
    }
}

/// Helper function to create a GitHub source for specific categories
pub fn github_source_for_categories(categories: Vec<&str>) -> Vec<WikiSource> {
    categories.into_iter().map(|category| {
        WikiSource::GitHub {
            base_url: format!("{}/{}", GITHUB_API_BASE, category),
            file_filter: None,
            max_file_size: 5 * 1024 * 1024,
        }
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_category_from_path() {
        let fetcher = MultiSourceFetcher::new();
        
        assert_eq!(fetcher.extract_category_from_path("docs/adblocking/index.md"), "adblocking");
        assert_eq!(fetcher.extract_category_from_path("docs/software/windows.md"), "software");
        assert_eq!(fetcher.extract_category_from_path("docs/index.md"), "general");
    }

    #[test]
    fn test_calculate_file_priority() {
        let fetcher = MultiSourceFetcher::new();
        
        // High priority categories
        assert!(fetcher.calculate_file_priority("ublock.md", "adblocking") > 50);
        
        // Index files get bonus
        assert!(fetcher.calculate_file_priority("index.md", "general") > 
                fetcher.calculate_file_priority("other.md", "general"));
        
        // NSFW files get lower priority
        assert!(fetcher.calculate_file_priority("nsfw-stuff.md", "general") < 
                fetcher.calculate_file_priority("regular.md", "general"));
    }

    #[test]
    fn test_github_source_creation() {
        let files = vec!["adblocking.md".to_string(), "privacy.md".to_string()];
        let source = github_source_with_files(files.clone());
        
        if let WikiSource::GitHub { file_filter, .. } = source {
            assert_eq!(file_filter, Some(files));
        } else {
            panic!("Expected GitHub source");
        }
    }
}