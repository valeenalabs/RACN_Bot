use crate::constant::{DEV_ADD_LINKS, DEV_DEAD_SITES, DEV_LINK_TESTING, DEV_REMOVE_SITES};
use crate::utils::clean_url;
use anyhow::{Error, Result};
use chrono::prelude::*;
use pulldown_cmark::{Event, Parser, Tag, TagEnd};
use sqlx::{Error as SqlxError, PgPool, Row, query};
use std::str::FromStr;
use std::sync::Arc;
use strum::{AsRefStr, EnumString};
#[allow(unused_imports)]
use tracing::{debug, error, info, warn};
use twilight_model::id::{
    Id,
    marker::{ChannelMarker, GuildMarker, MessageMarker, UserMarker},
};
use regex::Regex;
use twilight_http::Client;


pub struct UrlRecord {
    pub id: Option<i64>, // For database operations
    pub url: String,     // Bare URL
    pub status: UrlStatus,
}

impl UrlRecord {
    fn new(id: Option<i64>, url: String, status: UrlStatus) -> Self {
        Self { id, url, status }
    }
}

#[derive(Debug, Clone, Default, PartialEq, EnumString)]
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
#[allow(unused)]
pub struct UrlProcessor {
    guild_id: i64,
    channel_id: i64,
    message_id: i64,
    author_id: i64,
    author_name: String,
    msg_content: String,
    db_pool: Arc<PgPool>,
	client: Arc<Client>
}

#[allow(clippy::too_many_arguments)]
// this method will receive:
// url (already checked by the eventhandler)
//  relevant msg data
impl UrlProcessor {
	pub fn new(
		guild_id: i64,
		channel_id: i64,
		message_id: i64,
		author_id: i64,
		author_name:
		String,
		msg_content: String,
		db_pool: Arc<PgPool>,
		client: Arc<Client>
	) -> Self {
		Self {
			guild_id,
			channel_id,
			message_id,
			author_id,
			author_name,
			msg_content,
			db_pool,
			client
		}
	}

