/// RSS feed management module.
///
/// This module provides functionality for managing RSS feed subscriptions,
/// fetching feed content, and posting updates to Discord channels.
pub mod rss_fetcher;
pub(crate) mod rss_scheduler;

use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use tracing::{info, warn};
use uuid::Uuid;

#[derive(Debug, Clone, Deserialize)]
pub struct RssConfig {
    pub settings: RssSettings,
    pub fetcher: RssFetcherConfig,
    pub embed: RssEmbedConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RssSettings {
    pub default_check_interval: i32,
    pub max_entries_per_check: usize,
    pub max_concurrent_checks: usize,
    pub debug_force_post: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RssFetcherConfig {
    pub http_timeout_seconds: u64,
    pub user_agent: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RssEmbedConfig {
    pub color: u32,
    pub max_description_length: usize,
}

impl Default for RssConfig {
    fn default() -> Self {
        Self {
            settings: RssSettings {
                default_check_interval: 5,
                max_entries_per_check: 5,
                max_concurrent_checks: 5,
                debug_force_post: false,
            },
            fetcher: RssFetcherConfig {
                http_timeout_seconds: 30,
                user_agent: "Valeenaland Discord Bot RSS Reader".to_string(),
            },
            embed: RssEmbedConfig {
                color: 0x00D4AA,
                max_description_length: 300,
            },
        }
    }
}

impl RssConfig {
    pub fn load_rss_config() -> RssConfig {
        const RSS_CONFIG_STR: &str = include_str!("../config/rss.toml");

        /* match toml::from_str(RSS_CONFIG_STR) {
            Ok(config) => {
                info!("Loaded RSS configuration from config/rss.toml");
                config
            }
            Err(e) => {
                warn!("Failed to load RSS config, using defaults: {}", e);
                RssConfig::default()
            }
        }*/
        RssConfig::default()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct RssFeed {
    pub id: Uuid,
    pub url: String,
    pub name: String,
    pub channel_id: i64,
    pub guild_id: i64,
    pub thread_id: Option<i64>,
    pub created_by: i64,
    pub created_at: DateTime<Utc>,
    pub is_active: bool,
    pub last_checked: DateTime<Utc>,
    pub check_interval_minutes: i32,
}

impl RssFeed {
    pub fn channel_id_u64(&self) -> u64 {
        self.channel_id as u64
    }

    pub fn guild_id_u64(&self) -> u64 {
        self.guild_id as u64
    }

    pub fn thread_id_u64(&self) -> Option<u64> {
        self.thread_id.map(|id| id as u64)
    }

    pub fn created_by_u64(&self) -> u64 {
        self.created_by as u64
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct RssFeedEntry {
    pub id: Uuid,
    pub feed_id: Uuid,
    pub entry_id: String,
    pub title: String,
    pub link: Option<String>,
    pub description: Option<String>,
    pub image_url: Option<String>,
    pub published_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub message_id: Option<i64>,
}

impl RssFeedEntry {
    pub fn message_id_u64(&self) -> Option<u64> {
        self.message_id.map(|id| id as u64)
    }
}

#[derive(Debug, Clone)]
pub struct NewRssFeed {
    pub url: String,
    pub name: String,
    pub channel_id: u64,
    pub guild_id: u64,
    pub thread_id: Option<u64>,
    pub created_by: u64,
    pub check_interval_minutes: Option<i32>,
}

impl NewRssFeed {
    pub fn new(
        url: String,
        name: String,
        channel_id: u64,
        guild_id: u64,
        thread_id: Option<u64>,
        created_by: u64,
    ) -> Self {
        Self {
            url,
            name,
            channel_id,
            guild_id,
            thread_id,
            created_by,
            check_interval_minutes: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct RssUpdateResult {
    pub feed_id: Uuid,
    pub new_entries: Vec<RssFeedEntry>,
    pub errors: Vec<String>,
}

/// RSS feed manager handles database operations and feed fetching
#[derive(Debug, Clone)]
pub struct RssManager {
    db_pool: PgPool,
}

impl RssManager {
    pub fn new(db_pool: PgPool) -> Self {
        Self { db_pool }
    }

    /// Add a new RSS feed subscription
    pub async fn add_feed(&self, new_feed: NewRssFeed, config: &RssConfig) -> Result<RssFeed> {
        let id = Uuid::new_v4();
        let now = Utc::now();
        let interval = new_feed
            .check_interval_minutes
            .unwrap_or(config.settings.default_check_interval);

        let feed = sqlx::query_as!(
            RssFeed,
            r#"
            INSERT INTO rss_feeds
            (id, url, name, channel_id, guild_id, thread_id, created_by, created_at, is_active, last_checked, check_interval_minutes)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            RETURNING
                id, url, name,
                channel_id,
                guild_id,
                thread_id,
                created_by,
                created_at as "created_at!",
                is_active as "is_active!",
                last_checked as "last_checked!",
                check_interval_minutes as "check_interval_minutes!"
            "#,
            id,
            new_feed.url,
            new_feed.name,
            new_feed.channel_id as i64,
            new_feed.guild_id as i64,
            new_feed.thread_id.map(|id| id as i64),
            new_feed.created_by as i64,
            now,
            true,
            now,
            interval
        )
			.fetch_one(&self.db_pool)
			.await?;

        Ok(feed)
    }

    /// Remove an RSS feed subscription
    pub async fn remove_feed(&self, feed_id: Uuid) -> Result<bool> {
        let result = sqlx::query!("DELETE FROM rss_feeds WHERE id = $1", feed_id)
            .execute(&self.db_pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    /// List all RSS feeds for a guild
    pub async fn list_guild_feeds(&self, guild_id: impl Into<u64>) -> Result<Vec<RssFeed>> {
        let guild_id = guild_id.into();
        let feeds = sqlx::query_as!(
            RssFeed,
            r#"
            SELECT
                id, url, name,
                channel_id,
                guild_id,
                thread_id,
                created_by,
                created_at as "created_at!",
                is_active as "is_active!",
                last_checked as "last_checked!",
                check_interval_minutes as "check_interval_minutes!"
            FROM rss_feeds
            WHERE guild_id = $1
            ORDER BY created_at DESC
            "#,
            guild_id as i64
        )
        .fetch_all(&self.db_pool)
        .await?;

        Ok(feeds)
    }

    /// List all RSS feeds for a channel
    pub async fn list_channel_feeds(&self, channel_id: impl Into<u64>) -> Result<Vec<RssFeed>> {
        let channel_id = channel_id.into();

        let feeds = sqlx::query_as!(
            RssFeed,
            r#"
			SELECT
			    id, url, name,
			    channel_id,
			    guild_id,
			    thread_id,
			    created_by,
			    created_at as "created_at!",
			    is_active as "is_active!",
			    last_checked as "last_checked!",
			    check_interval_minutes as "check_interval_minutes!"
			FROM rss_feeds
		    WHERE channel_id = $1
			ORDER BY created_at DESC
			"#,
            channel_id as i64
        )
        .fetch_all(&self.db_pool)
        .await?;

        Ok(feeds)
    }

    /// Get a specific RSS feed by ID
    pub async fn get_feed(&self, feed_id: Uuid) -> Result<Option<RssFeed>> {
        let feed = sqlx::query_as!(
            RssFeed,
            r#"
            SELECT
                id, url, name,
                channel_id,
                guild_id,
                thread_id,
                created_by,
                created_at as "created_at!",
                is_active as "is_active!",
                last_checked as "last_checked!",
                check_interval_minutes as "check_interval_minutes!"
            FROM rss_feeds
            WHERE id = $1
            "#,
            feed_id
        )
        .fetch_optional(&self.db_pool)
        .await?;

        Ok(feed)
    }

    /// Update RSS feed settings
    pub async fn update_feed(
        &self,
        feed_id: Uuid,
        name: impl Into<Option<String>>,
        channel_id: impl Into<Option<u64>>,
        thread_id: impl Into<Option<Option<u64>>>,
        check_interval_minutes: impl Into<Option<i32>>,
        is_active: Option<bool>,
    ) -> Result<Option<RssFeed>> {
        // Get the current feed first
        let Some(mut current_feed) = self.get_feed(feed_id).await? else {
            return Ok(None);
        };
        // Apply updates to current values
        if let Some(n) = name.into() {
            current_feed.name = n;
        }
        if let Some(cid) = channel_id.into() {
            current_feed.channel_id = cid as i64;
        }
        if let Some(tid) = thread_id.into() {
            current_feed.thread_id = tid.map(|id| id as i64);
        }
        if let Some(interval) = check_interval_minutes.into() {
            current_feed.check_interval_minutes = interval;
        }
        if let Some(active) = is_active {
            current_feed.is_active = active;
        }

        // Update with all current values
        let updated_feed = sqlx::query_as!(
            RssFeed,
            r#"
            UPDATE rss_feeds
            SET name = $2, channel_id = $3, thread_id = $4, check_interval_minutes = $5, is_active = $6
            WHERE id = $1
            RETURNING
                id, url, name,
                channel_id,
                guild_id,
                thread_id,
                created_by,
                created_at as "created_at!",
                is_active as "is_active!",
                last_checked as "last_checked!",
                check_interval_minutes as "check_interval_minutes!"
            "#,
            feed_id,
            current_feed.name,
            current_feed.channel_id,
            current_feed.thread_id,
            current_feed.check_interval_minutes,
            current_feed.is_active
        )
			.fetch_optional(&self.db_pool)
			.await?;

        Ok(updated_feed)
    }

    /// Get all active feeds that need to be checked
    pub async fn get_feeds_to_check(&self) -> Result<Vec<RssFeed>> {
        let feeds = sqlx::query_as!(
            RssFeed,
            r#"
            SELECT
                id, url, name,
                channel_id,
                guild_id,
                thread_id,
                created_by,
                created_at as "created_at!",
                is_active as "is_active!",
                last_checked as "last_checked!",
                check_interval_minutes as "check_interval_minutes!"
            FROM rss_feeds
            WHERE is_active = true
            AND last_checked < NOW() - (check_interval_minutes * INTERVAL '1 minute')
            ORDER BY last_checked
            "#
        )
        .fetch_all(&self.db_pool)
        .await?;

        Ok(feeds)
    }

    /// Update the last_checked timestamp for a feed
    pub async fn update_last_checked(&self, feed_id: Uuid) -> Result<()> {
        sqlx::query!(
            "UPDATE rss_feeds SET last_checked = NOW() WHERE id = $1",
            feed_id
        )
        .execute(&self.db_pool)
        .await?;

        Ok(())
    }

    /// Store new RSS feed entries and return only the truly new ones
    pub async fn store_feed_entries(
        &self,
        feed_id: Uuid,
        entries: Vec<RssFeedEntry>,
    ) -> Result<Vec<RssFeedEntry>> {
        let mut new_entries = Vec::new();

        for entry in entries {
            // Try to insert the entry, ignore if it already exists
            let result = sqlx::query_as!(
                RssFeedEntry,
                r#"
                INSERT INTO rss_feed_entries
                (id, feed_id, entry_id, title, link, description, image_url, published_at, created_at)
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
                ON CONFLICT (feed_id, entry_id) DO NOTHING
                RETURNING
                    id, feed_id, entry_id, title, link, description, image_url,
                    published_at, created_at as "created_at!",
                    message_id
                "#,
                entry.id,
                feed_id,
                entry.entry_id,
                entry.title,
                entry.link,
                entry.description,
                entry.image_url,
                entry.published_at,
                entry.created_at
            )
				.fetch_optional(&self.db_pool)
				.await?;

            // If the query returned a row, it means it was a new insertion
            if let Some(new_entry) = result {
                new_entries.push(new_entry);
            }
        }

        Ok(new_entries)
    }

    /// Update the message_id for a feed entry after posting to Discord
    pub async fn update_entry_message_id(&self, entry_id: Uuid, message_id: u64) -> Result<()> {
        sqlx::query!(
            "UPDATE rss_feed_entries SET message_id = $1 WHERE id = $2",
            message_id as i64,
            entry_id
        )
        .execute(&self.db_pool)
        .await?;

        Ok(())
    }
}
