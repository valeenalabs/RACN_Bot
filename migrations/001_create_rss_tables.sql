-- RSS feeds table - stores registered RSS feed subscriptions
CREATE TABLE IF NOT EXISTS rss_feeds (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    url TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    channel_id BIGINT NOT NULL,
    guild_id BIGINT NOT NULL,
    thread_id BIGINT, -- Optional: can post to a specific thread within a channel
    created_by BIGINT NOT NULL, -- Discord user ID who added the feed
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    is_active BOOLEAN DEFAULT TRUE,
    last_checked TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    check_interval_minutes INTEGER DEFAULT 5 -- Minutes between checks, default 5
);

-- RSS feed entries table - tracks individual posts from feeds
CREATE TABLE IF NOT EXISTS rss_feed_entries (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    feed_id UUID NOT NULL REFERENCES rss_feeds(id) ON DELETE CASCADE,
    entry_id TEXT NOT NULL, -- The unique ID from the RSS entry (e.g., GUID, link)
    title TEXT NOT NULL,
    link TEXT,
    description TEXT,
    published_at TIMESTAMP WITH TIME ZONE,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    message_id BIGINT, -- Discord message ID where this was posted
    UNIQUE(feed_id, entry_id) -- Prevent duplicate entries per feed
);

-- Indexes for better performance
CREATE INDEX IF NOT EXISTS idx_rss_feeds_channel_id ON rss_feeds(channel_id);
CREATE INDEX IF NOT EXISTS idx_rss_feeds_guild_id ON rss_feeds(guild_id);
CREATE INDEX IF NOT EXISTS idx_rss_feeds_active ON rss_feeds(is_active);
CREATE INDEX IF NOT EXISTS idx_rss_feeds_last_checked ON rss_feeds(last_checked);
CREATE INDEX IF NOT EXISTS idx_rss_feed_entries_feed_id ON rss_feed_entries(feed_id);
CREATE INDEX IF NOT EXISTS idx_rss_feed_entries_published ON rss_feed_entries(published_at);