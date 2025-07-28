use crate::message_data::MessageData;
use std::sync::Arc;
use regex::Regex;
use tracing::log::info;
use crate::db_operations::{DbEntry, DbOperations, DbTable};
use crate::Service;

#[derive(Clone, Debug)]
pub struct UrlService {
	service: Arc<Service>
}

impl UrlService {
    pub fn new(service: Arc<Service>) -> Self {
        Self { service }
    }

	// this method is called by the event handler when a new message is created in the
	// submissions channels
    pub async fn handle_message_create(&self, message_data: MessageData) {
		// What happens here ?
		// Oh, a new message!
		// 1. Does it contain links? Yes => we'll iter over them No => bye
		// 2. Is the link already in the wiki? Yes => log it & continue \ No => continue
		// 3. Is the link already removed? Yes => log it & continue | No => continue
		// 4. Is the link already in queue? Yes => log it ? continue | No => continue
		// 5. Did the link pass the previous checks ? Yes => add it to relevant & react | No =>
		// call for a reply
		// The End

		// Vec containing the URLs in the message
		let urls = self.extract_urls(message_data.message_content.unwrap_or_default());

		if urls.is_none() {
			return;
		}

		let mut in_wiki_vec: Vec<String> = Vec::new();
		let mut in_queue_vec: Vec<DbEntry> = Vec::new();
		let mut removed_vec: Vec<DbEntry> = Vec::new();
		for url in urls.unwrap() {
			match DbOperations::find_url_entry(self.service.clone(), &url).await {
				Ok(Some((DbTable::Wiki, _))) => {
					in_wiki_vec.push(url);
					continue
				},
				Ok(Some((DbTable::Removed, db_entry))) => {
					removed_vec.push(db_entry);
					continue
				},
				Ok(Some((DbTable::Queue, db_entry))) => {
					in_queue_vec.push(db_entry);
					continue
				},
				_ => {}
			}
		}
		if !in_wiki_vec.is_empty() || !in_queue_vec.is_empty() || !removed_vec.is_empty() {
			self.clone().reply(in_wiki_vec.clone(), removed_vec.clone(), in_queue_vec.clone())
			    .await;
		}
	}

	// this method is called by the event handler when a message is edited in the
	// submissions channels
    pub fn handle_message_update(&self, message_data: MessageData) {
		// What happens here ?
		// 1. Does the original message contains links ? Yes ? Compare them to the new message.
		// 2. Does the edited message contains links ? Yes ? Compare them to the old message.
		// 3. Act based on the answer to 1 & 2
	}

	// this method is called by the event handler when a message is deleted in the
	// submissions channels
    pub fn handle_message_delete(&self, message_data: MessageData) {
		// What happens here ?
		// 1. Does the message contain links ? Yes => Remove them from the relevant DB. No ? Bye
	}

	async fn reply(self, in_wiki_vec: Vec<String>, removed_vec: Vec<DbEntry>, in_queue_vec:
	Vec<DbEntry>) {

	}

    fn extract_urls(&self, msg_content: String) -> Option<Vec<String>> {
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
            info!("Invalid URLs in message: \n{msg_content}");
            return None;
        }

        let mut found_urls: Vec<String> = Vec::new();

        for regex in url_regexes.iter() {
            for capture in regex.find_iter(msg_content.as_ref()) {
                let cleaned_url = Self::clean_url(capture.as_str());
                found_urls.push(cleaned_url.to_string())
            }
        }
        found_urls.sort();
        found_urls.dedup();

        info!("Valid URL(s) found: {found_urls:?}");

        Some(found_urls)
    }

	pub fn clean_url(_url: &str) -> &str {
		_url.trim()
		    .trim_start_matches("https://")
		    .trim_start_matches("http://")
		    .trim_start_matches("www.")
		    .trim_end_matches('/')
	}
}
