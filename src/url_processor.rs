use std::{
	collections::HashMap,
	str::{FromStr},
	sync::Arc,
};
#[allow(unused_imports)]
use crate::{
		constant::ids::channels,
		reply::UrlChannelReplyBuilder,
};
use anyhow::{Result};
use chrono::prelude::*;
use pulldown_cmark::{Event, Parser, Tag, TagEnd};
use regex::Regex;
use sqlx::{Error as SqlxError, PgPool, QueryBuilder, Row, query, raw_sql};
use strum::{AsRefStr, EnumString};
#[allow(unused_imports)]
use tracing::{instrument, debug, error, info, warn};
use twilight_http::Client;
#[allow(unused_imports)]
use twilight_model::id::{
    Id,
    marker::{ChannelMarker, GuildMarker, MessageMarker, UserMarker},
};

#[derive(Debug)]
pub struct UrlRecord {
    pub id: Option<i64>, // For database operations
    pub url: Vec<String>,     // Bare URL
    pub status: UrlStatus,
}

impl UrlRecord {
    fn new(id: Option<i64>, url: &[String], status: UrlStatus) -> Self {
        Self { id, url: url.to_vec(), status }
    }

}

impl Clone for UrlRecord {
	fn clone(&self) -> Self {
		Self {
			id: self.id,
			url: self.url.clone(),
			status: self.status.clone(),
		}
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

	#[allow(unused)]
    pub fn removal_type(&self) -> String {
        match self {
            UrlStatus::Removed { removal_type, .. } => {
                removal_type.as_ref().parse().unwrap()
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

	// The submission process begins here
    #[instrument(level = "debug")]
    pub async fn process_submission_request(&self) {
       let urls = match self.validate_url() {
	       Some(urls) => urls,
	       None => return,
       };

       // Batch check for existing URLs
	    let urls_in_db = &self.url_in_db(&*urls).await;
	    let existing_urls = match urls_in_db {
		    Ok(existing) => existing,
		    Err(e) => {
			    error!("Failed to check existing URLs: {e:?}");
			    return;
		    }
	    };

	    // Separate existing URLs by type
	    let mut wiki_dupe_vec: Vec<UrlRecord> = Vec::new();
	    let mut removed_dupe_vec: Vec<UrlRecord> = Vec::new();
	    let mut queue_dupe_vec: Vec<UrlRecord> = Vec::new();
	    let mut new_urls: Vec<String> = Vec::new();

		// Pattern check for the relevant status
	    for url in urls {
		    if let Some(record) = existing_urls.get(&url) {
			    match record.status.as_ref() {
				    "queue_urls" => queue_dupe_vec.push(record.clone()),
				    "wiki_urls" => wiki_dupe_vec.push(record.clone()),
				    "removed_urls" => removed_dupe_vec.push(record.clone()),
				    _ => {}
			    }
		    } else {
			    new_urls.push(url);
		    }
	    }

	    // Batch process new URLs
	    if !new_urls.is_empty() {
		    if let Err(e) = &self.batch_save_urls(&new_urls).await {
			    error!("Failed to save URLs: {e:?}");
		    }
	    }

		// If the one of the 'dupe' vectors contains any data, it will send a reply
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

	#[instrument(level = "debug")]
	async fn batch_save_urls(&self, urls: &[String]) -> Result<(), SqlxError> {
		if urls.is_empty() {
			return Ok(())
		}

		let submission_url = format!(
			"https://discord.com/channels/{}/{}/{}",
			&self.guild_id, &self.channel_id, &self.message_id
		);

		// Start a transaction for atomicity
		let mut tx = self.db_pool.begin().await?;

		match self.channel_id {
			DEV_ADD_LINKS => {
				let mut query_builder = QueryBuilder::new(
					"INSERT INTO queue_urls (url, added_at, added_by, submission_url) "
				);

				query_builder.push_values(urls, |mut b, url| {
					b.push_bind(url)
						.push_bind(Utc::now())
						.push_bind(self.author_id)
						.push_bind(&submission_url);
				});

				query_builder.push(" ON CONFLICT (url) DO NOTHING");

				query_builder.build().execute(&mut *tx).await?;
			},

			DEV_REMOVE_SITES => {
				let mut query_builder = QueryBuilder::new(
					"INSERT INTO removed_urls (url, added_at, added_by, submission_url, \
					submission_reason, removal_type) "
				);

				query_builder.push_values(urls, | mut b, url| {
					b.push_bind(url)
						.push_bind(Utc::now())
						.push_bind(self.author_id)
						.push_bind(&submission_url)
						.push_bind("")
						.push_bind(RemovalType::Removed.as_ref());
				});

				query_builder.push(" ON CONFLICT (url) DO NOTHING ");

				query_builder.build().execute(&mut *tx).await?;
			},

			DEV_DEAD_SITES => {
				let mut query_builder = QueryBuilder::new(
					"INSERT INTO removed_urls (url, added_at, added_by, submission_url, \
					submission_reason, removal_type) "
				);

				query_builder.push_values(urls, | mut b, url| {
					b.push_bind(url)
					 .push_bind(Utc::now())
					 .push_bind(self.author_id)
					 .push_bind(&submission_url)
					 .push_bind("")
					 .push_bind(RemovalType::Dead.as_ref());
				});

				query_builder.push(" ON CONFLICT (url) DO NOTHING ");

				query_builder.build().execute(&mut *tx).await?;
			},

			_ => {
				// Invalid channel, rollback transaction
				tx.rollback().await?;
				return Ok(())
			}
		}

		// Commit the transaction
		tx.commit().await?;
		info!("Successfully saved {} URLs", urls.len());

		Ok(())
	}

    #[instrument(level = "debug")]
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
                let cleaned_url = Self::clean_url(capture.as_str());
                found_urls.push(cleaned_url.to_string())
            }
        }
        found_urls.sort();
        found_urls.dedup();

        info!("Valid URL(s) found: {found_urls:?}");

        Some(found_urls)
    }

    async fn url_in_db(&self, urls: &[String]) -> Result<HashMap<String, UrlRecord>, SqlxError> {
		if urls.is_empty() {
			return Ok(HashMap::new());
		}

	    // Create parameter placeholders: $1, $2, $3, etc
	    let placeholders: Vec<String> = (1..urls.len())
		    .map(|i| format!("${i}"))
		    .collect();
	    let placeholder_str = placeholders.join(", ");

	    let query_str = format!(
		    r#"
		        SELECT 'queue' as table_type, id, url, added_at, added_by, submission_url,
		            NULL as name, NULL as submission_reason, NULL as removal_type
	            FROM queue_urls WHERE url in ({placeholder_str})

	            UNION ALL

	            SELECT 'wiki' as table_type, id, url, NULL as added_at, NULL as added_by,
	                NULL as submission_url, name, NULL as submission_reason, NULL as removal_type
                FROM wiki_urls WHERE url IN ({placeholder_str})

                UNION ALL

                SELECT 'removed' as table_type, id, url, added_at, added_by, submission_url,
                    NULL as name, submission_reason, removal_type
                FROM removed_urls WHERE url in ({placeholder_str})
		    "#);

	    let mut query = query(&query_str);

	    // BInd each URL parameter 3 times (once for each table)
	    for url in urls {
		    query = query.bind(url).bind(url).bind(url);
	    }

	    let rows = query.fetch_all(&*self.db_pool).await?;

	    let mut records = HashMap::new();

	    for row in rows {
		    let table_type: String = row.get("table_type");
		    let url: String = row.get("url");

		    let url_record = match table_type.as_str() {
			    "queue" => UrlRecord::new(
				    row.get("id"),
				    urls,
				    UrlStatus::InQueue {
					    added_at: row.get("added_at"),
					    added_by: row.get("added_by"),
					    submission_url: row.get("submission_url"),
				    }
			    ),
			    "wiki" => UrlRecord::new(
				    row.get("id"),
				    urls,
				    UrlStatus::InWiki {
					    name: row.get("name"),
				    }
			    ),
			    "removed" => {
				    let removal_type_str: String = row.get("removal_type");
			        UrlRecord::new(
				        row.get("id"),
				        urls,
				        UrlStatus::Removed {
					        added_at: row.get("added_at"),
					        added_by: row.get("added_by"),
					        submission_url: row.get("submission_url"),
					        submission_reason: row.get("submission_reason"),
					        removal_type: RemovalType::from_str(&removal_type_str)
						        .unwrap_or_default(),
				        }
			        )
			    },
			    _ => continue,
		    };

		    records.insert(url, url_record);
	    }

	    Ok(records)
    }

	pub fn clean_url(_url: &str) -> &str {
		_url.trim()
		    .trim_start_matches("https://")
		    .trim_start_matches("http://")
		    .trim_start_matches("www.")
		    .trim_end_matches('/')
	}

	// Do I still need this? Prob not
    /*#[instrument(level = "debug")]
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
    }*/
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
                    let clean_url = UrlProcessor::clean_url(&url).to_string();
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
