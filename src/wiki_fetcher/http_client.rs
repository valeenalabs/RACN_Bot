//! HTTP client functionality for fetching content from the FMHY API

use std::sync::Arc;
use std::time::Duration;
use anyhow::{Result, bail};
use tracing::{debug, warn, instrument};
use crate::context::Context;
use crate::error::FmbyError;
use super::config::WikiFetcherConfig;

/// HTTP client for fetching wiki content
pub struct WikiHttpClient<'a> {
    config: &'a WikiFetcherConfig,
}

impl<'a> WikiHttpClient<'a> {
    /// Create a new HTTP client with the given configuration
    pub fn new(config: &'a WikiFetcherConfig) -> Self {
        Self { config }
    }

    /// Fetch content from the API with retry logic and proper error handling
    #[instrument(skip(self, ctx), fields(api_url = %self.config.api_url))]
    pub async fn fetch_content(&self, ctx: &Arc<Context>) -> Result<String> {
        let mut last_error = None;
        
        for attempt in 1..=self.config.max_retries {
            debug!("API fetch attempt {} of {}", attempt, self.config.max_retries);
            
            match self.make_single_request(ctx).await {
                Ok(content) => {
                    debug!("API request successful on attempt {}", attempt);
                    return Ok(content);
                }
                Err(e) => {
                    warn!("API request failed on attempt {}: {}", attempt, e);
                    last_error = Some(e);
                    
                    if attempt < self.config.max_retries {
                        let delay = self.calculate_backoff_delay(attempt);
                        debug!("Retrying in {:?}", delay);
                        tokio::time::sleep(delay).await;
                    }
                }
            }
        }
        
        Err(last_error.unwrap())
    }

    /// Make a single HTTP request with timeout and validation
    async fn make_single_request(&self, ctx: &Arc<Context>) -> Result<String> {
        let client = &ctx.rqc;
        
        debug!("Making HTTP request to: {}", self.config.api_url);
        
        let response = client
            .get(&self.config.api_url)
            .timeout(Duration::from_secs(self.config.timeout_seconds))
            .send()
            .await
            .map_err(|e| FmbyError::HttpRequest(e))?;
        
        self.validate_response_status(&response)?;
        self.validate_response_size(&response)?;
        
        let text = response
            .text()
            .await
            .map_err(|e| FmbyError::HttpRequest(e))?;
        
        self.validate_content_size(&text)?;
        
        debug!("Successfully fetched {} bytes of content", text.len());
        Ok(text)
    }

    /// Validate HTTP response status
    fn validate_response_status(&self, response: &reqwest::Response) -> Result<()> {
        if !response.status().is_success() {
            bail!(
                "API request failed with status {}: {}",
                response.status(),
                response.status().canonical_reason().unwrap_or("Unknown error")
            );
        }
        Ok(())
    }

    /// Validate response content length header
    fn validate_response_size(&self, response: &reqwest::Response) -> Result<()> {
        if let Some(content_length) = response.content_length() {
            if content_length > self.config.max_response_size as u64 {
                bail!(
                    "Response size ({} bytes) exceeds maximum allowed size ({} bytes)",
                    content_length,
                    self.config.max_response_size
                );
            }
        }
        Ok(())
    }

    /// Validate actual content size
    fn validate_content_size(&self, content: &str) -> Result<()> {
        if content.len() > self.config.max_response_size {
            bail!(
                "Response content size ({} bytes) exceeds maximum allowed size ({} bytes)",
                content.len(),
                self.config.max_response_size
            );
        }
        Ok(())
    }

    /// Calculate exponential backoff delay for retry attempts
    fn calculate_backoff_delay(&self, attempt: u32) -> Duration {
        // Exponential backoff: 1s, 2s, 4s, 8s, etc.
        let base_delay = Duration::from_secs(1);
        let multiplier = 2_u32.pow(attempt.saturating_sub(1));
        base_delay * multiplier
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_calculate_backoff_delay() {
        let config = WikiFetcherConfig::default();
        let client = WikiHttpClient::new(&config);
        
        assert_eq!(client.calculate_backoff_delay(1), Duration::from_secs(1));
        assert_eq!(client.calculate_backoff_delay(2), Duration::from_secs(2));
        assert_eq!(client.calculate_backoff_delay(3), Duration::from_secs(4));
        assert_eq!(client.calculate_backoff_delay(4), Duration::from_secs(8));
    }
    
    #[test]
    fn test_validate_content_size() {
        let mut config = WikiFetcherConfig::default();
        config.max_response_size = 100;
        let client = WikiHttpClient::new(&config);
        
        // Valid size
        assert!(client.validate_content_size("small content").is_ok());
        
        // Too large
        let large_content = "x".repeat(200);
        assert!(client.validate_content_size(&large_content).is_err());
    }
}