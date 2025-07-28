use std::{
	collections::HashMap,
	str::{FromStr},
	sync::Arc,
};
use crate::{
	utils::constants::channels::{DEV_DEAD_SITES, DEV_REMOVE_SITES, DEV_ADD_LINKS},
	reply::UrlChannelReplyBuilder,
};
use anyhow::{Result};
use chrono::prelude::*;
use enum_dispatch::enum_dispatch;
use pulldown_cmark::{Event, Parser, Tag, TagEnd};
use regex::Regex;
use sqlx::{Error as SqlxError, PgPool, QueryBuilder, Row, query, raw_sql};
use strum::{AsRefStr, EnumString};
#[allow(unused_imports)]
use tracing::{instrument, debug, error, info, warn};
use twilight_gateway::Message;
use twilight_http::Client;
use twilight_http::request::channel::message::GetMessage;
use twilight_model::gateway::payload::incoming::{MessageCreate, MessageDelete};
#[allow(unused_imports)]
use twilight_model::id::{
	Id,
	marker::{ChannelMarker, GuildMarker, MessageMarker, UserMarker},
};
use crate::utils::SubmissionType;

#[derive(Debug)]
pub struct UrlRecord {
	pub id: Option<i64>, // For database operations
	pub url: Vec<String>,     // Bare URL
	pub status: UrlStatus,
}

impl UrlRecord {
	fn new(id: Option<i64>, url: &[String], status: UrlStatus) -> Self {
		Self { id, url: url.to_vec(), status }
	}
}

impl Clone for UrlRecord {
	fn clone(&self) -> Self {
		Self {
			id: self.id,
			url: self.url.clone(),
			status: self.status.clone(),
		}
	}
}

#[derive(Debug, Clone, Default, PartialEq, EnumString, AsRefStr)]
pub enum UrlStatus {
	#[default]
	#[strum(disabled)]
	None,
	#[strum(serialize = "queue_urls")]
	InQueue {
		added_at: DateTime<Utc>,
		added_by: i64,
		submission_url: String,
	},
	#[strum(serialize = "wiki_urls")]
	InWiki { name: String },
	#[strum(serialize = "removed_urls")]
	Removed {
		added_at: DateTime<Utc>,
		added_by: i64,
		submission_url: String,
		submission_reason: String,
		removal_type: RemovalType,
	},
}

impl UrlStatus {
	pub fn display_name(&self) -> String {
		match self {
			UrlStatus::InWiki { name } => name.clone(),
			_ => "None".to_string(),
		}
	}

	pub fn submission_reason(&self) -> String {
		match self {
			UrlStatus::Removed {
				submission_reason, ..
			} => submission_reason.clone(),
			_ => "None".to_string(),
		}
	}

	#[allow(unused)]
	pub fn removal_type(&self) -> String {
		match self {
			UrlStatus::Removed { removal_type, .. } => {
				removal_type.as_ref().parse().unwrap()
			}
			_ => "None".to_string(),
		}
	}

	pub fn submission_url(&self) -> String {
		match self {
			UrlStatus::Removed { submission_url, .. } => submission_url.to_string().clone(),
			UrlStatus::InQueue { submission_url, .. } => submission_url.to_string().clone(),
			_ => "None".to_string(),
		}
	}
}

#[derive(Debug, Default, Clone, Copy, PartialEq, EnumString, AsRefStr)]
pub enum RemovalType {
	#[default]
	#[strum(serialize = "removed")]
	Removed,
	#[strum(serialize = "nsfw_removed")]
	NsfwRemoved,
	#[strum(serialize = "dead")]
	Dead,
}

pub enum UrlProcessorRequest {
	MessageCreate,
	DeleteMessage,
	ThreadCreate,
	ThreadUpdate,
	ThreadDelete,
}
#[enum_dispatch]
trait EventExtractor {
	fn guild_id(&self) -> Option<i64>;
	fn channel_id(&self) -> i64;
	fn message_id(&self) -> i64;
	fn author_id(&self) -> Option<i64>;
	fn author_name(&self) -> Option<String>;
	fn content(&self) -> Option<String>;
}

#[allow(unused)]
#[derive(Debug)]
pub struct UrlProcessor {
	pub db_pool: Arc<PgPool>,
	pub client: Arc<Client>,
	request: UrlProcessorRequest
}

