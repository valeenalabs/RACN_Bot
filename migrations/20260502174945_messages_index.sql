-- Add migration script here
CREATE UNIQUE INDEX IF NOT EXISTS idx_message_id
    ON messages(id);