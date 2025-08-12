//! Markdown parser for extracting structured data from FMHY wiki content

use std::collections::HashMap;
use pulldown_cmark::{Event, Tag, TagEnd, HeadingLevel, CowStr};
use tracing::{debug, warn, instrument};
use anyhow::Result;
use regex::Regex;
use once_cell::sync::Lazy;
use crate::db_operations::DbEntry;
use crate::util::clean_url;

/// Regular expressions for parsing different link types
static LINK_TYPE_PATTERNS: Lazy<HashMap<&'static str, Regex>> = Lazy::new(|| {
    let mut patterns = HashMap::new();
    patterns.insert("starred", Regex::new(r"^⭐\s*\*\*(.+?)\*\*").unwrap());
    patterns.insert("redirect", Regex::new(r"^↪️\s*\*\*(.+?)\*\*").unwrap());
    patterns.insert("bullet", Regex::new(r"^\*\s*(.+)").unwrap());
    patterns
});

/// Type of link found in the wiki
#[derive(Debug, Clone, PartialEq)]
pub enum LinkType {
    /// Starred/featured links (⭐)
    Starred,
    /// Redirect links (↪️)
    Redirect,
    /// Regular bullet point links
    Bullet,
    /// Links in headings
    Header,
    /// Other types of links
    Other,
}

/// Extracted link with metadata
#[derive(Debug, Clone)]
pub struct ExtractedLink {
    /// The cleaned URL
    pub url: String,
    /// The link text
    pub text: String,
    /// Additional description found after the link
    pub description: String,
    /// Type of link based on formatting
    pub link_type: LinkType,
    /// Category this link belongs to (from headers)
    pub category: String,
    /// Subcategory if nested under a subcategory header
    pub subcategory: Option<String>,
    /// Priority score for ordering (starred = higher priority)
    pub priority: u32,
}

impl ExtractedLink {
    /// Convert to a database entry
    pub fn to_db_entry(&self) -> DbEntry {
        let name = if self.description.is_empty() {
            self.text.clone()
        } else {
            format!("{} - {}", self.text, self.description)
        };
        
        DbEntry::new()
            .with_url(self.url.clone())
            .with_name(name)
    }
}

/// Parser state for tracking context while parsing
#[derive(Debug)]
struct ParserState {
    /// Current category from H1/H2 headers
    current_category: String,
    /// Current subcategory from H3+ headers
    current_subcategory: Option<String>,
    /// Current line being processed
    current_line: String,
    /// Whether we're inside a link
    in_link: bool,
    /// Current link URL
    current_url: String,
    /// Current link text
    current_link_text: String,
    /// Whether we're in a heading
    in_heading: bool,
    /// Current heading level
    heading_level: Option<HeadingLevel>,
}

impl Default for ParserState {
    fn default() -> Self {
        Self {
            current_category: "General".to_string(),
            current_subcategory: None,
            current_line: String::new(),
            in_link: false,
            current_url: String::new(),
            current_link_text: String::new(),
            in_heading: false,
            heading_level: None,
        }
    }
}

/// Advanced markdown parser for FMHY wiki content
pub struct WikiMarkdownParser {
    /// Minimum URL length to consider valid
    min_url_length: usize,
    /// Whether to include redirect links (↪️)
    include_redirects: bool,
    /// Whether to include internal wiki links
    include_internal_links: bool,
}

impl Default for WikiMarkdownParser {
    fn default() -> Self {
        Self {
            min_url_length: 10,
            include_redirects: true,
            include_internal_links: false, // Usually we want external links only
        }
    }
}

impl WikiMarkdownParser {
    /// Create a new parser with custom settings
    pub fn new() -> Self {
        Self::default()
    }
    
    /// Set whether to include redirect links
    pub fn include_redirects(mut self, include: bool) -> Self {
        self.include_redirects = include;
        self
    }
    
    /// Set whether to include internal wiki links
    pub fn include_internal_links(mut self, include: bool) -> Self {
        self.include_internal_links = include;
        self
    }

