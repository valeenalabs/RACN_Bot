use anyhow::{Result, Context as AnyhowContext};
use chrono::Utc;
use feed_rs::parser;
use std::sync::Arc;
use tokio::time::Duration;
use tracing::{error, info, warn, debug};
use twilight_http::Client;
use twilight_util::builder::embed::{EmbedBuilder, EmbedFooterBuilder, EmbedAuthorBuilder};
use twilight_model::{id::Id, util::Timestamp};
use crate::context::Context;
use crate::config_manager::{RssFeed, RssFeedConfig};

/// RSS Service for managing RSS feed fetching and notifications
pub struct RssService {
    ctx: Arc<Context>,
    http_client: Arc<Client>,
}

impl RssService {
    pub fn new(ctx: Arc<Context>, http_client: Arc<Client>) -> Self {
        Self {
            ctx,
            http_client,
        }
    }

    /// Start the RSS background task
    pub async fn start_background_task(self: Arc<Self>) {
        tokio::spawn(async move {
            loop {
                if let Err(e) = self.fetch_and_notify_all().await {
                    error!("RSS background task error: {}", e);
                }

                // Get the current fetch interval
                let interval_duration = match self.ctx.config_manager().get_rss_config().await {
                    Ok(config) => config.fetch_interval.to_duration(),
                    Err(e) => {
                        error!("Failed to get RSS config for interval: {}", e);
                        Duration::from_secs(3600) // Default to 1 hour on error
                    }
                };

                debug!("RSS service sleeping for {} seconds", interval_duration.as_secs());
                tokio::time::sleep(interval_duration).await;
            }
        });
    }

    /// Fetch all enabled RSS feeds and send notifications for new items
    async fn fetch_and_notify_all(&self) -> Result<()> {
        let rss_config = self.ctx.config_manager().get_rss_config().await?;

        if !rss_config.enabled {
            debug!("RSS functionality is disabled, skipping fetch");
            return Ok(());
        }

        if rss_config.feeds.is_empty() {
            debug!("No RSS feeds configured, skipping fetch");
            return Ok(());
        }

        info!("Fetching {} RSS feeds", rss_config.feeds.len());

        for feed in &rss_config.feeds {
            if !feed.enabled {
                debug!("Feed '{}' is disabled, skipping", feed.name);
                continue;
            }

            if let Err(e) = self.fetch_and_notify_feed(feed, &rss_config).await {
                warn!("Failed to fetch RSS feed '{}': {}", feed.name, e);
            }
        }

        Ok(())
    }

    /// Fetch a single RSS feed and send notifications for new items
    async fn fetch_and_notify_feed(&self, feed: &RssFeed, config: &RssFeedConfig) -> Result<()> {
        debug!("Fetching RSS feed: {}", feed.name);

        let feed_content = self.fetch_rss_content(&feed.url).await
            .with_context(|| format!("Failed to fetch RSS content for feed '{}'", feed.name))?;

        let parsed_feed = parser::parse(feed_content.as_bytes())
            .with_context(|| format!("Failed to parse RSS feed '{}'", feed.name))?;

        debug!("Parsed feed '{}' with {} entries", feed.name, parsed_feed.entries.len());

        // Find new entries since the last fetch
        let new_entries: Vec<_> = parsed_feed.entries.iter()
            .take(config.max_items_per_feed)
            .filter(|entry| {
                // If we have a last_item_guid, only include entries newer than that
                if let Some(ref last_guid) = feed.last_item_guid {
                    // Check if this entry is newer than the last one we processed
                    &entry.id != last_guid
                } else {
                    // If this is the first fetch, only include recent entries
                    if let Some(published) = entry.published.or(entry.updated) {
                        let now = Utc::now();
                        let time_diff = now.signed_duration_since(published).num_hours();
                        time_diff < 24 // Only include entries from the last 24 hours on first fetch
                    } else {
                        true // Include entries without timestamps if we're not sure
                    }
                }
            })
            .collect();

        if new_entries.is_empty() {
            debug!("No new entries found for feed '{}'", feed.name);
        } else {
            info!("Found {} new entries for feed '{}'", new_entries.len(), feed.name);
            
            // Send notifications for new entries
            if let Some(channel_id) = config.notification_channel {
                for entry in &new_entries {
                    if let Err(e) = self.send_rss_notification(channel_id, &feed.name, entry, &parsed_feed.title).await {
                        warn!("Failed to send RSS notification for entry in feed '{}': {}", feed.name, e);
                    }
                }
            }
        }

        // Update the last fetched info
        let now = Utc::now();
        let last_item_guid = new_entries.first()
            .map(|entry| entry.id.clone())
            .or_else(|| feed.last_item_guid.clone());

        self.ctx.config_manager()
            .update_rss_feed_last_fetched(&feed.name, now, last_item_guid)
            .await
            .with_context(|| format!("Failed to update last fetched time for feed '{}'", feed.name))?;

        Ok(())
    }

