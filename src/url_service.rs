use std::{
	collections::HashSet,
	sync::Arc
};
use crate::{message_data::MessageData, db_operations::{Builder, DbEntry, DbEntryBuilder, DbOperations, DbTable}, Service, constants::{MessageProvider, SubmissionType}, constants, utils};
use iter_tools::Itertools;
use pulldown_cmark::{Event, Tag, TagEnd};
use regex::Regex;
use tracing::log::info;
use twilight_cache_inmemory::InMemoryCache;
use twilight_http::request::channel::reaction::RequestReactionType;
use twilight_model::{
	channel::message::{Component, EmojiReactionType},
	channel::message::component::{ActionRow, Button, ButtonStyle},
	id::marker::{ChannelMarker, MessageMarker},
	id::Id as TwilightID,
	id::Id
};
use twilight_util::builder::embed::{EmbedBuilder, EmbedFieldBuilder, EmbedFooterBuilder};
use crate::constants::{ErrorMessages, VALID_URLS_MESSAGE};
use crate::db_operations::WikiUrlEntry;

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
		let urls = self.clone().extract_urls(message_data.clone().message_content.unwrap_or_default
		());

		if urls.is_none() {
			return;
		}
		info!("url_service msg create / phase 2");
		let mut in_wiki_vec: Vec<String> = Vec::new();
		let mut in_queue_vec: Vec<DbEntry> = Vec::new();
		let mut removed_vec: Vec<DbEntry> = Vec::new();
		let mut valid_urls_vec: Vec<DbEntry> = Vec::new();
		for url in urls.unwrap() {
			match DbOperations::find_url_entry(self.service.clone(), &url).await {
				Ok(Some((DbTable::Wiki, _))) => {
					info!("In Wiki: {}", &url);
					in_wiki_vec.push(url);
					continue
				},
				Ok(Some((DbTable::Removed, db_entry))) => {
					info!("Removed: {}", db_entry.clone().url.unwrap_or_default());

					removed_vec.push(db_entry);
					continue
				},
				Ok(Some((DbTable::Queue, db_entry))) => {
					info!("In Queue: {}", db_entry.clone().url.unwrap_or_default());
					in_queue_vec.push(db_entry);
					continue
				},
				_ => {
					let db_entry = DbEntryBuilder::new()
						.set_url(url)
						.set_channel_id(message_data.channel_id)
						.set_user_id(message_data.user_id.unwrap())
						.set_message_id(message_data.message_id.unwrap())
						.set_guild_id(message_data.guild_id.unwrap())
						.clone().build();

					valid_urls_vec.push(db_entry);
					continue
				}
			}
		}

		let invalid_vec_empty = in_wiki_vec.is_empty() || in_queue_vec.is_empty() || removed_vec
			.is_empty();

		let valid_vec_empty = valid_urls_vec.is_empty();

		if !in_wiki_vec.is_empty() || !in_queue_vec.is_empty() || !removed_vec
			.is_empty() {
			self.clone().reply(message_data.clone(), in_wiki_vec.clone(), removed_vec.clone(),
			                   in_queue_vec.clone(), valid_urls_vec.clone())
			    .await;
		}

		if !valid_vec_empty {
			let urls: Vec<_> = valid_urls_vec.clone().iter().map(|e| e.url.clone().unwrap()
			                                                          .to_string()).collect_vec();
			VALID_URLS_MESSAGE.write().await.insert(message_data.message_id.unwrap(), urls
			);
			let _ = DbOperations::new(
				valid_urls_vec.clone(),
				self.clone().service,
				DbTable::Queue,
			).insert().await;
		}

		if !valid_vec_empty && !in_wiki_vec.is_empty() || !in_queue_vec.is_empty() || !removed_vec
			.is_empty() {
			let channel_id: TwilightID<ChannelMarker> = Id::new(message_data.channel_id);
			let message_id: TwilightID<MessageMarker> = Id::new(message_data.message_id.unwrap());
			let emoji = RequestReactionType::Unicode { name: "⚠️" };
			let _ = self.service.http.create_reaction(channel_id, message_id, &emoji).await;
		} else if !valid_vec_empty && invalid_vec_empty {
			let channel_id: TwilightID<ChannelMarker> = Id::new(message_data.channel_id);
			let message_id: TwilightID<MessageMarker> = Id::new(message_data.message_id.unwrap());
			let emoji = RequestReactionType::Unicode { name: "☑️" };
			let _ = self.service.http.create_reaction(channel_id, message_id, &emoji).await;
		}
	}

	// this method is called by the event handler when a message is edited in the
	// submissions channels
	pub fn handle_message_update(&self, message_data: MessageData, cache: Arc<InMemoryCache>) {
		// What happens here ?
		// 1. Does the original message contains links ? Yes ? Compare them to the new message.
		// 2. Does the edited message contains links ? Yes ? Compare them to the old message.
		// 3. Act based on the answer to 1 & 2
		let message_id = TwilightID::new(message_data.message_id.unwrap_or_default());
		let cached_message = cache.message(message_id).unwrap();
		let cached_message_content = cached_message.content().to_string();
		let cached_message_urls = self.clone().extract_urls(cached_message_content)
			.unwrap_or_default();
		if !cached_message_urls.is_empty() {
			let edited_message_content = message_data.message_content.unwrap_or_default();
			let edited_message_urls = self.clone().extract_urls(edited_message_content)
				.unwrap_or_default();
			if !edited_message_urls.is_empty() {

				// Convert to HashSets
				let cached_set: HashSet<&String> = cached_message_urls.iter().collect();
				let edited_set: HashSet<&String> = edited_message_urls.iter().collect();

				// Map the added and removed links
				let added: Vec<String> = edited_set.difference(&cached_set).map(|s| (*s).clone())
				                                   .collect();
				let removed: Vec<String> = cached_set.difference(&edited_set).map(|s| (*s).clone
				()).collect();

				info!("Added links: {added:?}");
				info!("Removed links: {removed:?}");
			}
		}
	}

	// this method is called by the event handler when a message is deleted in the
	// submissions channels
	pub async fn handle_message_delete(&self, message_data: MessageData) {
		// What happens here ?
		// 1. Does the message contain links ? Yes => Remove them from the relevant DB. No ? Bye
		if !VALID_URLS_MESSAGE.read().await.contains_key(&message_data.message_id
		                                                              .unwrap()) {
			if let Some(content) = message_data.message_content {
				if let Some(urls) = self.clone().extract_urls(content) {
					let builder = DbEntryBuilder::new().set_message_id(message_data.message_id.unwrap())
					                                   .clone().build();
					let db_table = match SubmissionType::get(message_data.channel_id) {
						SubmissionType::Removal => DbTable::Removed,
						SubmissionType::New => DbTable::Queue,
						_ => DbTable::Queue
					};
					let _ = DbOperations::new(vec![builder], self.service.clone(), db_table).delete().await;
				}
			}
		}
	}

	async fn reply(self, message_data: MessageData, in_wiki_vec: Vec<String>, removed_vec:
	Vec<DbEntry>, in_queue_vec:
 Vec<DbEntry>, valid_urls: Vec<DbEntry>) {z
		info!("Reply started");

		let delete_btn = Component::Button(Button {
			custom_id: Some("remove_message".to_owned()),
			disabled: false,
			label: Some("Delete Messages".to_string()),
			emoji: None,
			style: ButtonStyle::Danger,
			url: None,
			sku_id: None,
		});

		let partial_delete_btn = Component::Button(Button {
			custom_id: Some("partial_remove_message".to_owned()),
			disabled: false,
			label: Some("Remove Reply".to_string()),
			emoji: None,
			style: ButtonStyle::Danger,
			url: None,
			sku_id: None,
		});

		let valid_links_button = Component::Button(Button {
			custom_id: Some("valid_links_button".to_owned()),
			disabled: false,
			label: Some("Get Valid Links".to_string()),
			emoji: None,
			style: ButtonStyle::Secondary,
			url: None,
			sku_id: None
		});

		let cancel_deletion_button = Component::Button({ Button {
			custom_id: Some("cancel_deletion_button".to_string()),
			disabled: false,
			label: Some("Pause Auto-Deletion".to_string()),
			emoji: None,
			style: ButtonStyle::Secondary,
			url: None,
			sku_id: None,
		}});

		let footer = EmbedFooterBuilder::new("This message will be deleted in {} secs");

		let submission_type = SubmissionType::get(message_data.channel_id);

		let mut embed = EmbedBuilder::new().title(submission_type.get_title()).footer(footer);

		if !in_wiki_vec.is_empty() {
			let url_list = in_wiki_vec.iter().map(|u| format!("• {u}"))
				.collect::<Vec<String>>()
				.join("\n");
			let field = EmbedFieldBuilder::new(
				submission_type.get_wiki_field_title(), url_list
			).build();
			embed = embed.field(field);
		}

		if !removed_vec.is_empty() {
			let url_list = removed_vec.iter()
				.map(|entry| format!("• {} - https://discord.com/channels/{}/{}/{}",
					entry.clone().url.unwrap(),
					entry.guild_id.unwrap(),
					entry.channel_id.unwrap(),
					entry.message_id.unwrap()
				)).collect::<Vec<String>>().join("\n");
			let field = EmbedFieldBuilder::new(
				submission_type.get_removed_field_title(), url_list).build();
			embed = embed.field(field);
		}

		if !in_queue_vec.is_empty() {
			let url_list = in_queue_vec.iter().map(|entry| format!("• {} - https://discord\
			.com/channels/{}/{}/{}",
			entry.clone().url.unwrap(),
			entry.guild_id.unwrap(),
			entry.channel_id.unwrap(),
			entry.message_id.unwrap()))
				.collect::<Vec<String>>().join("\n");

			let field = EmbedFieldBuilder::new(
				submission_type.get_queue_field_title(), url_list).build();

			embed = embed.field(field);
		}

		let mut components: Vec<Component> = vec![cancel_deletion_button, delete_btn];


		if !valid_urls.is_empty() {
			components.push(valid_links_button);
		}

		let embed = embed.build();

		let twilight_channel_id: TwilightID<ChannelMarker> = TwilightID::new(message_data
			.channel_id);
		let twilight_message_id: TwilightID<MessageMarker> = TwilightID::new(message_data
			.message_id
			.unwrap());

		if submission_type == SubmissionType::Removal { components.push(partial_delete_btn); }

		let action_row = Component::ActionRow(ActionRow {
			components
		});

		if let Err(e) = self.service.http.create_message(twilight_channel_id).reply
		(twilight_message_id).embeds
		(&[embed]).components(&[action_row]).await {
			tracing::error!("{0} {e}", ErrorMessages::CreateMessage.as_ref())
		}
	}

    fn extract_urls(self, msg_content: String) -> Option<Vec<String>> {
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
                let cleaned_url = self.clone().clean_url(capture.as_str());
                found_urls.push(cleaned_url.to_string())
            }
        }
        found_urls.sort();
        found_urls.dedup();

       // info!("Valid URL(s) found: {found_urls:?}");

        Some(found_urls)
    }

	pub async fn fetch_wiki_urls(&self) {
		let request = reqwest::get("https://api.fmhy.net/single-page").await.unwrap().text()
			.await.unwrap();
		let parser = pulldown_cmark::Parser::new(&request);
		let mut url = String::new();
		let mut url_text = String::new();
		let mut in_link = false;
		let mut urls_vec: Vec<WikiUrlEntry> = Vec::new();

		for event in parser {
			match event {
				Event::Start(Tag::Link { dest_url, ..}) => {
					url = dest_url.to_string();
					url_text.clear();
					in_link = true;
				}
				Event::End(TagEnd::Link) => {
					if in_link {
						in_link = false;
						let wiki_url = self.clone().clean_url(&url).to_string();
						let name = url_text.clone();
						let wiki_db_entry = WikiUrlEntry { url: wiki_url, name };
						urls_vec.push(wiki_db_entry);
					}
				}
				#[allow(unused)]
				Event::Text(text) if in_link => {
					url_text.push_str(&text);
					continue
				}
				_ => {}
			}
		}
		let db_pool = &self.service.db_pool;
		DbOperations::insert_wiki_urls(db_pool.to_owned(), urls_vec).await.expect("Failed DB Operations");
	}

	pub fn clean_url(self, _url: &str) -> &str {
		_url.trim()
		    .trim_start_matches("https://")
		    .trim_start_matches("http://")
		    .trim_start_matches("www.")
		    .trim_end_matches('/')
	}
}
