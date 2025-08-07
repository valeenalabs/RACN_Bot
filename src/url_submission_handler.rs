use std::{
	sync::Arc,
};
use std::collections::HashMap;
use pulldown_cmark::{Event, Tag, TagEnd};
use regex::Regex;
use tracing::error;
use twilight_model::{
	channel::message::{Component},
	channel::message::component::{ActionRow},
	id::Id,
};
use twilight_util::builder::embed::{EmbedBuilder, EmbedFieldBuilder, EmbedFooterBuilder};
use crate::config::{UrlCategory, UI_CONFIG, delete_all_button, get_valid_links_button, UrlFormatter};
use crate::context::Context;
use crate::db_operations::{find_url_entry, insert, insert_wiki_urls, DbEntry};
use crate::message_data::MessageData;
use crate::util::clean_url;

pub type CategorizedUrls = HashMap<UrlCategory, Box<dyn UrlFormatter + Send + Sync>>;

///
///
/// # Arguments
///
/// * `ctx`: `Arc<Context>`
/// * `message_data`:
///
/// returns: ()
///
/// # Examples
///
/// ```
///
/// ```
// this method is called by the event handler when a new message is created in the
// submissions channels
pub async fn handle_new_submission(ctx: Arc<Context>, message_data: MessageData) {
	let Some(urls) = extract_urls(&ctx, message_data.message_content.clone().unwrap_or_default()) else {
		return;
	};

	let mut wiki_urls = Vec::new();
	let mut queue_entries = Vec::new();
	let mut removed_entries = Vec::new();

	for url in urls {
		match find_url_entry(&ctx, &url).await {
			Ok(Some((UrlCategory::Wiki, _))) => {
				wiki_urls.push(url);
			}
			Ok(Some((UrlCategory::Queue, db_entry))) => {
				queue_entries.push(db_entry);
			}
			Ok(Some((UrlCategory::Removed, db_entry))) => {
				removed_entries.push(db_entry);
			}
			_ => {
				// Valid URL - create entry for queue
				let db_entry = DbEntry::new()
					.with_url(url)
					.with_channel_id(message_data.channel_id)
					.with_user_id(message_data.user_id.unwrap())
					.with_message_id(message_data.message_id.unwrap())
					.with_guild_id(message_data.guild_id.unwrap());

				queue_entries.push(db_entry);
			}
		}
	}

	// Send reply
	if let Err(e) = reply(ctx.clone(), message_data.channel_id, &queue_entries, &removed_entries, &wiki_urls).await {
		error!("Failed to send reply: {}", e);
	}

	// Handle database operations for valid URLs
	if !queue_entries.is_empty() {
		ctx.store_valid_urls(
			message_data.message_id.unwrap(),
			queue_entries.iter().filter_map(|e| Option::from(e.url.clone())).collect()
		).await;

		if let Err(e) = insert(ctx.clone(), queue_entries, UrlCategory::Queue).await {
			error!("Failed to insert valid URLs: {}", e);
		}
	}
}


const EMBED_FIELD_MAX_LENGTH: usize = 1024; // Discord field value limit

pub async fn reply(
	ctx: Arc<Context>,
	channel_id: u64,
	queue_entries: &[DbEntry],
	removed_entries: &[DbEntry],
	wiki_urls: &[String],
) -> Result<(), Box<dyn std::error::Error>> {
	
	// Collect all formatted sections
	let mut sections = Vec::new();
	
	if let Some(formatted) = wiki_urls.format_for_embed(&UrlCategory::Wiki) {
		sections.push((UrlCategory::Wiki.field_title(), formatted));
	}
	
	if let Some(formatted) = queue_entries.format_for_embed(&UrlCategory::Queue) {
		sections.push((UrlCategory::Queue.field_title(), formatted));
	}
	
	if let Some(formatted) = removed_entries.format_for_embed(&UrlCategory::Removed) {
		sections.push((UrlCategory::Removed.field_title(), formatted));
	}
	
	// Split sections into chunks that fit Discord limits
	let message_chunks = split_into_messages(sections);
	
	// If no sections, send an empty embed with just title and footer
	if message_chunks.is_empty() {
		let embed = EmbedBuilder::new()
			.title(&UI_CONFIG.submission_reply.title)
			.footer(EmbedFooterBuilder::new(&UI_CONFIG.submission_reply.footer))
			.build();
		
		ctx.http
			.create_message(Id::new(channel_id))
			.embeds(&[embed])
			.await?;
		
		return Ok(());
	}
	
	for (index, chunk) in message_chunks.iter().enumerate() {
		let mut embed = EmbedBuilder::new()
			.footer(EmbedFooterBuilder::new(&UI_CONFIG.submission_reply.footer));
			
		// Add title only to first message
		if index == 0 {
			embed = embed.title(&UI_CONFIG.submission_reply.title);
		} else {
			embed = embed.title(&format!("{} (continued)", &UI_CONFIG.submission_reply.title));
		}
		
		// Add fields to this chunk
		for (title, content) in chunk {
			let field = EmbedFieldBuilder::new(*title, content).build();
			embed = embed.field(field);
		}
		
		// Build embed first to avoid borrowing issues
		let built_embed = embed.build();
		let embeds = vec![built_embed];
		
		// Add buttons only to the last message
		if index == message_chunks.len() - 1 {
			let has_valid_urls = !queue_entries.is_empty();
			let mut components = vec![delete_all_button()];
			if has_valid_urls {
				components.push(get_valid_links_button());
			}
			let action_row = vec![Component::ActionRow(ActionRow { components })];
			
			ctx.http
				.create_message(Id::new(channel_id))
				.embeds(&embeds)
				.components(&action_row)
				.await?;
		} else {
			ctx.http
				.create_message(Id::new(channel_id))
				.embeds(&embeds)
				.await?;
		}
	}
	
	Ok(())
}

