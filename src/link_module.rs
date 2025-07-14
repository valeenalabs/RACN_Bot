use crate::database::{add_queued_url, is_in_queue};
#[allow(unused_imports)]
use crate::discord_ids::*;
use regex::Regex;
use sqlx::SqlitePool;
use std::ptr::fn_addr_eq;
use std::string::String;
use std::sync::LazyLock;
use twilight_http::Client as HttpClient;
use twilight_http::request::channel::reaction::RequestReactionType;
use twilight_model::channel::message::EmojiReactionType;
#[allow(unused_imports)]
use twilight_model::channel::message::{
    MessageFlags,
    component::{ActionRow, Button, ButtonStyle, Component},
};
use twilight_model::gateway::payload::incoming::MessageCreate;
use twilight_model::util::Timestamp;
#[allow(unused_imports)]
use twilight_util::builder::{
    InteractionResponseDataBuilder,
    embed::{EmbedAuthorBuilder, EmbedBuilder, EmbedFieldBuilder, EmbedFooterBuilder},
};

static URL_REGEXES: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    vec![
        Regex::new(r"https?://\S{3,}").unwrap(), // Minimum 3 chars after
        // protocol
        Regex::new(r"(?i)\bwww\.[a-zA-Z0-9.-]+\.[a-z]{2,}\b").unwrap(),
        Regex::new(r"(?i)\b[a-zA-Z0-9.-]+\.[a-z]{2,}\b").unwrap(),
    ]
});

#[allow(unused)]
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

#[allow(unused)]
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

#[allow(unused)]
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct RemovedUrl {
    pub id: Option<i64>,
    pub url: String,
    pub reason: Option<String>,
    pub marked_removed_at: Timestamp,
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
    msg: &MessageCreate,
    pool: &SqlitePool,
    http: &HttpClient,
) -> Result<ProcessingResult, UrlVerificationError> {
    let urls = verify_link(&msg.content).ok_or(UrlVerificationError::NoValidUrls)?;

    let mut result = ProcessingResult::default();

    for url_str in urls {
        let submitted_url: String = clean_url(&url_str).parse().unwrap(); //let in_wiki =
        //let is_removed =

        match is_in_queue(&submitted_url, pool).await {
            Ok(true) => {
                println!("URL already in queue: {submitted_url}");
                result.duplicate_queue.push(submitted_url.to_string())
            }
            Ok(false) => {
                println!("URL {submitted_url} not in queue")
            }
            _ => {}
        }

        let queued_url = QueuedUrl::new(submitted_url.clone(), msg.author.id.to_string(), false);

        if let Ok(true) = add_queued_url(pool, &queued_url).await {
            let _ = http
                .create_reaction(
                    msg.channel_id,
                    msg.id,
                    &RequestReactionType::Unicode { name: "✅" },
                )
                .await;
            println!("Added URL to queue: {submitted_url}");
            result.added.push(submitted_url);
        }
    }

    if result.added.is_empty() || !result.duplicate_queue.is_empty() {
        let urls = result.duplicate_queue.join("\n");
        let emoji = EmojiReactionType::Unicode {
            name: "❌".to_string(),
        };
        let embed = EmbedBuilder::new()
            .title("Warning!")
            .field(EmbedFieldBuilder::new("URL(S) already in queue:", urls))
            .footer(EmbedFooterBuilder::new("Press 'X' to remove this message"))
            .build();

        let remove_button = Component::ActionRow(ActionRow {
            components: Vec::from([Component::Button(Button {
                style: ButtonStyle::Primary,
                emoji: Option::from(emoji),
                label: None,
                custom_id: Some("remove_message".to_string()),
                url: None,
                disabled: false,
                sku_id: None,
            })]),
        });

        let _ = http
            .create_message(DEV_ADD_LINKS)
            .embeds(&vec![embed])
            .components(&[remove_button])
            .await;
    }

    Ok(result)
}

#[allow(unused)]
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
