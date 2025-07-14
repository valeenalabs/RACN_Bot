//use crate::discord_ids::DEV_ADD_LINKS;
use regex::Regex;
use std::string::String;
use std::sync::LazyLock;
use twilight_model::gateway::presence::UserOrId;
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
    pub added_by_user_id: Id<UserMarker>,
    pub added_at: Timestamp,
    pub in_testing: bool,
}

impl QueuedUrl {
    pub fn new(url: String, user_id: Id<UserMarker>, in_testing: bool) -> Self {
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
    pub added_by_user_id: Id<UserMarker>,
    pub removal_type: RemovalType,
}

#[derive(Debug, Clone, sqlx::Type)]
#[sqlx(type_name = "TEXT")]
enum RemovalType {
    Dead,
    Removed,
    NsfwRemoved,
}

impl RemovedUrl {
    pub fn new(
        url: String,
        reason: Option<String>,
        user_id: Id<UserMarker>,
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

/*pub async fn link_verification(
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
    }*/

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