fn split_into_messages(sections: Vec<(&str, String)>) -> Vec<Vec<(&str, String)>> {
	let mut messages = Vec::new();
	let mut current_message = Vec::new();
	let mut current_size = 0;
	
	for (title, content) in sections {
		let field_size = title.len() + content.len();
		
		// If this field alone exceeds limits, split it
		if field_size > EMBED_FIELD_MAX_LENGTH {
			// Split the content into multiple fields
			let split_fields = split_large_field(title, &content);
			for field in split_fields {
				let field_total_size = field.0.len() + field.1.len();
				if current_size + field_total_size > EMBED_FIELD_MAX_LENGTH * 3 {
					// Start new message if current one is getting too large
					if !current_message.is_empty() {
						messages.push(current_message);
						current_message = Vec::new();
						current_size = 0;
					}
				}
				current_size += field_total_size;
				current_message.push(field);
			}
		} else {
			// Check if adding this field would exceed reasonable limits
			if current_size + field_size > EMBED_FIELD_MAX_LENGTH * 3 {
				// Start new message
				if !current_message.is_empty() {
					messages.push(current_message);
					current_message = Vec::new();
					current_size = 0;
				}
			}
			current_message.push((title, content));
			current_size += field_size;
		}
	}
	
	if !current_message.is_empty() {
		messages.push(current_message);
	}
	
	messages
}

fn split_large_field<'a>(title: &'a str, content: &str) -> Vec<(&'a str, String)> {
	let mut fields = Vec::new();
	let lines: Vec<&str> = content.lines().collect();
	let mut current_chunk = String::new();
	
	for line in lines {
		if current_chunk.len() + line.len() + 1 > EMBED_FIELD_MAX_LENGTH {
			if !current_chunk.is_empty() {
				fields.push((title, current_chunk));
				current_chunk = String::new();
			}
		}
		if !current_chunk.is_empty() {
			current_chunk.push('\n');
		}
		current_chunk.push_str(line);
	}
	
	if !current_chunk.is_empty() {
		fields.push((title, current_chunk));
	}
	
	fields
}

fn extract_urls(_ctx: &Arc<Context>, msg_content: String) -> Option<Vec<String>> {
	let url_regexes = [
		Regex::new(r"https?://\S{3,}").unwrap(), // Minimum 3 chars after
		// protocol
		Regex::new(r"(?i)\bwww\.[a-zA-Z0-9.-]+\.[a-z]{2,}\b").unwrap(),
		Regex::new(r"(?i)\b[a-zA-Z0-9.-]+\.[a-z]{2,}\b").unwrap(),
	];

	if !url_regexes
		.iter()
		.any(|regex| regex.is_match(&msg_content))
	{
		//  info!("Invalid URLs in message: \n{msg_content}");
		return None;
	}

	let mut found_urls: Vec<String> = Vec::new();

	for regex in url_regexes.iter() {
		for capture in regex.find_iter(msg_content.as_ref()) {
			let cleaned_url = clean_url(capture.as_str());
			found_urls.push(cleaned_url.to_string())
		}
	}
	found_urls.sort();
	found_urls.dedup();

	// info!("Valid URL(s) found: {found_urls:?}");

	Some(found_urls)
}

