use anyhow::{Result, anyhow};
/// RSS feed fetching and parsing functionality.
///
/// This module handles fetching RSS feeds from URLs, parsing them,
/// and converting entries to our internal format.
use chrono::Utc;
use feed_rs::parser;
use regex;
use std::time::Duration;
use tracing::info;
use uuid::Uuid;

use crate::core::rss::{RssConfig, RssFeed, RssFeedEntry};

pub struct RssFetcher {
    client: reqwest::Client,
}

impl RssFetcher {
    pub fn new(config: &RssConfig) -> Self {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(config.fetcher.http_timeout_seconds))
            .user_agent(&config.fetcher.user_agent)
            .build()
            .expect("Failed to create HTTP client");

        Self { client }
    }

    /// Fetch and parse an RSS feed from a URL
    pub async fn fetch_feed(&self, feed: &RssFeed) -> Result<Vec<RssFeedEntry>> {
        info!("Fetching RSS feed: {} ({})", feed.name, feed.url);

        // Fetch the RSS content
        let response = self.client.get(&feed.url).send().await?;

        if !response.status().is_success() {
            return Err(anyhow!(
                "HTTP error {}: {}",
                response.status(),
                response.status().canonical_reason().unwrap_or("Unknown")
            ));
        }

        let content = response.text().await?;

        // Parse the RSS/Atom feed
        let parsed_feed = parser::parse(content.as_bytes())
            .map_err(|e| anyhow!("Failed to parse RSS feed: {}", e))?;

        info!(
            "Parsed feed '{}' with {} entries",
            parsed_feed
                .title
                .map(|t| t.content)
                .unwrap_or_else(|| "Unknown".to_string()),
            parsed_feed.entries.len()
        );

        // Convert entries to our internal format
        let mut entries = Vec::new();
        for entry in parsed_feed.entries {
            let feed_entry = self.convert_entry_to_internal(feed.id, entry)?;
            entries.push(feed_entry);
        }

        // Sort entries by publication date (newest first)
        entries.sort_by(|a, b| match (a.published_at, b.published_at) {
            (Some(a_date), Some(b_date)) => b_date.cmp(&a_date),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => std::cmp::Ordering::Equal,
        });

        Ok(entries)
    }

    /// Convert a feed_rs Entry to our internal RssFeedEntry format
    fn convert_entry_to_internal(
        &self,
        feed_id: Uuid,
        entry: feed_rs::model::Entry,
    ) -> Result<RssFeedEntry> {
        // Use the entry's id, or fallback to link if no id is available
        let entry_id = if !entry.id.is_empty() {
            entry.id.clone()
        } else if let Some(link) = entry.links.first() {
            link.href.clone()
        } else {
            // Fallback: use title + published date as unique identifier
            let published_str = entry
                .published
                .map(|d| d.to_rfc3339())
                .unwrap_or_else(|| Utc::now().to_rfc3339());
            format!(
                "{}_{}",
                entry
                    .title
                    .as_ref()
                    .map(|t| &t.content)
                    .unwrap_or(&"untitled".to_string()),
                published_str
            )
        };

        let title = entry
            .title
            .map(|t| t.content)
            .unwrap_or_else(|| "Untitled".to_string());

        let link = entry.links.first().map(|l| l.href.clone());

        let description = entry
            .summary
            .as_ref()
            .map(|s| strip_html_tags(&s.content))
            .or_else(|| {
                entry.content.as_ref().map(|c| {
                    // If content is available, try to extract text from it
                    match &c.body {
                        Some(body) => strip_html_tags(body),
                        None => String::new(),
                    }
                })
            })
            .filter(|s| !s.trim().is_empty());

        // Extract image URL from description or content before stripping HTML
        let image_url = entry
            .summary
            .as_ref()
            .and_then(|s| extract_first_image_url(&s.content))
            .or_else(|| {
                entry.content.as_ref().and_then(|c| {
                    c.body
                        .as_ref()
                        .and_then(|body| extract_first_image_url(body))
                })
            });

        let published_at = entry.published;

        Ok(RssFeedEntry {
            id: Uuid::new_v4(),
            feed_id,
            entry_id,
            title,
            link,
            description,
            image_url,
            published_at,
            created_at: Utc::now(),
            message_id: None,
        })
    }

    /// Validate that a URL is a valid RSS/Atom feed
    pub async fn validate_feed_url(&self, url: &str) -> Result<String> {
        info!("Validating RSS feed URL: {}", url);

        let response = self.client.get(url).send().await?;

        if !response.status().is_success() {
            return Err(anyhow!(
                "HTTP error {}: {}",
                response.status(),
                response.status().canonical_reason().unwrap_or("Unknown")
            ));
        }

        let content = response.text().await?;

        // Try to parse the feed to validate it's valid RSS/Atom
        let parsed_feed = parser::parse(content.as_bytes())
            .map_err(|e| anyhow!("Invalid RSS/Atom feed: {}", e))?;

        // Return the feed title if available, otherwise use a default
        let feed_title = parsed_feed
            .title
            .map(|t| t.content)
            .filter(|t| !t.trim().is_empty())
            .unwrap_or_else(|| "RSS Feed".to_string());

        Ok(feed_title)
    }
}

