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
use crate::config::{UI_CONFIG, delete_all_button, get_valid_links_button, UrlFormatter};
use crate::database::UrlCategory;
use crate::Context;
// Temporary simple implementations until proper modules are added
fn clean_url(url: &str) -> &str {
    url.trim()
}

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
// Simple URL extraction function for basic message processing
pub async fn extract_and_check_urls(ctx: Arc<Context>, content: &str) -> Vec<(String, UrlCategory)> {
	let Some(urls) = extract_urls(&ctx, content.to_string()) else {
		return Vec::new();
	};

	let mut results = Vec::new();
	let database = crate::database::Database::new((*ctx.db_pool).clone());
	
	for url in urls {
		match database.check_url_category(&url).await {
			Ok(category) => {
				results.push((url, category));
			}
			Err(e) => {
				error!("Database error checking URL {}: {}", url, e);
				results.push((url, UrlCategory::None)); // Fallback to unknown
			}
		}
	}
	
	results
}


pub async fn reply(
	ctx: Arc<Context>,
	channel_id: u64,
	queue_urls: &[String],
	removed_urls: &[String],
	wiki_urls: &[String],
) -> Result<(), Box<dyn std::error::Error>> {

	let mut embed = EmbedBuilder::new()
		.title(&UI_CONFIG.submission_reply.title)
		.footer(EmbedFooterBuilder::new(&UI_CONFIG.submission_reply.footer));

	// Add wiki field if we have wiki URLs
	if let Some(formatted) = wiki_urls.format_for_embed(&UrlCategory::Wiki) {
		let field = EmbedFieldBuilder::new(UrlCategory::Wiki.field_title(), formatted)
			.build();
		embed = embed.field(field);
	}

	// Add queue field if we have queue entries
	if let Some(formatted) = queue_urls.format_for_embed(&UrlCategory::Queue) {
		let field = EmbedFieldBuilder::new(UrlCategory::Queue.field_title(), formatted)
			.build();
		embed = embed.field(field);
	}

	// Add removed field if we have removed entries
	if let Some(formatted) = removed_urls.format_for_embed(&UrlCategory::Removed) {
		let field = EmbedFieldBuilder::new(UrlCategory::Removed.field_title(), formatted)
			.build();
		embed = embed.field(field);
	}

	// Buttons
	let has_valid_urls = !queue_urls.is_empty();
	let mut components = vec![delete_all_button()];
	if has_valid_urls {
		components.push(get_valid_links_button());
	}

	// Send message
	ctx.http
	   .create_message(Id::new(channel_id))
	   .embeds(&[embed.build()])
	   .components(&[Component::ActionRow(ActionRow { components })])
	   .await?;

	Ok(())
}

fn extract_urls(ctx: &Arc<Context>, msg_content: String) -> Option<Vec<String>> {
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

pub async fn fetch_wiki_urls(_ctx: Arc<Context>) -> Vec<(String, String)> {
	let request = match reqwest::get("https://api.fmhy.net/single-page").await {
		Ok(response) => match response.text().await {
			Ok(text) => text,
			Err(e) => {
				error!("Failed to get text from FMHY API: {}", e);
				return Vec::new();
			}
		},
		Err(e) => {
			error!("Failed to fetch from FMHY API: {}", e);
			return Vec::new();
		}
	};
	
	let parser = pulldown_cmark::Parser::new(&request);
	let mut url = String::new();
	let mut url_text = String::new();
	let mut in_link = false;
	let mut urls_vec: Vec<(String, String)> = Vec::new();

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
					urls_vec.push((wiki_url, name));
				}
			}
			Event::Text(text) if in_link => {
				url_text.push_str(&text);
			}
			_ => {}
		}
	}
	
	urls_vec
}