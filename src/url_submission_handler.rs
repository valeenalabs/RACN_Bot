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
use twilight_model::channel::message::Embed;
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

	let mut categorized: CategorizedUrls = HashMap::new();

	for url in urls {
		match find_url_entry(&ctx, &url).await {
			Ok(Some((UrlCategory::Wiki, _))) => {
				let wiki_urls = categorized.entry(UrlCategory::Wiki)
					.or_insert_with(|| Box::new(Vec::<String>::new()));
				// Downcast to Vec<String> and add URL
				if let Some(urls) = wiki_urls.as_any_mut().downcast_mut::<Vec<String>>() {
					urls.push(url);
				}
			}
			Ok(Some((UrlCategory::Queue, db_entry))) => {
				let queue_entries = categorized.entry(UrlCategory::Queue)
					.or_insert_with(|| Box::new(Vec::<DbEntry>::new()));
				// Downcast to Vec<DbEntry> and add entry
				if let Some(entries) = queue_entries.as_any_mut().downcast_mut::<Vec<DbEntry>>() {
					entries.push(db_entry);
				}
			}
			Ok(Some((UrlCategory::Removed, db_entry))) => {
				let removed_entries = categorized.entry(UrlCategory::Removed)
					.or_insert_with(|| Box::new(Vec::<DbEntry>::new()));
				// Downcast to Vec<DbEntry> and add entry
				if let Some(entries) = removed_entries.as_any_mut().downcast_mut::<Vec<DbEntry>>() {
					entries.push(db_entry);
				}
			}
			_ => {
				// Valid URL - create entry for queue
				let db_entry = DbEntry::new()
					.with_url(url)
					.with_channel_id(message_data.channel_id)
					.with_user_id(message_data.user_id.unwrap())
					.with_message_id(message_data.message_id.unwrap())
					.with_guild_id(message_data.guild_id.unwrap());

				let queue_entries = categorized.entry(UrlCategory::Queue)
					.or_insert_with(|| Box::new(Vec::<DbEntry>::new()));
				// Downcast to Vec<DbEntry> and add entry
				if let Some(entries) = queue_entries.as_any_mut().downcast_mut::<Vec<DbEntry>>() {
					entries.push(db_entry);
				}
			}
		}
	}

	// Send reply
	if let Err(e) = reply(ctx.clone(), message_data.channel_id, &categorized).await {
		error!("Failed to send reply: {}", e);
	}

	// Handle database operations for valid URLs
	if let Some(queue_formatter) = categorized.get(&UrlCategory::Queue) {
		if let Some(queue_entries) = queue_formatter.as_any().downcast_ref::<Vec<DbEntry>>() {
			if !queue_entries.is_empty() {
				ctx.store_valid_urls(
					message_data.message_id.unwrap(),
					queue_entries.iter().filter_map(|e| Option::from(e.url.clone())).collect()
				).await;

				if let Err(e) = insert(ctx.clone(), queue_entries.clone(), UrlCategory::Queue).await {
					error!("Failed to insert valid URLs: {}", e);
				}
			}
		}
	}
}

pub async fn handle_message_edit(ctx: Arc<Context>, message_data: MessageData) -> Result<(), Box<dyn std::error::Error>> {
	let message_id = message_data.message_id.unwrap();
	let new_content = message_data.message_content.clone().unwrap_or_default();

	// Get old URLs from cache
	let old_urls = ctx.get_valid_urls(message_id).await.unwrap_or_default();

	// Extract new URLs from edited message
	let new_urls = extract_urls(&ctx, new_content).unwrap_or_default();

	tracing::debug!("Message edit comparison - Old URLs: {:?}, New URLs: {:?}", old_urls, new_urls);

	// Find URLs to remove and URLs to add
	let urls_to_remove: Vec<String> = old_urls.iter()
		.filter(|url| !new_urls.contains(url))
		.cloned()
		.collect();

	let urls_to_add: Vec<String> = new_urls.iter()
		.filter(|url| !old_urls.contains(url))
		.cloned()
		.collect();

	// Remove deleted URLs from database
	if !urls_to_remove.is_empty() {
		tracing::info!("Removing {} URLs from message {}: {:?}",
			urls_to_remove.len(), message_id, urls_to_remove);

		// Delete by message_id (simpler than finding each URL)
		let url_category = UrlCategory::from_channel(message_data.channel_id);
		if let Err(e) = delete_urls_by_message_id(ctx.clone(), vec![message_id], url_category).await {
			error!("Failed to delete URLs from database: {}", e);
		}
	}

	// Process new URLs as fresh submissions
	if !urls_to_add.is_empty() {
		tracing::info!("Adding {} new URLs to message {}: {:?}",
			urls_to_add.len(), message_id, urls_to_add);

		// Create new message data with only the new URLs
		let new_urls_content = urls_to_add.join("\n");
		let edit_message_data = MessageData {
			message_content: Some(new_urls_content),
			..message_data
		};

		// Process as new submission
		handle_new_submission(ctx.clone(), edit_message_data).await;
	}

	// Update cache with new URLs
	if new_urls.is_empty() {
		ctx.remove_valid_urls(message_id).await;
	} else {
		ctx.store_valid_urls(message_id, new_urls).await;
	}

	Ok(())
}