pub async fn fetch_wiki_urls(ctx: Arc<Context>) {
	// Handle network request failure gracefully
	let request_result = reqwest::get("https://api.fmhy.net/single-page").await;
	let response = match request_result {
		Ok(response) => response,
		Err(e) => {
			error!("Failed to fetch wiki URLs from API: {}", e);
			return; // Exit gracefully instead of crashing
		}
	};

	let text = match response.text().await {
		Ok(text) => text,
		Err(e) => {
			error!("Failed to read response text from wiki API: {}", e);
			return; // Exit gracefully instead of crashing
		}
	};

	let parser = pulldown_cmark::Parser::new(&text);
	let mut url = String::new();
	let mut url_text = String::new();
	let mut in_link = false;
	let mut urls_vec: Vec<DbEntry> = Vec::new();

	for event in parser {
		match event {
			Event::Start(Tag::Link { dest_url, .. }) => {
				url = dest_url.to_string();
				url_text.clear();
				in_link = true;
			}
			Event::End(TagEnd::Link) => {
				if in_link {
					in_link = false;
					let wiki_url = clean_url(&url).to_string();
					let name = url_text.clone();
					let wiki_db_entry = DbEntry::new().with_url(wiki_url).with_name(name);
					urls_vec.push(wiki_db_entry);
				}
			}
			#[allow(unused)]
			Event::Text(text) if in_link => {
				url_text.push_str(&text);
				continue;
			}
			_ => {}
		}
	};
	
	// Handle database insertion failure gracefully
	if let Err(e) = insert_wiki_urls(ctx, urls_vec).await {
		error!("Error while inserting wiki urls to database: {e}");
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn test_extract_urls_valid_http() {
		let message = "Check out https://example.com and https://test.org".to_string();
		let urls = extract_urls_test_helper(message).unwrap();
		
		// Filter to only HTTP URLs for this test
		let http_urls: Vec<String> = urls.into_iter()
			.filter(|url| url.starts_with("https://"))
			.collect();
		
		assert_eq!(http_urls.len(), 2);
		assert!(http_urls.contains(&"https://example.com".to_string()));
		assert!(http_urls.contains(&"https://test.org".to_string()));
	}

	#[test]
	fn test_extract_urls_www_domains() {
		let message = "Visit www.example.com and www.test.co.uk".to_string();
		let urls = extract_urls_test_helper(message).unwrap();
		
		assert!(urls.len() >= 2);
		assert!(urls.contains(&"www.example.com".to_string()));
		assert!(urls.contains(&"www.test.co.uk".to_string()));
	}

	#[test]
	fn test_extract_urls_no_matches() {
		let message = "This message has no URLs at all".to_string();
		let result = extract_urls_test_helper(message);
		
		assert!(result.is_none());
	}

	#[test]
	fn test_extract_urls_duplicates_removed() {
		let message = "https://example.com https://example.com https://test.com".to_string();
		let urls = extract_urls_test_helper(message).unwrap();
		
		// Should deduplicate - check for unique https URLs
		let unique_https: std::collections::HashSet<&String> = urls.iter()
			.filter(|url| url.starts_with("https://"))
			.collect();
		
		assert_eq!(unique_https.len(), 2);
		assert!(urls.contains(&"https://example.com".to_string()));
		assert!(urls.contains(&"https://test.com".to_string()));
	}

	#[test]
	fn test_split_into_messages_empty() {
		let sections = vec![];
		let result = split_into_messages(sections);
		assert!(result.is_empty());
	}

	#[test]
	fn test_split_into_messages_single_small_section() {
		let sections = vec![("Test", "Short content".to_string())];
		let result = split_into_messages(sections);
		
		assert_eq!(result.len(), 1);
		assert_eq!(result[0].len(), 1);
		assert_eq!(result[0][0].0, "Test");
		assert_eq!(result[0][0].1, "Short content");
	}

	#[test]
	fn test_split_into_messages_large_content() {
		// Create content that exceeds EMBED_FIELD_MAX_LENGTH * 3
		let large_content = "x".repeat(EMBED_FIELD_MAX_LENGTH * 4);
		let sections = vec![
			("Section1", large_content.clone()),
			("Section2", "Small content".to_string()),
		];
		
		let result = split_into_messages(sections);
		
		// Should split into multiple messages due to size
		assert!(result.len() > 1);
	}

	#[test] 
	fn test_split_large_field() {
		let title = "Long Field";
		let content = format!("{}\n{}\n{}", 
			"x".repeat(500),
			"y".repeat(500), 
			"z".repeat(500)
		);
		
		let result = split_large_field(title, &content);
		
		// Should split into multiple fields
		assert!(result.len() > 1);
		assert!(result.iter().all(|(t, _)| *t == title));
	}

	#[test]
	fn test_split_large_field_single_line() {
		let title = "Short Field";
		let content = "Short content that fits in one field";
		
		let result = split_large_field(title, content);
		
		assert_eq!(result.len(), 1);
		assert_eq!(result[0].0, title);
		assert_eq!(result[0].1, content);
	}

	// Test helper that doesn't require Context
	fn extract_urls_test_helper(msg_content: String) -> Option<Vec<String>> {
		let url_regexes = [
			Regex::new(r"https?://\S{3,}").unwrap(),
			Regex::new(r"(?i)\bwww\.[a-zA-Z0-9.-]+\.[a-z]{2,}\b").unwrap(),
			Regex::new(r"(?i)\b[a-zA-Z0-9.-]+\.[a-z]{2,}\b").unwrap(),
		];

		if !url_regexes
			.iter()
			.any(|regex| regex.is_match(&msg_content))
		{
			return None;
		}

		let mut found_urls: Vec<String> = Vec::new();

		for regex in url_regexes.iter() {
			for capture in regex.find_iter(msg_content.as_ref()) {
				found_urls.push(capture.as_str().to_string())
			}
		}
		found_urls.sort();
		found_urls.dedup();

		Some(found_urls)
	}
}
