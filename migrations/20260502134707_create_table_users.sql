-- Add migration script here
CREATE TABLE IF NOT EXISTS users(
    user_id PRIMARY KEY NOT NULL,
    username TEXT NOT NULL,
    global_name TEXT,
    nickname TEXT
);