/// HTML entity decoder - converts HTML entities to their characters
/// Handles both named entities (&lt;, &gt;) and numeric entities (&#32;, &#39;)
pub fn decode_html_entities(html: &str) -> String {
    let mut result = html.to_string();

    // Handle numeric entities first (&#32; -> space, etc.)
    let numeric_entity_regex = regex::Regex::new(r"&#(\d+);").unwrap();
    result = numeric_entity_regex
        .replace_all(&result, |caps: &regex::Captures| {
            if let Some(num_match) = caps.get(1) {
                if let Ok(code) = num_match.as_str().parse::<u32>() {
                    if let Some(ch) = char::from_u32(code) {
                        return ch.to_string();
                    }
                }
            }
            caps.get(0).unwrap().as_str().to_string() // Return original if conversion fails
        })
        .to_string();

    // Handle named entities
    result = result
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&nbsp;", " ");

    result
}

/// HTML tag stripper - removes HTML tags from text after decoding entities
/// This handles both regular tags and HTML entities
pub fn strip_html_tags(html: &str) -> String {
    // First decode HTML entities
    let decoded = decode_html_entities(html);

    let mut result = String::new();
    let mut in_tag = false;
    let mut chars = decoded.chars().peekable();

    while let Some(ch) = chars.next() {
        match ch {
            '<' => {
                in_tag = true;
            }
            '>' => {
                in_tag = false;
            }
            _ if !in_tag => {
                result.push(ch);
            }
            _ => {
                // Skip characters inside tags
            }
        }
    }

    // Clean up extra whitespace
    result.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Extract the first image URL from HTML content
/// Looks for <img src="..."> tags and returns the first valid src attribute
/// Handles both regular HTML and HTML entities
fn extract_first_image_url(html: &str) -> Option<String> {
    // First decode HTML entities to handle encoded content
    let decoded = decode_html_entities(html);

    // Simple regex to find img tags with src attributes
    // This handles basic cases: <img src="url">, <img src='url'>, etc.
    let img_pattern = regex::Regex::new(r#"<img[^>]+src\s*=\s*["']([^"']+)["'][^>]*>"#).ok()?;

    if let Some(captures) = img_pattern.captures(&decoded) {
        if let Some(src_match) = captures.get(1) {
            let url = src_match.as_str().to_string();
            // Basic validation - ensure it looks like a URL
            if url.starts_with("http://") || url.starts_with("https://") || url.starts_with("//") {
                return Some(url);
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_html_entity_decoding() {
        let html_with_entities = "&lt;img src=\"https://example.com/image.png\" /&gt;";
        let decoded = decode_html_entities(html_with_entities);
        assert_eq!(decoded, "<img src=\"https://example.com/image.png\" />");
    }

    #[test]
    fn test_numeric_html_entities() {
        // Test Reddit-style numeric entities
        let reddit_content = "&#32; submitted by &#32; /u/unitedfan6191 [link] &#32; [comments]";
        let decoded = decode_html_entities(reddit_content);
        assert_eq!(
            decoded,
            "  submitted by   /u/unitedfan6191 [link]   [comments]"
        );

        // Test common numeric entities
        let mixed_numeric = "Hello&#32;world&#39;s&#32;best&#32;content!";
        let decoded_mixed = decode_html_entities(mixed_numeric);
        assert_eq!(decoded_mixed, "Hello world's best content!");

        // Test that &#32; becomes space
        let spaces = "word1&#32;word2&#32;word3";
        let decoded_spaces = decode_html_entities(spaces);
        assert_eq!(decoded_spaces, "word1 word2 word3");
    }

    #[test]
    fn test_mixed_entity_types() {
        // Test both named and numeric entities together
        let mixed = "&lt;p&gt;Hello&#32;world&#39;s&nbsp;&amp;&nbsp;best&lt;/p&gt;";
        let decoded = decode_html_entities(mixed);
        assert_eq!(decoded, "<p>Hello world's & best</p>");
    }

    #[test]
    fn test_html_tag_stripping() {
        let html_content = "<img src=\"https://imgs.xkcd.com/comics/canon.png\" title=\"Achilles was a mighty warrior, but his Achilles' heel was his heel.\" alt=\"Achilles was a mighty warrior, but his Achilles' heel was his heel.\" />";
        let stripped = strip_html_tags(html_content);

        // Should not contain any HTML tags
        assert!(!stripped.contains("<img"));
        assert!(!stripped.contains("src="));
        assert!(!stripped.contains("title="));
        assert!(!stripped.contains("alt="));
        assert!(!stripped.contains("/>"));

        // Should be empty since the img tag has no text content
        assert!(stripped.trim().is_empty());
    }

    #[test]
    fn test_xkcd_style_content_stripping() {
        // This simulates the exact content from xkcd RSS feed
        let xkcd_content = "&lt;img src=\"https://imgs.xkcd.com/comics/canon.png\" title=\"Achilles was a mighty warrior, but his Achilles' heel was his heel.\" alt=\"Achilles was a mighty warrior, but his Achilles' heel was his heel.\" /&gt;";
        let stripped = strip_html_tags(xkcd_content);

        // After stripping, should not contain any HTML tags or attributes
        assert!(!stripped.contains("<img"));
        assert!(!stripped.contains("src="));
        assert!(!stripped.contains("title="));
        assert!(!stripped.contains("alt="));
        assert!(!stripped.contains("/>"));
        assert!(!stripped.contains("&lt;"));
        assert!(!stripped.contains("&gt;"));

        // For xkcd img-only content, result should be empty
        assert!(stripped.trim().is_empty());
    }

    #[test]
    fn test_mixed_content_stripping() {
        let mixed_content = "Check out this comic: &lt;img src=\"https://example.com/comic.png\" alt=\"Funny comic\" /&gt; It's really funny!";
        let stripped = strip_html_tags(mixed_content);

        // Should contain the text but not the HTML
        assert!(stripped.contains("Check out this comic:"));
        assert!(stripped.contains("It's really funny!"));
        assert!(!stripped.contains("<img"));
        assert!(!stripped.contains("src="));
        assert!(!stripped.contains("&lt;"));
        assert!(!stripped.contains("&gt;"));
    }

    #[test]
    fn test_reddit_style_content_processing() {
        // This simulates Reddit RSS content with numeric entities
        let reddit_content =
            "Great question!&#32;submitted by&#32;/u/unitedfan6191 [link]&#32;[comments]";
        let stripped = strip_html_tags(reddit_content);

        // After processing, should have proper spaces and no entities
        assert_eq!(
            stripped,
            "Great question! submitted by /u/unitedfan6191 [link] [comments]"
        );
        assert!(!stripped.contains("&#32;"));
        assert!(stripped.contains(" submitted by "));
        assert!(stripped.contains(" [link] "));
    }
}
