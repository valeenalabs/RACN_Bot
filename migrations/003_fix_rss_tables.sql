-- migrations/XXXXXX_fix_rss_tables.sql

-- Create rss_feeds table if it doesn't exist
CREATE TABLE IF NOT EXISTS rss_feeds (
                                         id UUID PRIMARY KEY,
                                         url TEXT NOT NULL,
                                         name TEXT NOT NULL,
                                         channel_id BIGINT NOT NULL,
                                         guild_id BIGINT NOT NULL,
                                         thread_id BIGINT,
                                         created_by BIGINT NOT NULL,
                                         created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
                                         is_active BOOLEAN NOT NULL DEFAULT true,
                                         last_checked TIMESTAMPTZ NOT NULL DEFAULT NOW(),
                                         check_interval_minutes INTEGER NOT NULL DEFAULT 5
);

-- Create rss_feed_entries table if it doesn't exist
CREATE TABLE IF NOT EXISTS rss_feed_entries (
                                                id UUID PRIMARY KEY,
                                                feed_id UUID NOT NULL,
                                                entry_id TEXT NOT NULL,
                                                title TEXT NOT NULL,
                                                link TEXT,
                                                description TEXT,
                                                image_url TEXT,
                                                published_at TIMESTAMPTZ,
                                                created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
                                                message_id BIGINT
);

-- Add missing columns to rss_feeds if they don't exist
DO $$
    BEGIN
        -- Add columns that might be missing
        BEGIN
            ALTER TABLE rss_feeds ADD COLUMN url TEXT NOT NULL;
        EXCEPTION
            WHEN duplicate_column THEN NULL;
        END;

        BEGIN
            ALTER TABLE rss_feeds ADD COLUMN name TEXT NOT NULL;
        EXCEPTION
            WHEN duplicate_column THEN NULL;
        END;

        BEGIN
            ALTER TABLE rss_feeds ADD COLUMN channel_id BIGINT NOT NULL;
        EXCEPTION
            WHEN duplicate_column THEN NULL;
        END;

        BEGIN
            ALTER TABLE rss_feeds ADD COLUMN guild_id BIGINT NOT NULL;
        EXCEPTION
            WHEN duplicate_column THEN NULL;
        END;

        BEGIN
            ALTER TABLE rss_feeds ADD COLUMN thread_id BIGINT;
        EXCEPTION
            WHEN duplicate_column THEN NULL;
        END;

        BEGIN
            ALTER TABLE rss_feeds ADD COLUMN created_by BIGINT NOT NULL;
        EXCEPTION
            WHEN duplicate_column THEN NULL;
        END;

        BEGIN
            ALTER TABLE rss_feeds ADD COLUMN created_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
        EXCEPTION
            WHEN duplicate_column THEN NULL;
        END;

        BEGIN
            ALTER TABLE rss_feeds ADD COLUMN is_active BOOLEAN NOT NULL DEFAULT true;
        EXCEPTION
            WHEN duplicate_column THEN NULL;
        END;

        BEGIN
            ALTER TABLE rss_feeds ADD COLUMN last_checked TIMESTAMPTZ NOT NULL DEFAULT NOW();
        EXCEPTION
            WHEN duplicate_column THEN NULL;
        END;

        BEGIN
            ALTER TABLE rss_feeds ADD COLUMN check_interval_minutes INTEGER NOT NULL DEFAULT 5;
        EXCEPTION
            WHEN duplicate_column THEN NULL;
        END;
    END $$;

-- Add missing columns to rss_feed_entries if they don't exist
DO $$
    BEGIN
        BEGIN
            ALTER TABLE rss_feed_entries ADD COLUMN feed_id UUID NOT NULL;
        EXCEPTION
            WHEN duplicate_column THEN NULL;
        END;

        BEGIN
            ALTER TABLE rss_feed_entries ADD COLUMN entry_id TEXT NOT NULL;
        EXCEPTION
            WHEN duplicate_column THEN NULL;
        END;

        BEGIN
            ALTER TABLE rss_feed_entries ADD COLUMN title TEXT NOT NULL;
        EXCEPTION
            WHEN duplicate_column THEN NULL;
        END;

        BEGIN
            ALTER TABLE rss_feed_entries ADD COLUMN link TEXT;
        EXCEPTION
            WHEN duplicate_column THEN NULL;
        END;

        BEGIN
            ALTER TABLE rss_feed_entries ADD COLUMN description TEXT;
        EXCEPTION
            WHEN duplicate_column THEN NULL;
        END;

        -- image_url already exists according to the error, so skip it

        BEGIN
            ALTER TABLE rss_feed_entries ADD COLUMN published_at TIMESTAMPTZ;
        EXCEPTION
            WHEN duplicate_column THEN NULL;
        END;

        BEGIN
            ALTER TABLE rss_feed_entries ADD COLUMN created_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
        EXCEPTION
            WHEN duplicate_column THEN NULL;
        END;

        BEGIN
            ALTER TABLE rss_feed_entries ADD COLUMN message_id BIGINT;
        EXCEPTION
            WHEN duplicate_column THEN NULL;
        END;
    END $$;

-- Add foreign key constraint if it doesn't exist
DO $$
    BEGIN
        BEGIN
            ALTER TABLE rss_feed_entries
                ADD CONSTRAINT fk_rss_feed_entries_feed_id
                    FOREIGN KEY (feed_id) REFERENCES rss_feeds(id) ON DELETE CASCADE;
        EXCEPTION
            WHEN duplicate_object THEN NULL;
        END;
    END $$;

-- Add unique constraints if they don't exist
DO $$
    BEGIN
        BEGIN
            ALTER TABLE rss_feeds
                ADD CONSTRAINT uq_rss_feeds_url_channel
                    UNIQUE(url, channel_id);
        EXCEPTION
            WHEN duplicate_table THEN NULL;
        END;

        BEGIN
            ALTER TABLE rss_feed_entries
                ADD CONSTRAINT uq_rss_feed_entries_feed_entry
                    UNIQUE(feed_id, entry_id);
        EXCEPTION
            WHEN duplicate_table THEN NULL;
        END;
    END $$;

-- Create indexes if they don't exist
CREATE INDEX IF NOT EXISTS idx_rss_feeds_guild_id ON rss_feeds(guild_id);
CREATE INDEX IF NOT EXISTS idx_rss_feeds_active_check ON rss_feeds(is_active, last_checked) WHERE is_active = true;
CREATE INDEX IF NOT EXISTS idx_rss_feed_entries_feed_id ON rss_feed_entries(feed_id);
CREATE INDEX IF NOT EXISTS idx_rss_feed_entries_published ON rss_feed_entries(published_at DESC);