    /// Fetch RSS content from a URL
    async fn fetch_rss_content(&self, url: &str) -> Result<String> {
        let response = self.ctx.rqc.get(url)
            .header("User-Agent", "FMBY-Bot/1.0 (RSS Reader)")
            .send()
            .await
            .with_context(|| format!("Failed to send HTTP request to {}", url))?;

        if !response.status().is_success() {
            anyhow::bail!("HTTP request failed with status: {}", response.status());
        }

        let content = response.text().await
            .with_context(|| "Failed to read response body as text")?;

        Ok(content)
    }

    /// Send RSS notification to Discord channel
    async fn send_rss_notification(
        &self,
        channel_id: u64,
        feed_name: &str,
        entry: &feed_rs::model::Entry,
        feed_title: &Option<feed_rs::model::Text>
    ) -> Result<()> {
        let mut embed = EmbedBuilder::new();

        // Set title
        if let Some(title) = &entry.title {
            embed = embed.title(format!("📰 {}", title.content.chars().take(256).collect::<String>()));
        }

        // Set description
        if let Some(summary) = &entry.summary {
            let description = summary.content.chars().take(2048).collect::<String>();
            embed = embed.description(description);
        }

        // Set URL
        if let Some(link) = entry.links.first() {
            embed = embed.url(link.href.clone());
        }

        // Set author (feed name)
        if let Some(feed_title_text) = feed_title {
            let author = EmbedAuthorBuilder::new(format!("{} - {}", feed_name, feed_title_text.content));
            embed = embed.author(author);
        } else {
            let author = EmbedAuthorBuilder::new(feed_name.to_string());
            embed = embed.author(author);
        }

        // Set timestamp
        if let Some(published) = entry.published.or(entry.updated) {
            let timestamp = Timestamp::from_secs(published.timestamp()).unwrap_or_else(|_| Timestamp::from_secs(0).unwrap());
            embed = embed.timestamp(timestamp);
        }

        // Set footer
        let footer = EmbedFooterBuilder::new("RSS Feed Update");
        embed = embed.footer(footer);

        // Set color (blue for RSS)
        embed = embed.color(0x1DA1F2);

        let embed = embed.build();

        // Send the embed
        let embeds = vec![embed];
        let request = self.http_client
            .create_message(Id::new(channel_id))
            .embeds(&embeds);

        request.await
            .with_context(|| format!("Failed to send message to channel {}", channel_id))?;

        debug!("Sent RSS notification for entry from feed '{}'", feed_name);
        Ok(())
    }

    /// Manually trigger a fetch for all feeds (useful for testing)
    pub async fn manual_fetch_all(&self) -> Result<String> {
        let rss_config = self.ctx.config_manager().get_rss_config().await?;

        if !rss_config.enabled {
            return Ok("❌ RSS functionality is disabled.".to_string());
        }

        if rss_config.feeds.is_empty() {
            return Ok("📭 No RSS feeds configured.".to_string());
        }

        let mut results = Vec::new();
        for feed in &rss_config.feeds {
            if !feed.enabled {
                results.push(format!("⚠️ {}: Disabled", feed.name));
                continue;
            }

            match self.fetch_and_notify_feed(feed, &rss_config).await {
                Ok(_) => results.push(format!("✅ {}: Success", feed.name)),
                Err(e) => results.push(format!("❌ {}: {}", feed.name, e)),
            }
        }

        Ok(format!("📡 **RSS Fetch Results:**\n{}", results.join("\n")))
    }
}