    pub async fn process_submission_request(&self) {
        // TODO: check if url is in database
        // TODO: add the other chan ids

	    let urls = self.validate_url();
        let mut url_record_vec: Vec<UrlRecord> = Vec::new();
        for url in urls.unwrap().iter() {
	            let submission_url = format!(
	                "https://discord\
			.com/channels/{}/{}/{}",
	                &self.guild_id, &self.channel_id, &self.message_id
	            );

	            // TODO: add the other channels
	            let url_status: UrlStatus = match self.channel_id {
	                DEV_ADD_LINKS => UrlStatus::InQueue {
	                    added_at: Utc::now(),
	                    added_by: self.author_id,
	                    submission_url,
	                },
	                DEV_REMOVE_SITES => UrlStatus::Removed {
	                    added_at: Utc::now(),
	                    added_by: self.author_id,
	                    submission_url,
	                    submission_reason: "".to_string(),
	                    removal_type: RemovalType::Removed,
	                },
	                DEV_DEAD_SITES => {
		                UrlStatus::Removed {
			                added_at: Utc::now(),
			                added_by: self.author_id,
			                submission_url,
			                submission_reason: "".to_string(),
			                removal_type: RemovalType::Dead,
		                }
	                },
	                _ => {
	                    continue;
	                }
	            };
	            let url_record = UrlRecord::new(None, (*url.to_owned()).parse().unwrap(), url_status);
	            url_record_vec.push(url_record);
             }
    }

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
				let cleaned_url = clean_url(capture.as_str());
				found_urls.push(cleaned_url.to_string())
			}
		}
		found_urls.sort();
		found_urls.dedup();

		info!("Valid URL(s) found: {found_urls:?}");

		Some(found_urls)
	}

    async fn url_exists(&self, url: &str) -> Result<Option<UrlRecord>, Error> {
        let queue_result = sqlx::query(
            "SELECT id, url, added_at, added_by, submission_url FROM queue_urls WHERE url = $1",
        )
        .bind(url)
        .fetch_optional(&*self.db_pool)
        .await?;

        if let Some(row) = queue_result {
            return Ok(Some(UrlRecord::new(
                row.get("id"),
                row.get("url"),
                UrlStatus::InQueue {
                    added_at: row.get("added_at"),
                    added_by: row.get("added_by"),
                    submission_url: row.get("submission_url"),
                },
            )));
        }

        let wiki_result = sqlx::query("SELECT id, url, name FROM wiki_urls WHERE url = $1")
            .bind(url)
            .fetch_optional(&*self.db_pool)
            .await?;

        if let Some(row) = wiki_result {
            return Ok(Some(UrlRecord::new(
                row.get("id"),
                row.get("url"),
                UrlStatus::InWiki {
                    name: row.get("name"),
                },
            )));
        }

        let removed_result = sqlx::query(
            "SELECT id, url, added_at, added_by, submission_reason,
       removal_type WHERE url = $1",
        )
        .bind(url)
        .fetch_optional(&*self.db_pool)
        .await?;

        if let Some(row) = removed_result {
            let removal_type_str: String = row.get("removal_type");
            return Ok(Some(UrlRecord::new(
                row.get("id"),
                row.get("url"),
                UrlStatus::Removed {
                    added_at: row.get("added_at"),
                    added_by: row.get("added_by"),
                    submission_url: row.get("submission_url"),
                    submission_reason: row.get("submission_reason"),
                    removal_type: RemovalType::from_str(&removal_type_str).unwrap_or_default(),
                },
            )));
        }
        Ok(None)
    }

    async fn save_url_record(&self, record: &UrlRecord) -> Result<(), SqlxError> {
        match &record.status {
            UrlStatus::InQueue {
                added_at,
                added_by,
                submission_url,
            } => {
                sqlx::query(
                    "INSERT INTO queue_urls(url, added_at, added_by, submission_url) \
				VALUES  ($1, $2, $3, $4)",
                )
                .bind(&record.url)
                .bind(added_at)
                .bind(added_by)
                .bind(submission_url)
                .execute(&*self.db_pool)
                .await?;
            }

            UrlStatus::Removed {
                added_at,
                added_by,
                submission_url,
                submission_reason,
                removal_type,
            } => {
                query(
                    "INSERT INTO removed_urls (url, added_at, added_by, submission_url, \
				submission_reason, removal_type) VALUES ($1, $2, $3, $4, $5, $6)",
                )
                .bind(&record.url)
                .bind(added_at)
                .bind(added_by)
                .bind(submission_url)
                .bind(submission_reason)
                .bind(removal_type.as_ref().to_string())
                .execute(&*self.db_pool)
                .await?;
            }
            UrlStatus::InWiki { name } => {
                query("INSERT INTO wiki_urls (url, name) VALUES ($1, $2)")
                    .bind(&record.url)
                    .bind(name)
                    .execute(&*self.db_pool)
                    .await?;
            }
            UrlStatus::None => {
                drop(SqlxError::RowNotFound);
            }
        }
        Ok(())
    }

    async fn reply(&self) {}
}

pub async fn pull_wiki_urls(db_pool: Arc<PgPool>) -> Result<()> {
	let file = reqwest::get("https://api.fmhy.net/single-page")
		.await?
		.text()
		.await?;
	let parser = Parser::new(&file);
	let mut url = String::new();
	let mut url_text = String::new();
	let mut in_link = false;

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
					let clean_url = clean_url(&url).to_string();
					let name = url_text.clone();
					query("INSERT INTO wiki_urls (url, name) VALUES ($1, $2)")
						.bind(clean_url)
						.bind(name)
						.execute(&*db_pool).await?;
				}
			}
			Event::Text(text) if in_link => {
				url_text.push_str(&text);
			}
			_ => {}
		}
	}
	Ok(())
}
