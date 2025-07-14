use std::sync::Arc;
use sqlx::sqlite::SqliteRow;
use sqlx::SqlitePool;
use twilight_model::gateway::presence::UserOrId;
use twilight_model::id::Id;
use twilight_model::user::User;
use twilight_model::util::Timestamp;

pub enum UrlError {
	#[error("URL already exists in queue")]
	AlreadyInQueue,
	#[error("URL already exists in wiki")]
	AlreadyInWiki,
	#[error("Database error: {0")]
	Database(#[from]sqlx::Error),
	#[error("Invalid URL format")]
	InvalidFormat,
}

pub type Result<T> = std::result::Result<T, UrlError>

pub async fn initialize_database(pool: &SqlitePool) -> Result<(), sqlx::Error> {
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
    .await?;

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
    .await?;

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
    .await?;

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
    .await?;

    Ok(())
}


pub async fn add_to_queue(
		pool: &SqlitePool,
		url: &str,
		user_id: Option<&str>,
		added_at: &str,
		is_in_testing: bool,
	) -> Result<bool, sqlx::Error> {
		let result = sqlx::query(
			"
		INSERT OR IGNORE INTO queue_urls (url, added_at, added_by_user_id, is_in_testing) VALUES
		(?, ?, ?, ?)",
		)
			.bind(url)
			.bind(added_at)
			.bind(user_id)
			.bind(is_in_testing)
			.execute(pool)
			.await?;

		Ok(result.rows_affected() > 0)
}
// Queue operations


pub async fn get_queue_urls(pool: &SqlitePool) -> Result<Vec<SqliteRow>, sqlx::Error> {
	let rows = sqlx::query("SELECT url FROM queue_urls").fetch_all(pool).await?;
	Ok(rows)
}

// Wiki Urls Operations

pub async fn url_exists_in_wiki(pool: &SqlitePool, url: &str) ->
