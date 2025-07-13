use crate::database::{add_to_queue, is_in_queue, is_in_wiki};
use crate::discord_ids::DEV_ADD_LINKS;
use regex::Regex;
use sqlx::{Row, SqlitePool};
use std::string::String;
use std::sync::Arc;
use std::sync::{LazyLock, Mutex};
use twilight_http::Client as HttpClient;
use twilight_model::gateway::payload::incoming::MessageCreate;
use twilight_model::id::Id;
use twilight_model::user::User;
use twilight_model::util::Timestamp;
use twilight_model::guild::audit_log::AuditLogChange::ChannelId;
use twilight_model::id::AnonymizableId::Id;
use twilight_model::id::marker::ChannelMarker;
use twilight_util::builder::embed::{EmbedBuilder, EmbedFieldBuilder};

#[derive(Debug)]
struct WikiUrl {
	url: String
}

#[derive(Debug)]
struct UrlQueue {
	url: String,
	submitter: Id<User>,
	date: Timestamp
}

#[derive(Debug)]
struct RemoveSitesUrl {
	url: String,
	submitter: Id<User>,
	date: Timestamp,
	reason: String
}

static IN_QUEUE_VEC: Mutex<Vec<String>> = Mutex::new(Vec::new());
static IN_WIKI_VEC: Mutex<Vec<String>> = Mutex::new(Vec::new());
//static DEAD_SITES_VEC: Mutex<Vec<String>> = Mutex::new(Vec::new());
static URL_REGEXES: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    vec![
        Regex::new(r"https?://\S{3,}").unwrap(), // Minimum 3 chars after
        // protocol
        Regex::new(r"(?i)\bwww\.[a-zA-Z0-9.-]+\.[a-z]{2,}\b").unwrap(),
        Regex::new(r"(?i)\b[a-zA-Z0-9.-]+\.[a-z]{2,}\b").unwrap(),
    ]
});

pub async fn link_verification(
    msg: Box<MessageCreate>,
    http: Arc<HttpClient>,
    pool: Arc<SqlitePool>,
) {
    let valid_urls = verify_link(&msg.content);

    if msg.channel_id == DEV_ADD_LINKS {}

    if let Some(urls) = valid_urls {
        let mut final_urls: Vec<String> = Vec::new();
        let mut dupe_wiki_urls: Vec<String> = Vec::new();
        let mut dupe_queue_urls: Vec<String> = Vec::new();

        for submitted_url in urls.iter() {
            if is_in_wiki(&pool, submitted_url).await.is_ok() {
                dupe_wiki_urls.push(submitted_url.to_string());
                continue;
            }

            // Check if URL is already in queue
            if is_in_queue(&pool, submitted_url).await.is_ok() {
                dupe_queue_urls.push(submitted_url.to_string());
                continue;
            }

            // Add to queue and final urls
            let user_id = msg.author.id.to_string();
            if add_to_queue(&pool, submitted_url, Some(&user_id))
                .await
                .is_ok()
            {
                final_urls.push(submitted_url.to_string())
            }
        }
    }
}

async fn add_links_process(pool: &SqlitePool) {}

//

/* pub async fn old_link_verification(
    msg: Box<MessageCreate>,
    _http: Arc<HttpClient>,
    _pool: Arc<SqlitePool>,
) {
    if !IN_QUEUE_VEC
        .lock()
        .unwrap()
        .contains(&"fmhy.net".to_string())
    {
        IN_QUEUE_VEC.lock().unwrap().push("fmhy.net".to_string());
    }
    let valid_urls = verify_link(&msg.content);
    let mut final_urls: Vec<String> = Vec::new();
    let mut dupe_wiki_urls: Vec<String> = Vec::new();
    let mut dupe_queue_urls: Vec<String> = Vec::new();
    //let author_id = msg.re
    if valid_urls.is_some() {
        for submitted_url in valid_urls.unwrap().iter() {
            for in_wiki_url in IN_WIKI_VEC.lock().unwrap().iter() {
                if submitted_url == in_wiki_url {
                    dupe_wiki_urls.push(submitted_url.to_string());
                    continue;
                }
            }

            for in_queue_url in IN_QUEUE_VEC.lock().unwrap().iter() {
                if dupe_wiki_urls.contains(submitted_url) {
                    continue;
                }
                if submitted_url == in_queue_url {
                    dupe_queue_urls.push(submitted_url.to_string());
                    continue;
                }

                IN_QUEUE_VEC.lock().unwrap().push(submitted_url.to_string());
                final_urls.push(submitted_url.to_string());
            }
        }
    }

    if !dupe_queue_urls.is_empty() {
        let embed = EmbedBuilder::new()
            .title("URLs already in queues")
            .field(EmbedFieldBuilder::new(
                "URLS",
                dupe_queue_urls.join("\n").to_string(),
            ))
            .validate()
            .expect("REASON")
            .build();

        _http
            .create_message(msg.channel_id)
            .embeds(&vec![embed])
            .await
            .expect("TODO: panic message");
    }

    //if !dupe_wiki_urls.is_empty() {}
}*/

pub fn verify_link(url: &str) -> Option<Vec<String>> {
    if !contains_url(url) {
        println!("Invalid URL: {url}");
        return None;
    }

    let mut found_urls: Vec<String> = Vec::new();
    for regex in URL_REGEXES.iter() {
        for capture in regex.find_iter(url.as_ref()) {
            found_urls.push(capture.as_str().to_string())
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

fn url_matches(_url1: &str, _url2: &str) -> bool {
    let url1_cleaned = clean_url(_url1);
    let url2_cleaned = clean_url(_url2);

    url1_cleaned == url2_cleaned
}
