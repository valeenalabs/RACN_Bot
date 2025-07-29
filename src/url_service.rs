use crate::message_data::MessageData;
use std::sync::Arc;
use regex::Regex;
use tracing::log::info;
use twilight_model::channel::message::{Component, EmojiReactionType};
use twilight_model::channel::message::component::{ActionRow, Button, ButtonStyle};
use twilight_model::id::marker::{ChannelMarker, MessageMarker};
use twilight_model::id::Id as TwilightID;
use twilight_util::builder::embed::{EmbedBuilder, EmbedFieldBuilder};
use crate::db_operations::{Builder, DbEntry, DbEntryBuilder, DbOperations, DbTable};
use crate::db_operations::DbTable::Queue;
use crate::{db_operations, Service};
use crate::utils::{MessageProvider, SubmissionType};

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
		let urls = self.extract_urls(message_data.clone().message_content.unwrap_or_default());

		if urls.is_none() {
			return;
		}

		let mut in_wiki_vec: Vec<String> = Vec::new();
		let mut in_queue_vec: Vec<DbEntry> = Vec::new();
		let mut removed_vec: Vec<DbEntry> = Vec::new();
		let mut valid_urls_vec: Vec<DbEntry> = Vec::new();
		for url in urls.unwrap() {
			match DbOperations::find_url_entry(self.service.clone(), &url).await {
				Ok(Some((DbTable::Wiki, _))) => {
					info!("In Wiki: {}", url.clone());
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
						.set_user_id(message_data.user_id.unwrap_or_default())
						.set_message_id(message_data.message_id.unwrap_or_default())
						.set_guild_id(message_data.guild_id.unwrap_or_default())
						.clone().build();

					valid_urls_vec.push(db_entry);
					continue
				}
			}
		}

		if !in_wiki_vec.is_empty() || !in_queue_vec.is_empty() || !removed_vec.is_empty() {
			self.clone().reply(message_data.clone(), in_wiki_vec.clone(), removed_vec.clone(),
			                   in_queue_vec.clone())
			    .await;
		}

		if !valid_urls_vec.is_empty() {
			let _ = DbOperations::new(
				valid_urls_vec,
				self.clone().service,
				DbTable::Queue,
			).insert().await;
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


	async fn reply(self, message_data: MessageData, in_wiki_vec: Vec<String>, removed_vec:
	Vec<DbEntry>, in_queue_vec:
	Vec<DbEntry>) {

		let delete_btn = Component::ActionRow(ActionRow {
			components: Vec::from([Component::Button(Button {
				custom_id: Some("remove_message".to_owned()),
				disabled: false,
				label: None,
				emoji: Some(EmojiReactionType::Unicode { name: "❌".to_string() }),
				style: ButtonStyle::Primary,
				url: None,
				sku_id: None,
			})]),
		});

		let submission_type = SubmissionType::get(message_data.channel_id);

		let mut embed = EmbedBuilder::new().title(submission_type.get_title());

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

		let embed = embed.build();

		let twilight_channel_id: TwilightID::<ChannelMarker> = TwilightID::new(message_data
			.channel_id	as
			u64);
		let twilight_message_id: TwilightID::<MessageMarker> = TwilightID::new(message_data
			.message_id
			.unwrap() as u64);

		self.service.http.create_message(twilight_channel_id).reply(twilight_message_id).embeds
		(&[embed]).components(&[delete_btn]).await.expect("Failed to send reply!");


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