    /// Parse markdown content and extract structured link data
    #[instrument(skip(self, content), fields(content_length = content.len()))]
    pub fn parse_links(&self, content: &str) -> Result<Vec<ExtractedLink>> {
        debug!("Starting advanced markdown parsing");
        
        let parser = pulldown_cmark::Parser::new(content);
        let mut state = ParserState::default();
        let mut extracted_links = Vec::new();
        
        for event in parser {
            match event {
                Event::Start(Tag::Heading { level, .. }) => {
                    state.in_heading = true;
                    state.heading_level = Some(level);
                }
                Event::End(TagEnd::Heading(level)) => {
                    state.in_heading = false;
                    self.update_category_from_heading(&mut state, level);
                    state.heading_level = None;
                }
                Event::Start(Tag::Link { dest_url, .. }) => {
                    state.in_link = true;
                    state.current_url = dest_url.to_string();
                    state.current_link_text.clear();
                }
                Event::End(TagEnd::Link) => {
                    if state.in_link {
                        state.in_link = false;
                        
                        if let Some(link) = self.process_extracted_link(&state) {
                            extracted_links.push(link);
                        }
                    }
                }
                Event::Text(text) => {
                    if state.in_link {
                        state.current_link_text.push_str(&text);
                    } else if state.in_heading {
                        // Update category/subcategory based on heading text
                        self.update_category_text(&mut state, &text);
                    } else {
                        // Track current line for context
                        state.current_line.push_str(&text);
                    }
                }
                Event::SoftBreak | Event::HardBreak => {
                    // Reset current line on line breaks
                    state.current_line.clear();
                }
                _ => {}
            }
        }
        
        // Sort by priority and category
        extracted_links.sort_by(|a, b| {
            b.priority.cmp(&a.priority)
                .then(a.category.cmp(&b.category))
                .then(a.text.cmp(&b.text))
        });
        
        debug!("Extracted {} structured links from markdown", extracted_links.len());
        Ok(extracted_links)
    }

    /// Process a single extracted link with context
    fn process_extracted_link(&self, state: &ParserState) -> Option<ExtractedLink> {
        let url = state.current_url.trim();
        let text = state.current_link_text.trim();
        
        // Skip empty or too short URLs
        if url.is_empty() || url.len() < self.min_url_length {
            return None;
        }
        
        // Skip internal wiki links unless enabled
        if !self.include_internal_links && self.is_internal_wiki_link(url) {
            debug!("Skipping internal wiki link: {}", url);
            return None;
        }
        
        // Clean the URL
        let cleaned_url = clean_url(url).to_string();
        
        // Validate URL format
        if !self.is_valid_url(&cleaned_url) {
            warn!("Skipping invalid URL: {}", cleaned_url);
            return None;
        }
        
        // Determine link type and priority
        let (link_type, priority) = self.determine_link_type(&state.current_line);
        
        // Skip redirect links if not enabled
        if !self.include_redirects && link_type == LinkType::Redirect {
            return None;
        }
        
        // Extract description from the line
        let description = self.extract_description(&state.current_line, text);
        
        Some(ExtractedLink {
            url: cleaned_url,
            text: text.to_string(),
            description,
            link_type,
            category: state.current_category.clone(),
            subcategory: state.current_subcategory.clone(),
            priority,
        })
    }

    /// Update category from heading level and reset subcategory if needed
    fn update_category_from_heading(&self, state: &mut ParserState, level: HeadingLevel) {
        match level {
            HeadingLevel::H1 | HeadingLevel::H2 => {
                // Major category change, reset subcategory
                state.current_subcategory = None;
            }
            HeadingLevel::H3 | HeadingLevel::H4 | HeadingLevel::H5 | HeadingLevel::H6 => {
                // Subcategory, keep main category
            }
        }
    }

