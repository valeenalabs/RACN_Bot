-- Add image_url column to rss_feed_entries table
-- This will store the first image URL found in RSS entry descriptions

ALTER TABLE rss_feed_entries 
ADD COLUMN image_url TEXT;

-- Create index for faster querying if needed
CREATE INDEX idx_rss_feed_entries_image_url ON rss_feed_entries(image_url) WHERE image_url IS NOT NULL;