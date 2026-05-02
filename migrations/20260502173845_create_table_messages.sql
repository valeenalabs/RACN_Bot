-- Add migration script here
DROP TABLE messages;
CREATE TABLE IF NOT EXISTS messages
(
    id INTEGER PRIMARY KEY UNIQUE NOT NULL,
    timestamp INTEGER NOT NULL,
    data TEXT NOT NULL
);