#[allow(clippy::too_many_arguments)]
impl UrlProcessor {
	pub fn new(message: GetMessage, db_pool: Arc<PgPool>, client: Arc<Client>) -> Self {
		Self {
			message,
			db_pool,
			client
		}
	}

	// The submission process begins here
	#[instrument(level = "debug")]
	pub async fn process_submission_request(&self) {
		let urls = match self.validate_url() {
			Some(urls) => urls,
			None => return,
		};

	//	let submission_type = SubmissionType::get(Id::new(self.channel_id as u64));

		// Batch check for existing URLs
		let urls_in_db = &self.url_in_db(&urls).await;
		let existing_urls = match urls_in_db {
			Ok(existing) => existing,
			Err(e) => {
				error!("Failed to check existing URLs: {e:?}");
				return;
			}
		};

		// Separate existing URLs by type
		let mut wiki_dupe_vec: Vec<UrlRecord> = Vec::new();
		let mut removed_dupe_vec: Vec<UrlRecord> = Vec::new();
		let mut queue_dupe_vec: Vec<UrlRecord> = Vec::new();
		let mut new_urls: Vec<String> = Vec::new();

		// Pattern check for the relevant status
		for url in urls {
			if let Some(record) = existing_urls.get(&url) {
				match record.status.as_ref() {
					"queue_urls" => queue_dupe_vec.push(record.clone()),
					"wiki_urls" => wiki_dupe_vec.push(record.clone()),
					"removed_urls" => removed_dupe_vec.push(record.clone()),
					_ => {}
				}
			} else {
				new_urls.push(url);
			}
		}

		// Batch process new URLs
		if !new_urls.is_empty() {
			if let Err(e) = &self.batch_save_urls(&new_urls).await {
				error!("Failed to save URLs: {e:?}");
			}
		}

		// If the one of the 'dupe' vectors contains any data, it will send a reply
		if !wiki_dupe_vec.is_empty() || !removed_dupe_vec.is_empty() || !queue_dupe_vec.is_empty() {
			let reply = UrlChannelReplyBuilder::new(&self.client)
				.channel(Id::new(Some(self.channel_id) as u64))
				.user(Id::new(Some(self.author_id) as u64))
				.message(Id::new(self.message_id as u64))
				.add_queue_urls(queue_dupe_vec)
				.add_removed_urls(removed_dupe_vec)
				.add_wiki_urls(wiki_dupe_vec)
				.build()
				.expect("Failed to build reply!");
			reply.send_reply().await.expect("Failed to send reply");
		}
	}
}

#[instrument(level = "debug")]
pub async fn pull_wiki_urls(db_pool: Arc<PgPool>) -> Result<()> {
	let file = reqwest::get("https://api.fmhy.net/single-page")
		.await?
		.text()
		.await?;
	let parser = Parser::new(&file);
	let mut url = String::new();
	let mut url_text = String::new();
	let mut in_link = false;

	// Collect all URLs first
	let mut urls_to_insert = Vec::new();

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
					let clean_url = UrlProcessor::clean_url(&url).to_string();
					let name = url_text.clone();
					urls_to_insert.push((clean_url, name));
				}
			}
			Event::Text(text) if in_link => {
				url_text.push_str(&text);
			}
			_ => {}
		}
	}

	// Clear the table
	match raw_sql(r#"TRUNCATE TABLE wiki_urls"#)
		.execute(&*db_pool)
		.await
	{
		Ok(_) => {
			info!("Emptied wiki_urls table!")
		}
		Err(e) => {
			error!("Database error: {e:?}")
		}
	}

	// Batch insert with conflict handling
	if !urls_to_insert.is_empty() {
		let mut query_builder = QueryBuilder::new("INSERT INTO wiki_urls (url, name) ");

		query_builder.push_values(urls_to_insert, |mut b, (url, name)| {
			b.push_bind(url).push_bind(name);
		});

		// Handle duplicates by doing nothing on conflict
		query_builder.push(" ON CONFLICT (url) DO NOTHING");

		match query_builder.build().execute(&*db_pool).await {
			Ok(result) => {
				info!("Inserted {} URLs successfully", result.rows_affected());
			}
			Err(e) => {
				error!("Database error during batch insert: {e:?}");
			}
		}
	}

	Ok(())
}
