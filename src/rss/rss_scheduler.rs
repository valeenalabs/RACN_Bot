use anyhow::Result;
use std::num::NonZeroU64;
/// RSS scheduler and posting functionality.
///
/// This module handles the background task that periodically checks RSS feeds
/// for new entries and posts them to Discord channels.
use std::sync::Arc;
use std::time::Duration;
use tokio::time::{MissedTickBehavior, interval};
use tracing::{error, info, warn};
use twilight_model::id::Id;
use twilight_model::util::Timestamp;
use twilight_util::builder::embed::{EmbedBuilder, EmbedFooterBuilder, ImageSource};

use crate::{
    Context,
    rss::rss_fetcher::RssFetcher,
    rss::{RssFeedEntry, RssManager},
};

pub struct RssScheduler {
    ctx: Arc<Context>,
    rss_manager: RssManager,
}

impl RssScheduler {
    pub fn new(ctx: Arc<Context>) -> Self {
        let rss_manager = RssManager::new(ctx.db_pool.clone());

        Self { ctx, rss_manager }
    }

    /// Start the RSS checking background task
    pub async fn start(&self) {
        info!("Starting RSS scheduler with 1-minute check interval");

        let mut ticker = interval(Duration::from_secs(60)); // Check every minute
        ticker.set_missed_tick_behavior(MissedTickBehavior::Skip);

        loop {
            ticker.tick().await;

            if let Err(e) = self.check_all_feeds().await {
                error!("Error in RSS scheduler: {}", e);
            }
        }
    }

    /// Check all feeds that are due for checking
    async fn check_all_feeds(&self) -> Result<()> {
        let feeds = self.rss_manager.get_feeds_to_check().await?;

        if feeds.is_empty() {
            return Ok(());
        }

        info!("Checking {} RSS feed(s) for updates", feeds.len());

        // Process feeds concurrently with a limit to avoid overwhelming servers
        let semaphore = Arc::new(tokio::sync::Semaphore::new(
            self.ctx.rss_config.settings.max_concurrent_checks,
        ));
        let mut handles = vec![];

        for feed in feeds {
            let feed_clone = feed.clone();
            let ctx_clone = self.ctx.clone();
            let rss_manager_clone = RssManager::new(self.ctx.db_pool.clone());
            let semaphore_clone = semaphore.clone();

            let handle = tokio::spawn(async move {
                let _permit = semaphore_clone.acquire().await.unwrap();

                if let Err(e) =
                    Self::check_single_feed(ctx_clone, rss_manager_clone, feed_clone).await
                {
                    error!("Error checking RSS feed: {}", e);
                }
            });

            handles.push(handle);
        }

        // Wait for all feed checks to complete
        for handle in handles {
            let _ = handle.await;
        }

        Ok(())
    }

    /// Check a single RSS feed for new entries
    async fn check_single_feed(
        ctx: Arc<Context>,
        rss_manager: RssManager,
        feed: crate::rss::RssFeed,
    ) -> Result<()> {
        info!("Checking RSS feed: {} ({})", feed.name, feed.url);

        // Update last_checked timestamp immediately to prevent multiple concurrent checks
        rss_manager.update_last_checked(feed.id).await?;

        // Create fetcher with config from context
        let fetcher = RssFetcher::new(&ctx.rss_config);

        // Fetch and parse the RSS feed
        let entries = match fetcher.fetch_feed(&feed).await {
            Ok(entries) => entries,
            Err(e) => {
                warn!("Failed to fetch RSS feed '{}': {}", feed.name, e);
                return Ok(()); // Continue with other feeds
            }
        };

        if entries.is_empty() {
            info!("No entries found in RSS feed '{}'", feed.name);
            return Ok(());
        }

        // Store entries and get only the new ones
        let new_entries = rss_manager
            .store_feed_entries(feed.id, entries.clone())
            .await?;

        // Determine which entries to post
        let entries_to_post = if ctx.rss_config.settings.debug_force_post {
            // Debug mode: use all entries, not just new ones
            if entries.is_empty() {
                info!("No entries found in RSS feed '{}' (debug mode)", feed.name);
                return Ok(());
            }
            info!(
                "DEBUG MODE: Posting {} entries from RSS feed '{}' (including potentially old ones)",
                entries
                    .len()
                    .min(ctx.rss_config.settings.max_entries_per_check),
                feed.name
            );
            entries
                .into_iter()
                .take(ctx.rss_config.settings.max_entries_per_check)
        } else {
            // Normal mode: only post new entries
            if new_entries.is_empty() {
                info!("No new entries in RSS feed '{}'", feed.name);
                return Ok(());
            }
            info!(
                "Found {} new entries in RSS feed '{}'",
                new_entries.len(),
                feed.name
            );
            new_entries
                .into_iter()
                .take(ctx.rss_config.settings.max_entries_per_check)
        };

        for entry in entries_to_post {
            if let Err(e) =
                Self::post_rss_entry_to_discord(ctx.clone(), rss_manager.clone(), &feed, &entry)
                    .await
            {
                error!("Failed to post RSS entry to Discord: {}", e);
            }

            // Small delay between posts to avoid rate limits
            tokio::time::sleep(Duration::from_millis(500)).await;
        }

        Ok(())
    }