    /// Update category/subcategory text from heading content
    fn update_category_text(&self, state: &mut ParserState, text: &CowStr) {
        let heading_text = self.clean_heading_text(text);
        
        if heading_text.is_empty() {
            return;
        }
        
        match state.heading_level {
            Some(HeadingLevel::H1) | Some(HeadingLevel::H2) => {
                state.current_category = heading_text;
                state.current_subcategory = None;
            }
            Some(HeadingLevel::H3) | Some(HeadingLevel::H4) | 
            Some(HeadingLevel::H5) | Some(HeadingLevel::H6) => {
                state.current_subcategory = Some(heading_text);
            }
            None => {}
        }
    }

    /// Clean heading text by removing markdown symbols
    fn clean_heading_text(&self, text: &str) -> String {
        text.trim()
            .trim_start_matches(['#', '►', '▷', '▪', '●', '○', '◦'])
            .trim()
            .to_string()
    }

    /// Determine link type and priority from the line context
    fn determine_link_type(&self, line: &str) -> (LinkType, u32) {
        if LINK_TYPE_PATTERNS["starred"].is_match(line) {
            (LinkType::Starred, 100)
        } else if LINK_TYPE_PATTERNS["redirect"].is_match(line) {
            (LinkType::Redirect, 50)
        } else if LINK_TYPE_PATTERNS["bullet"].is_match(line) {
            (LinkType::Bullet, 25)
        } else {
            (LinkType::Other, 10)
        }
    }

    /// Extract description text that comes after the link
    fn extract_description(&self, line: &str, link_text: &str) -> String {
        // Find the link text in the line and extract what comes after
        if let Some(pos) = line.find(link_text) {
            let after_link = &line[pos + link_text.len()..];
            
            // Look for description patterns like " - Description" or " / Description"
            let description = after_link
                .trim_start_matches(['*', '-', '/', '(', ')', '[', ']'])
                .trim()
                .to_string();
            
            if description.len() > 3 && description.len() < 200 {
                description
            } else {
                String::new()
            }
        } else {
            String::new()
        }
    }

    /// Check if URL is an internal wiki link
    fn is_internal_wiki_link(&self, url: &str) -> bool {
        url.contains("reddit.com/r/FREEMEDIAHECKYEAH/wiki") ||
        url.starts_with("/r/") ||
        url.starts_with("#")
    }

    /// Basic URL validation
    fn is_valid_url(&self, url: &str) -> bool {
        url.starts_with("http://") || url.starts_with("https://")
    }
}

/// Convert extracted links to database entries
pub fn links_to_db_entries(links: Vec<ExtractedLink>) -> Vec<DbEntry> {
    links.into_iter().map(|link| link.to_db_entry()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_determine_link_type() {
        let parser = WikiMarkdownParser::new();
        
        let (link_type, priority) = parser.determine_link_type("⭐ **[uBlock Origin](https://github.com/gorhill/uBlock)** - Adblocker");
        assert_eq!(link_type, LinkType::Starred);
        assert_eq!(priority, 100);
        
        let (link_type, priority) = parser.determine_link_type("↪️ **[Spotify Adblockers](https://example.com)**");
        assert_eq!(link_type, LinkType::Redirect);
        assert_eq!(priority, 50);
        
        let (link_type, priority) = parser.determine_link_type("* [Regular Link](https://example.com)");
        assert_eq!(link_type, LinkType::Bullet);
        assert_eq!(priority, 25);
    }

    #[test]
    fn test_is_internal_wiki_link() {
        let parser = WikiMarkdownParser::new();
        
        assert!(parser.is_internal_wiki_link("https://www.reddit.com/r/FREEMEDIAHECKYEAH/wiki/index"));
        assert!(parser.is_internal_wiki_link("/r/something"));
        assert!(parser.is_internal_wiki_link("#anchor"));
        assert!(!parser.is_internal_wiki_link("https://github.com/example"));
    }

    #[test]
    fn test_clean_heading_text() {
        let parser = WikiMarkdownParser::new();
        
        assert_eq!(parser.clean_heading_text("► Adblocking"), "Adblocking");
        assert_eq!(parser.clean_heading_text("### ▷ Adblock Filters"), "Adblock Filters");
        assert_eq!(parser.clean_heading_text("# ► Main Category"), "Main Category");
    }
}