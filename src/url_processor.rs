use crate::constant::{DEV_ADD_LINKS, DEV_DEAD_SITES, DEV_LINK_TESTING, DEV_REMOVE_SITES};
use crate::reply;
use crate::reply::UrlChannelReplyBuilder;
use crate::utils::clean_url;
use anyhow::{Error, Result};
use chrono::prelude::*;
use pulldown_cmark::{Event, Parser, Tag, TagEnd};
use regex::Regex;
use sqlx::{Error as SqlxError, PgPool, QueryBuilder, Row, query, raw_sql};
use std::str::FromStr;
use std::sync::Arc;
use strum::{AsRefStr, EnumString};
use tracing::instrument;
#[allow(unused_imports)]
use tracing::{debug, error, info, warn};
use twilight_http::Client;
use twilight_model::id::{
    Id,
    marker::{ChannelMarker, GuildMarker, MessageMarker, UserMarker},
};

#[derive(Debug)]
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

    pub fn removal_type(&self) -> String {
        match self {
            UrlStatus::Removed { removal_type, .. } => {
                removal_type.as_ref().clone().parse().unwrap()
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
#[allow(unused)]
#[derive(Debug)]
pub struct UrlProcessor {
    guild_id: i64,
    channel_id: i64,
    message_id: i64,
    author_id: i64,
    author_name: String,
    msg_content: String,
    db_pool: Arc<PgPool>,
    client: Arc<Client>,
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
        author_name: String,
        msg_content: String,
        db_pool: Arc<PgPool>,
        client: Arc<Client>,
    ) -> Self {
        Self {
            guild_id,
            channel_id,
            message_id,
            author_id,
            author_name,
            msg_content,
            db_pool,
            client,
        }
    }

    #[instrument]
    pub async fn process_submission_request(&self) {
        // TODO: check if url is in database
        // TODO: add the other chan ids

        let urls = self.validate_url();
        let mut wiki_dupe_vec: Vec<UrlRecord> = Vec::new();
        let mut removed_dupe_vec: Vec<UrlRecord> = Vec::new();
        let mut queue_dupe_vec: Vec<UrlRecord> = Vec::new();

        for url in urls.unwrap().iter() {
            if let Ok(Some(record)) = self.url_exists(url).await {
                match record.status.as_ref() {
                    "queue_urls" => {
                        queue_dupe_vec.push(record);
                    }
                    "wiki_urls" => {
                        wiki_dupe_vec.push(record);
                    }
                    "removed_urls" => {
                        removed_dupe_vec.push(record);
                    }
                    _ => {}
                }
            }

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
                DEV_DEAD_SITES => UrlStatus::Removed {
                    added_at: Utc::now(),
                    added_by: self.author_id,
                    submission_url,
                    submission_reason: "".to_string(),
                    removal_type: RemovalType::Dead,
                },
                _ => {
                    continue;
                }
            };
            let url_record = UrlRecord::new(None, (*url.to_owned()).parse().unwrap(), url_status);
            let _ = self.save_url_record(&url_record).await;
        }

        if !wiki_dupe_vec.is_empty() || !removed_dupe_vec.is_empty() || !queue_dupe_vec.is_empty() {
            let reply = UrlChannelReplyBuilder::new(&self.client)
                .channel(Id::new(self.channel_id as u64))
                .user(Id::new(self.author_id as u64))
                .message(Id::new(self.message_id as u64))
                .add_queue_urls(queue_dupe_vec)
                .add_removed_urls(removed_dupe_vec)
                .add_wiki_urls(wiki_dupe_vec)
                .build()
                .expect("Failed to build reply!");
            reply.send_reply().await;
        }
    }

    #[instrument]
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

    #[instrument]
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

    #[instrument]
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
                    let clean_url = clean_url(&url).to_string();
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
