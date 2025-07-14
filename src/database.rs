use crate::link_module::QueuedUrl;
use sqlx::sqlite::SqliteRow;
use sqlx::{Row, SqlitePool};
use std::sync::Arc;
use tracing_subscriber::filter::FilterExt;
use twilight_model::gateway::presence::UserOrId;
use twilight_model::id::Id;
use twilight_model::user::User;
use twilight_model::util::Timestamp;

/*pub async fn initialize_database(pool: &SqlitePool) -> Result<>
    // Base SQL Structure
    /*sqlx::query(
        r#"
			CREATE TABLE IF NOT EXISTS table_name (
			    id INTEGER PRIMARY KEY AUTOINCREMENT,
			    url TEXT NOT NULL UNIQUE,
			    (optional) added_at TEXT DEFAULT CURRENT_TIMESTAMP,
			    (optional) added_by_user_id TEXT
			)
		"#
    ).execute(pool).await?;
    */

    // Create tables if they don't exist

    // Table: queue_urls
    sqlx::query(
        r#"
			CREATE TABLE IF NOT EXISTS queue_urls (
			    id INTEGER PRIMARY KEY AUTOINCREMENT ,
			    url TEXT NOT NULL UNIQUE,
			    added_at TEXT DEFAULT CURRENT_TIMESTAMP,
			    added_by_user_id TEXT,
			    is_in_testing INTEGER NOT NULL DEFAULT 0
			)
			"#,
    )
    .execute(pool)
    .await
    .expect("TODO: panic message");

    // Table: wiki_urls
    sqlx::query(
        r#"
			CREATE TABLE IF NOT EXISTS wiki_urls (
			    id INTEGER PRIMARY KEY AUTOINCREMENT,
			    url TEXT NOT NULL UNIQUE,
			    url_name TEXT NOT NULL UNIQUE
			)
		"#,
    )
    .execute(pool)
    .await
    .expect("TODO: panic message");

    // Table: dead_sites
    sqlx::query(
        r#"
			CREATE TABLE IF NOT EXISTS dead_urls (
			    id INTEGER PRIMARY KEY AUTOINCREMENT,
			    url TEXT NOT NULL UNIQUE,
			    reason TEXT,
			    marked_dead_at TEXT DEFAULT CURRENT_TIMESTAMP,
			    added_by_user_id TEXT
			)
		"#,
    )
    .execute(pool)
    .await?;

    // Table: remove_sites
    sqlx::query(
        r#"
			CREATE TABLE IF NOT EXISTS removed_urls (
			    id INTEGER PRIMARY KEY AUTOINCREMENT,
			    url TEXT NOT NULL UNIQUE,
			    reason TEXT,
			    marked_removed_at TEXT DEFAULT CURRENT_TIMESTAMP,
			    added_by_user_id TEXT
			)
		"#,
    )
    .execute(pool)
    .await
    .expect("TODO: panic message");

    // Table: NSFW removed-sites

    sqlx::query(
        r#"
			CREATE TABLE IF NOT EXISTS nsfw_removed_urls (
			    id INTEGER PRIMARY KEY AUTOINCREMENT,
			    url TEXT NOT NULL UNIQUE,
			    reason TEXT,
			    marked_removed_at TEXT DEFAULT CURRENT_TIMESTAMP,
			    added_by_user_id TEXT
			)
		"#,
    )
    .execute(pool)
    .await
    .expect("TODO: panic message");

    Ok(())
}*/

pub async fn add_queued_url(
    pool: &SqlitePool,
    queued_url: &QueuedUrl,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "INSERT OR IGNORE INTO queue_urls(url, added_by_user_id, added_at, is_in_testing) VALUES \
		(?, ?, ?, ?)",
    )
    .bind(&queued_url.url)
    .bind(&queued_url.added_by_user_id)
    .bind(queued_url.added_at.as_secs())
    .bind(queued_url.in_testing)
    .execute(pool)
    .await?;

    Ok(result.rows_affected() > 0)
}

pub async fn is_in_queue(url: &String, pool: &SqlitePool) -> Result<bool, sqlx::Error> {
    let exists: i64 = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM queue_urls WHERE url = ?)")
        .bind(url)
        .fetch_one(pool)
        .await?;
    Ok(exists == 1)
}
