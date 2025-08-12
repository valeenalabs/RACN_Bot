//! Configuration types for the wiki fetcher module

/// Configuration for the wiki fetcher
#[derive(Debug, Clone)]
pub struct WikiFetcherConfig {
    /// Base URL for the FMHY API
    pub api_url: String,
    /// HTTP request timeout in seconds
    pub timeout_seconds: u64,
    /// Maximum number of retry attempts
    pub max_retries: u32,
    /// Maximum response size in bytes (to prevent memory exhaustion)
    pub max_response_size: usize,
    /// Batch size for database insertions
    pub batch_size: usize,
}

impl Default for WikiFetcherConfig {
    fn default() -> Self {
        Self {
            api_url: "https://api.fmhy.net/single-page".to_string(),
            timeout_seconds: 30,
            max_retries: 3,
            max_response_size: 50 * 1024 * 1024, // 50MB limit
            batch_size: 1000, // Insert URLs in batches of 1000
        }
    }
}

/// Result of a wiki fetch operation
#[derive(Debug)]
pub struct WikiFetchResult {
    /// Number of URLs successfully parsed
    pub urls_parsed: usize,
    /// Number of URLs successfully stored to database
    pub urls_stored: usize,
    /// Number of URLs that were skipped (invalid, duplicates, etc.)
    pub urls_skipped: usize,
    /// Any non-fatal warnings that occurred
    pub warnings: Vec<String>,
    /// Time taken to complete the operation
    pub duration: std::time::Duration,
}

impl WikiFetchResult {
    /// Create a new empty result
    pub fn new() -> Self {
        Self {
            urls_parsed: 0,
            urls_stored: 0,
            urls_skipped: 0,
            warnings: Vec::new(),
            duration: std::time::Duration::default(),
        }
    }
    
    /// Add a warning message
    pub fn add_warning(&mut self, message: String) {
        self.warnings.push(message);
    }
}