use crate::database::DbOperations;
use crate::discord_ids::*;
use crate::utils;
use chrono::prelude::*;
use regex::Regex;
use sqlx::SqlitePool;
use std::string::String;
use std::sync::Arc;
use tracing::{Level, event};
use twilight_http::Client as HttpClient;
use twilight_model::id::Id;
use twilight_model::id::marker::{ChannelMarker, GuildMarker, UserMarker};

#[allow(unused)]
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct QueuedUrl {
    pub id: Option<i64>,
    pub url: String,
    pub added_by_user_id: String,
    pub added_at: DateTime<Utc>,
	pub in_testing: bool,
}

impl QueuedUrl {
	pub fn new(url: String, added_by_user_id: String, added_at: DateTime<Utc>, in_testing: bool) -> Self {
        Self {
            id: None,
            url,
            added_by_user_id,
            added_at,
            in_testing,
        }
    }
}

#[allow(unused)]
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct WikiUrl {
    pub id: Option<i64>,
    pub url: String,
    pub name: String,
}

#[allow(unused)]
impl WikiUrl {
    pub fn new(url: String, name: String) -> Self {
        Self {
            id: None,
            url,
            name,
        }
    }
}

#[allow(unused)]
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct RemovedUrl {
    pub id: Option<i64>,
    pub url: String,
    pub reason: Option<String>,
    pub added_at: DateTime<Utc>,
    pub added_by_user_id: String,
    pub removal_type: RemovalType,
}

#[allow(unused)]
#[derive(Debug, Clone, sqlx::Type)]
#[sqlx(type_name = "TEXT")]
pub enum RemovalType {
    Dead,
    Removed,
    NsfwRemoved,
}

#[allow(unused)]
impl RemovedUrl {
    pub fn new(
        url: String,
        reason: Option<String>,
        added_at: DateTime<Utc>,
        added_by_user_id: String,
        removal_type: RemovalType,
    ) -> Self {
        Self {
            id: None,
            url,
            reason,
            added_at,
            added_by_user_id,
            removal_type,
        }
    }
}

#[allow(unused)]
#[derive(Default, Debug)]
pub struct ProcessingResult {
    pub added: Vec<QueuedUrl>,
    pub duplicate_wiki: Vec<WikiUrl>,
    pub duplicate_removed: Vec<RemovedUrl>,
    pub duplicate_queue: Vec<QueuedUrl>,
}

#[allow(unused)]
#[derive(Debug)]
pub enum UrlVerificationError {
    NoValidUrls,
    Database(sqlx::Error),
}

#[allow(unused)]
#[derive(Debug)]
pub struct UrlProcessor {
    msg_content: String,
    channel: Id<ChannelMarker>,
    user: Id<UserMarker>,
    guild: Option<Id<GuildMarker>>,
    pool: Arc<SqlitePool>,
    client: Arc<HttpClient>,
}

#[allow(unused)]
impl UrlProcessor {
    pub fn new(
        msg_content: String,
        channel: Id<ChannelMarker>,
        user: Id<UserMarker>,
        guild: Option<Id<GuildMarker>>,
        pool: Arc<SqlitePool>,
        client: Arc<HttpClient>,
    ) -> Self {
        Self {
            msg_content,
            channel,
            user,
            guild,
            pool,
            client,
        }
    }

    pub async fn triage(&self) {
        let valid_urls = Self::url_validation(self).await;

        match Some(&valid_urls).is_some() {
            true => {
                if self.channel == DEV_ADD_LINKS {
                    self.new_url_submission(&valid_urls.unwrap().to_vec());
                } else if self.channel == DEV_DEAD_SITES {
                    todo!()
                } else if self.channel == DEV_REMOVE_SITES {
                    todo!()
                }
            }
            false => {}
            _ => todo!(),
        }
    }
	// Called by triage when there's a new url submitted
    async fn new_url_submission(&self, url_vec: &[String]) {
	    let mut result = ProcessingResult::default();
	    for url in url_vec {
		    let in_queue = self.get_from_queue(url.to_string()).await;
		    let in_wiki = self.get_from_wiki(url.to_string()).await;
		    let is_removed = self.get_from_removed(url.to_string()).await;

		    if in_queue.is_some() {
			    event!(Level::DEBUG, "Flagged URL as already in queue: {url}");
			    result.duplicate_queue.push(in_queue.unwrap());
			    continue
		    } else if in_wiki.is_some() {
			    event!(Level::DEBUG, "Flagged URL as already in wiki: {url}");
			    result.duplicate_wiki.push(in_wiki.unwrap());
			    continue
		    } else if is_removed.is_some() {
			    event!(Level::DEBUG, "Flagged URL as already removed: {url}");
			    result.duplicate_removed.push(is_removed.unwrap());
			    continue
		    }

		    let queue_url = QueuedUrl::new(
			    url.to_string(),
			    self.user.to_string(),
			    Utc::now(),
			    false,
		    );

		    event!(Level::DEBUG, "URL added to queue: {url}");
		    result.added.push(queue_url);
	    }
    }

	// Used to verify if the url is in queue
    async fn get_from_queue(&self, url: String) -> Option<QueuedUrl> {
        let db = DbOperations::new(&self.pool, Some(url));
		match DbOperations::get_from_queue(&db).await {
				Ok(url) => url,
				Ok(None) => None,
				Err(e) => {
					event!(Level::ERROR, "Db error: {e}");
					None
				}
			}
		}

    // Used to verify if the url is in the wiki
    async fn get_from_wiki(&self, url: String) -> Option<WikiUrl> {
        let db = DbOperations::new(&self.pool, Some(url));
	    match DbOperations::get_from_wiki(&db).await {
		    Ok(url) => url,
		    Ok(None) => None,
		    Err(e) => {
			    event!(Level::ERROR, "Db error: {e}");
			    None
		    }
	    }
    }
    // Used to verify is the url was removed before
    async fn get_from_removed(&self, url: String) -> Option<RemovedUrl> {
        let db = DbOperations::new(&self.pool, Some(url));
	    match DbOperations::get_from_removed(&db).await {
		    Ok(url) => url,
		    Ok(None) => None,
		    Err(e) => {
			    event!(Level::ERROR, "Db error: {e}");
			    None
		    }
	    }
    }

    // Method to check and retrieve URLs inside a message
    async fn url_validation(&self) -> Option<Vec<String>> {
        let url_regexes = [Regex::new(r"https?://\S{3,}").unwrap(), // Minimum 3 chars after
            // protocol
            Regex::new(r"(?i)\bwww\.[a-zA-Z0-9.-]+\.[a-z]{2,}\b").unwrap(),
            Regex::new(r"(?i)\b[a-zA-Z0-9.-]+\.[a-z]{2,}\b").unwrap()];

        if !url_regexes.iter().any(|regex| regex.is_match(&self.msg_content)) {
            event!(Level::DEBUG, "Invalid URLs in message: \n{}", self.msg_content);
            return None;
        }

        let mut found_urls: Vec<String> = Vec::new();

        for regex in url_regexes.iter() {
            for capture in regex.find_iter(self.msg_content.as_ref()) {
                let cleaned_url = utils::clean_url(capture.as_str());
                found_urls.push(cleaned_url.to_string())
            }
        }
        found_urls.sort();
        found_urls.dedup();

        println!("Valid URL(s) found: {found_urls:?}");

        Some(found_urls)
    }
}