    /// Post a single RSS entry to a Discord channel
    async fn post_rss_entry_to_discord(
        ctx: Arc<Context>,
        rss_manager: RssManager,
        feed: &crate::rss::RssFeed,
        entry: &RssFeedEntry,
    ) -> Result<()> {
        let channel_id = if let Some(thread_id) = feed.thread_id_u64() {
            thread_id
        } else {
            feed.channel_id_u64()
        };

        // Create an embed for the RSS entry
        let timestamp = entry.published_at.unwrap_or(entry.created_at);
        let timestamp_str = timestamp.to_rfc3339();

        let mut embed_builder = EmbedBuilder::new()
            .title(&entry.title)
            .color(ctx.rss_config.embed.color)
            .timestamp(
                Timestamp::parse(&timestamp_str)
                    .unwrap_or_else(|_| Timestamp::from_secs(timestamp.timestamp()).unwrap()),
            );

        // Add URL if available
        if let Some(link) = &entry.link {
            embed_builder = embed_builder.url(link);
        }

        // Add description if available (truncate if too long)
        if let Some(description) = &entry.description {
            let truncated_desc = if description.len() > ctx.rss_config.embed.max_description_length
            {
                format!(
                    "{}...",
                    &description[..ctx.rss_config.embed.max_description_length]
                )
            } else {
                description.clone()
            };
            embed_builder = embed_builder.description(truncated_desc);
        }

        // Add image if available
        if let Some(image_url) = &entry.image_url {
            if let Ok(image_source) = ImageSource::url(image_url.clone()) {
                embed_builder = embed_builder.image(image_source);
            }
        }

        // Add feed information in footer
        let footer = EmbedFooterBuilder::new(format!("📡 {}", feed.name)).build();
        embed_builder = embed_builder.footer(footer);

        let embed = embed_builder.build();

        // Convert u64 to Id<ChannelMarker> properly
        let channel_id_typed = Id::new(NonZeroU64::new(channel_id).unwrap().into());

        // Send the message to Discord - create embeds vector
        let embeds = vec![embed];

        let message_result = ctx
            .http
            .create_message(channel_id_typed)
            .embeds(&embeds)
            .await?;

        let sent_message = message_result.model().await?;

        // Update the entry with the Discord message ID
        if let Err(e) = rss_manager
            .update_entry_message_id(entry.id, sent_message.id.get())
            .await
        {
            warn!("Failed to update RSS entry message ID: {}", e);
        }

        info!(
            "Posted RSS entry '{}' to channel {}",
            entry.title, channel_id
        );

        Ok(())
    }
}

/// Start the RSS scheduler in the background
pub async fn start_rss_scheduler(ctx: Arc<Context>) {
    let scheduler = RssScheduler::new(ctx);

    tokio::spawn(async move {
        scheduler.start().await;
    });

    info!("RSS scheduler started");
}
