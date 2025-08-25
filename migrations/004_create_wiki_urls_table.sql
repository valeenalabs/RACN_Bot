CREATE TABLE IF NOT EXISTS wiki_urls (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    url TEXT NOT NULL,
    name TEXT NOT NULL,
    category TEXT NOT NULL,
    sub_category TEXT NOT NULL,
    is_starred BOOLEAN NOT NULL DEFAULT FALSE,
    is_index BOOLEAN NOT NULL DEFAULT FALSE,
    is_list BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- Create indexes for better query performance
CREATE INDEX IF NOT EXISTS idx_wiki_urls_name ON wiki_urls(name);
CREATE INDEX IF NOT EXISTS idx_wiki_urls_category ON wiki_urls(category);
CREATE INDEX IF NOT EXISTS idx_wiki_urls_url ON wiki_urls(url);