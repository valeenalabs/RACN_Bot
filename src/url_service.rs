use sqlx::PgPool;
use std::sync::Arc;
use regex::bytes::Regex;
use tracing::instrument;
use twilight_http::Client;
use crate::message_data::MessageData;

#[derive(Clone)]
pub struct UrlService {
	pub db_pool: Arc<PgPool>,
	pub http: Arc<Client>,
}

impl UrlService {
	pub fn new(db_pool: Arc<PgPool>, http: Arc<Client>) -> Self {
		Self {
			db_pool,
			http,
		}
	}

	pub fn handle_message_create(&self, message_data: MessageData) {

	}

	pub fn handle_message_update(&self, message_data: MessageData) {

	}

	pub fn handle_message_delete(&self, message_data: MessageData) {

	}

	#[instrument(level = "debug")]
	fn validate_url(&self) -> Option<Vec<String>> {
		let url_regexes = [
			Regex::new(r"https?://\S{3,}").unwrap(), // Minimum 3 chars after
			// protocol
			Regex::new(r"(?i)\bwww\.[a-zA-Z0-9.-]+\.[a-z]{2,}\b").unwrap(),
			Regex::new(r"(?i)\b[a-zA-Z0-9.-]+\.[a-z]{2,}\b").unwrap(),
		];

		if !url_regexes
			.iter()
			.any(|regex| regex.is_match(&self.msg_content))
		{
			info!("Invalid URLs in message: \n{}", self.msg_content);
			return None;
		}

		let mut found_urls: Vec<String> = Vec::new();

		for regex in url_regexes.iter() {
			for capture in regex.find_iter(self.msg_content.as_ref()) {
				let cleaned_url = Self::clean_url(capture.as_str());
				found_urls.push(cleaned_url.to_string())
			}
		}
		found_urls.sort();
		found_urls.dedup();

		info!("Valid URL(s) found: {found_urls:?}");

		Some(found_urls)
	}
}