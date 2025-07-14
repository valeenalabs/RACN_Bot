//use crate::discord_ids::DEV_ADD_LINKS;
use crate::database::{add_queued_url, is_in_queue};
use crate::discord_ids::DEV_ADD_LINKS;
use regex::Regex;
use sqlx::{Error, SqlitePool};
use std::string::String;
use std::sync::{Arc, LazyLock};
use twilight_http::Client as HttpClient;
use twilight_model::id::Id;
use twilight_model::id::marker::UserMarker;
use twilight_model::util::Timestamp;

static URL_REGEXES: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    vec![
        Regex::new(r"https?://\S{3,}").unwrap(), // Minimum 3 chars after
        // protocol
        Regex::new(r"(?i)\bwww\.[a-zA-Z0-9.-]+\.[a-z]{2,}\b").unwrap(),
        Regex::new(r"(?i)\b[a-zA-Z0-9.-]+\.[a-z]{2,}\b").unwrap(),
    ]
});

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct QueuedUrl {
    pub id: Option<i64>,
    pub url: String,
    pub added_by_user_id: String,
    pub added_at: Timestamp,
    pub in_testing: bool,
}

impl QueuedUrl {
    pub fn new(url: String, user_id: String, in_testing: bool) -> Self {
        Self {
            id: None,
            url,
            added_by_user_id: user_id,
            added_at: Timestamp::from_secs(chrono::Utc::now().timestamp()).unwrap(),
            in_testing,
        }
    }
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct WikiUrl {
    pub id: Option<i64>,
    pub url: String,
    pub name: String,
}

impl WikiUrl {
    pub fn new(url: String, name: String) -> Self {
        Self {
            id: None,
            url,
            name,
        }
    }
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct RemovedUrl {
    pub id: Option<i64>,
    pub url: String,
    pub reason: Option<String>,
    pub marked_removed_at: Timestamp,
    pub added_by_user_id: String,
    pub removal_type: RemovalType,
}

#[derive(Debug, Clone, sqlx::Type)]
#[sqlx(type_name = "TEXT")]
pub enum RemovalType {
    Dead,
    Removed,
    NsfwRemoved,
}

impl RemovedUrl {
    pub fn new(
        url: String,
        reason: Option<String>,
        user_id: String,
        removal_type: RemovalType,
    ) -> Self {
        Self {
            id: None,
            url,
            reason,
            marked_removed_at: Timestamp::from_secs(chrono::Utc::now().timestamp()).unwrap(),
            added_by_user_id: user_id,
            removal_type,
        }
    }
}

pub async fn url_processor(
    content: &str,
    user_id: Id<UserMarker>,
    pool: &SqlitePool,
    http: &HttpClient,
) -> Result<ProcessingResult, UrlVerificationError> {
    let urls = verify_link(content).ok_or(UrlVerificationError::NoValidUrls)?;

    let mut result = ProcessingResult::default();

    for url_str in urls {
        let submitted_url: String = clean_url(&url_str).parse().unwrap(); //let in_wiki =
        //let is_removed =

        match is_in_queue(&submitted_url, pool).await {
            Ok(true) => {
                let _ = http
                    .create_message(DEV_ADD_LINKS)
                    .content("URL already in queue!")
                    .await;
                println!("URL already in queue: {submitted_url}");
                result.duplicate_queue.push(submitted_url.to_string())
            }
            Ok(false) => {
                println!("URL {submitted_url} not in queue")
            }
            _ => {}
        }

        let queued_url = QueuedUrl::new(submitted_url.clone(), user_id.to_string(), false);

        match add_queued_url(pool, &queued_url).await {
            Ok(true) => {
                let _ = http
                    .create_message(DEV_ADD_LINKS)
                    .content("Added URL to queue: {submitted_url}")
                    .await
                    .is_ok();
                println!("Added URL to queue: {submitted_url}");
                result.added.push(submitted_url);
            }
            Ok(false) => {
                result.duplicate_queue.push(submitted_url);
            }
            _ => {}
        }
    }

    println!("{result:?}");
    Ok(result)
}

#[derive(Default, Debug)]
pub struct ProcessingResult {
    pub added: Vec<String>,
    pub duplicate_wiki: Vec<String>,
    pub duplicate_queue: Vec<String>,
}

#[derive(Debug)]
pub enum UrlVerificationError {
    NoValidUrls,
    Database(sqlx::Error),
}

pub fn verify_link(url: &str) -> Option<Vec<String>> {
    if !contains_url(url) {
        println!("Invalid URL: {url}");
        return None;
    }

    let mut found_urls: Vec<String> = Vec::new();
    for regex in URL_REGEXES.iter() {
        for capture in regex.find_iter(url.as_ref()) {
            let cleaned_url = clean_url(capture.as_str());
            found_urls.push(cleaned_url.to_string())
        }
    }
    found_urls.sort();
    found_urls.dedup();

    println!("Valid URL(s) found: {found_urls:?}");

    Some(found_urls)
}

fn contains_url(message: &str) -> bool {
    URL_REGEXES.iter().any(|regex| regex.is_match(message))
}

fn clean_url(_url: &str) -> &str {
    _url.trim()
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_start_matches("www.")
        .trim_end_matches('/')
}
