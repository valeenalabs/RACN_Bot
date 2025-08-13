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
use crate::Context;
use crate::db_operations::{find_url_entry, insert, insert_wiki_urls, DbEntry};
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
	
	for url in urls {
		match find_url_entry(&ctx, &url).await {
			Ok(Some((category, _))) => {
				results.push((url, category));
			}
			Ok(None) => {
				results.push((url, UrlCategory::None)); // Unknown/new URL
			}
			Err(e) => {
				error!("Database error checking URL {}: {}", url, e);
			}
		}
	}
	
	results
}


pub async fn reply(
	ctx: Arc<Context>,
	channel_id: u64,
	queue_entries: &[DbEntry],
	removed_entries: &[DbEntry],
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
	if let Some(formatted) = queue_entries.format_for_embed(&UrlCategory::Queue) {
		let field = EmbedFieldBuilder::new(UrlCategory::Queue.field_title(), formatted)
			.build();
		embed = embed.field(field);
	}

	// Add removed field if we have removed entries
	if let Some(formatted) = removed_entries.format_for_embed(&UrlCategory::Removed) {
		let field = EmbedFieldBuilder::new(UrlCategory::Removed.field_title(), formatted)
			.build();
		embed = embed.field(field);
	}

	// Buttons
	let has_valid_urls = !queue_entries.is_empty();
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

pub async fn fetch_wiki_urls(ctx: Arc<Context>) {
	let request = reqwest::get("https://api.fmhy.net/single-page").await.unwrap().text()
	                                                              .await.unwrap();
	let parser = pulldown_cmark::Parser::new(&request);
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
	if let Err(e) = insert_wiki_urls(ctx, urls_vec).await {
		error!("Error while inserting wiki urls to database: {e}");
	}
}