async fn delete_urls_by_message_id(ctx: Arc<Context>, message_ids: Vec<u64>, url_category: UrlCategory) -> Result<(), Box<dyn std::error::Error>> {
	use sqlx::QueryBuilder;
	use strum::EnumProperty;

	let db_table = url_category.get_str("db_table").unwrap();

	tracing::debug!("Deleting URLs by message_id from table: {}", db_table);

	let mut tx = ctx.db_pool.begin().await?;

	let mut query_builder = QueryBuilder::new(format!("DELETE FROM {}", db_table));
	query_builder.push(" WHERE message_id IN (");

	let mut separated = query_builder.separated(", ");
	for message_id in message_ids {
		separated.push_bind(message_id as i64);
	}
	query_builder.push(")");

	let query = query_builder.build();
	let result = query.execute(&mut *tx).await?;

	tracing::debug!("Deleted {} rows from {}", result.rows_affected(), db_table);

	tx.commit().await?;
	Ok(())
}


pub async fn reply(
	ctx: Arc<Context>,
	channel_id: u64,
	categorized: &CategorizedUrls,
) -> Result<(), Box<dyn std::error::Error>> {

	let embeds = create_embeds_for_categorized_urls(categorized);

	// Buttons
	let has_valid_urls = categorized.contains_key(&UrlCategory::Queue);
	let mut components = vec![delete_all_button()];
	if has_valid_urls {
		components.push(get_valid_links_button());
	}

	// Send message with multiple embeds
	ctx.http
	   .create_message(Id::new(channel_id))
	   .embeds(&embeds)
	   .components(&[Component::ActionRow(ActionRow { components })])
	   .await?;

	Ok(())
}

fn create_embeds_for_categorized_urls(categorized: &CategorizedUrls) -> Vec<Embed> {
	let mut embeds = Vec::new();
	let mut current_embed = EmbedBuilder::new()
		.title(&UI_CONFIG.submission_reply.title)
		.footer(EmbedFooterBuilder::new(&UI_CONFIG.submission_reply.footer));
	let mut field_count = 0;
	const MAX_FIELDS_PER_EMBED: usize = 25;

	// Simple approach: split when we hit Discord's 25 field limit
	for (category, formatter) in categorized {
		if let Some(formatted) = formatter.format_for_embed(category) {
			// Split long content into chunks that fit Discord's 1024 char field limit
			let chunks = split_content_into_chunks(&formatted, 1000);

			for (i, chunk) in chunks.iter().enumerate() {
				let field_title = if chunks.len() > 1 {
					format!("{} ({}/{})", category.field_title(), i + 1, chunks.len())
				} else {
					category.field_title().to_string()
				};

				let field = EmbedFieldBuilder::new(field_title, chunk).build();

				// Check if we need a new embed
				if field_count >= MAX_FIELDS_PER_EMBED {
					embeds.push(current_embed.build());
					current_embed = EmbedBuilder::new()
						.footer(EmbedFooterBuilder::new(&UI_CONFIG.submission_reply.footer));
					field_count = 0;
				}

				current_embed = current_embed.field(field);
				field_count += 1;
			}
		}
	}

	// Add the last embed if it has fields
	if field_count > 0 {
		embeds.push(current_embed.build());
	}

	// If no embeds were created, create a basic one
	if embeds.is_empty() {
		embeds.push(EmbedBuilder::new()
			.title(&UI_CONFIG.submission_reply.title)
			.footer(EmbedFooterBuilder::new(&UI_CONFIG.submission_reply.footer))
			.build());
	}

	embeds
}

fn split_content_into_chunks(content: &str, max_size: usize) -> Vec<String> {
	if content.len() <= max_size {
		return vec![content.to_string()];
	}

	let mut chunks = Vec::new();
	let lines: Vec<&str> = content.lines().collect();
	let mut current_chunk = String::new();

	for line in lines {
		let line_with_newline = format!("{}\n", line);

		if current_chunk.len() + line_with_newline.len() > max_size {
			if !current_chunk.is_empty() {
				chunks.push(current_chunk.trim_end().to_string());
				current_chunk.clear();
			}
		}

		current_chunk.push_str(&line_with_newline);
	}

	if !current_chunk.is_empty() {
		chunks.push(current_chunk.trim_end().to_string());
	}

	chunks
}

pub fn extract_urls(ctx: &Arc<Context>, msg_content: String) -> Option<Vec<String>> {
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


