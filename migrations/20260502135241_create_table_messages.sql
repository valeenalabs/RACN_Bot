-- Add migration script here
CREATE TABLE IF NOT EXISTS messages
(
    message_id INTEGER PRIMARY KEY NOT NULL,
    author_id INTEGER NOT NULL,
    content TEXT NOT NULL,
    timestamp TEXT NOT NULL,
    json TEXT NOT NULL,
    FOREIGN KEY (author_id)
        REFERENCES users (user_id)
);