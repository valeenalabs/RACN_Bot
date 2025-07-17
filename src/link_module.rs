use crate::database::DbOperations;
use crate::discord_ids::*;
use crate::url_channel_interactions::reply::UrlChannelReplyBuilder;
use crate::utils;
use crate::wiki_url::WikiUrlProcessor;
use chrono::prelude::*;
use regex::Regex;
use sqlx::SqlitePool;
use std::string::String;
use std::sync::Arc;
#[allow(unused_imports)]
use tracing::*;
use twilight_http::Client as HttpClient;
use twilight_model::id::Id;
use twilight_model::id::marker::{ChannelMarker, GuildMarker, MessageMarker, UserMarker};

#[allow(unused)]
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct QueuedUrl {
    pub id: Option<i64>,
    pub url: String,
    pub added_at: DateTime<Utc>,
    pub added_by_user_id: String,
    pub in_testing: bool,
}

impl QueuedUrl {
    pub fn new(
        id: Option<i64>,
        url: String,
        added_at: DateTime<Utc>,
        added_by_user_id: String,
        in_testing: bool,
    ) -> Self {
        Self {
            id,
            url,
            added_at,
            added_by_user_id,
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
    pub fn new(id: Option<i64>, url: String, name: String) -> Self {
        Self { id, url, name }
    }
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
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct RemovedUrl {
    pub id: Option<i64>,
    pub url: String,
    pub added_at: DateTime<Utc>,
    pub added_by_user_id: String,
    pub removal_type: RemovalType,
    pub reason: Option<String>,
}

#[allow(unused)]
impl RemovedUrl {
    pub fn new(
        id: Option<i64>,
        url: String,
        added_at: DateTime<Utc>,
        added_by_user_id: String,
        removal_type: RemovalType,
        reason: Option<String>,
    ) -> Self {
        Self {
            id,
            url,
            added_at,
            added_by_user_id,
            removal_type,
            reason,
        }
    }
}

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
    msg_id: Id<MessageMarker>,
    channel: Id<ChannelMarker>,
    user: Id<UserMarker>,
    guild: Id<GuildMarker>,
    pool: Arc<SqlitePool>,
    client: Arc<HttpClient>,
}

#[allow(unused)]
impl UrlProcessor {
    pub fn new(
        msg_content: String,
        msg_id: Id<MessageMarker>,
        channel: Id<ChannelMarker>,
        user: Id<UserMarker>,
        guild: Id<GuildMarker>,
        pool: Arc<SqlitePool>,
        client: Arc<HttpClient>,
    ) -> Self {
        Self {
            msg_content,
            msg_id,
            channel,
            user,
            guild,
            pool,
            client,
        }
    }

    pub async fn triage(&self) {
        let valid_urls = Self::url_validation(self).await;
        if valid_urls.is_some() {
            if self.channel == DEV_ADD_LINKS {
                self.new_url_submission(&valid_urls.unwrap()).await;
            } else if self.channel == DEV_REMOVE_SITES || self.channel == DEV_DEAD_SITES {
                todo!()
            }
        }
    }

    // Called by triage when there's a new url submitted
    async fn new_url_submission(&self, url_vec: &[String]) {
        let mut result = ProcessingResult::default();
        for url in url_vec {
            let in_queue = self.get_from_queue(url.to_string()).await;
            let in_wiki = self.get_from_wiki(url.to_string()).await;
            let is_removed = self.get_from_removed(url.to_string()).await;
            info!("Processing URL: {url}");
            info!("in_queue var: {}", in_queue.is_some());
            info!("in_wiki var: {}", in_wiki.is_some());
            info!("is_removed var: {}", is_removed.is_some());

            if in_queue.is_some() {
                info!("Flagged URL as already in queue: {url}");
                result.duplicate_queue.push(in_queue.unwrap());
                continue;
            } else if in_wiki.is_some() {
                info!("Flagged URL as already in wiki: {url}");
                result.duplicate_wiki.push(in_wiki.unwrap());
                continue;
            } else if is_removed.is_some() {
                info!("Flagged URL as already removed: {url}");
                result.duplicate_removed.push(is_removed.unwrap());
                continue;
            }

            let queue_url = QueuedUrl::new(
                None,
                url.to_string(),
                Utc::now(),
                self.user.to_string(),
                false,
            );

            info!("URL added to queue: {url}");
            result.added.push(queue_url.clone());
            self.add_to_queue(&queue_url).await;
        }

        if !result.duplicate_queue.is_empty()
            || !result.duplicate_wiki.is_empty()
            || !result.duplicate_removed.is_empty()
        {
            let reply = UrlChannelReplyBuilder::new(&self.client)
                .channel(self.channel)
                .user(self.user)
                .message(self.msg_id)
                .add_queue_urls(result.duplicate_queue)
                .add_removed_urls(result.duplicate_removed)
                .add_wiki_urls(result.duplicate_wiki)
                .build()
                .expect("Failed to build reply!");

            reply.send_reply().await;
        }
    }

    // Used to verify if the url is in queue
    async fn get_from_queue(&self, url: String) -> Option<QueuedUrl> {
        info!("Verifying queue for URL: {url}");
        let db = DbOperations::new(&self.pool, Some(url));
        match db.get_from_queue().await {
            Ok(url) => url,
            Ok(None) => None,
            Err(e) => {
                event!(Level::ERROR, "Db error (queue): {e:?}");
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
                event!(Level::ERROR, "Db error (wiki): {e:?}");
                None
            }
        }
    }

    // Used to verify is the url was removed before
    async fn get_from_removed(&self, url: String) -> Option<RemovedUrl> {
        let db = DbOperations::new(&self.pool, Some(url));
        match db.get_from_removed().await {
            Ok(url) => url,
            Ok(None) => None,
            Err(e) => {
                event!(Level::ERROR, "Db error (removed): {e:?}");
                None
            }
        }
    }

    async fn add_to_queue(&self, queued_url: &QueuedUrl) {
        let db = DbOperations::new(&self.pool, None);
        match db.add_queued_url(queued_url).await {
            Ok(true) => {
                info!("Successfully added {} to the queue!", queued_url.url);
            }
            Ok(false) => {
                warn!("{} wasn't added to the queue!", queued_url.url);
            }
            Err(e) => {
                event!(Level::ERROR, "Db error: {e:?}");
            }
        }
    }

    // Method to check and retrieve URLs inside a message
    async fn url_validation(&self) -> Option<Vec<String>> {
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
                let cleaned_url = utils::clean_url(capture.as_str());
                found_urls.push(cleaned_url.to_string())
            }
        }
        found_urls.sort();
        found_urls.dedup();

        info!("Valid URL(s) found: {found_urls:?}");

        Some(found_urls)
    }

    pub async fn process_wiki_urls(pool: &SqlitePool) {
        match WikiUrlProcessor::pull_wiki_urls().await {
            Ok(wiki_urls_vec) => {
                let db = DbOperations::new(pool, None);
                match db.add_wiki_urls(&wiki_urls_vec).await {
                    Ok(rows_affected) => {
                        info!("Total rows affected: {}", rows_affected)
                    }
                    Err(e) => {
                        error!("Eror during DB operations: {:?}", e);
                    }
                }
            }
            Err(e) => {
                error!("Error pulling wiki URLs: {:?}", e);
            }
        }
    }
}
