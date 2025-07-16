use crate::link_module::{QueuedUrl, RemovedUrl, WikiUrl};
use crate::wiki_url::WikiUrlResult;
use sqlx::{QueryBuilder, SqlitePool};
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

pub struct DbOperations<'a> {
    pool: &'a SqlitePool,
    url: Option<String>,
}

impl<'a> DbOperations<'a> {
    pub fn new(pool: &'a SqlitePool, url: Option<String>) -> Self {
        Self { pool, url }
    }

    pub async fn add_wiki_urls(&self, wiki_urls: &[WikiUrlResult]) -> Result<u64, sqlx::Error> {
        const BATCH_SIZE: usize = 500;
        let mut total_affected = 0;

        for batch in wiki_urls.chunks(BATCH_SIZE) {
            let mut tx = self.pool.begin().await?;

            let mut query_builder =
                QueryBuilder::new("INSERT OR IGNORE INTO wiki_urls (url, name) ");

            query_builder.push_values(batch, |mut b, wiki_urls| {
                b.push_bind(&wiki_urls.url).push_bind(&wiki_urls.name);
            });

            let result = query_builder.build().execute(&mut *tx).await?;
            tx.commit().await?;

            total_affected += result.rows_affected();
        }

        Ok(total_affected)
    }

    pub async fn add_queued_url(&self, queued_url: &QueuedUrl) -> Result<bool, sqlx::Error> {
        let result = sqlx::query(
            "INSERT OR IGNORE INTO queue_urls(url, added_at, added_by_user_id, in_testing) \
			VALUES \
		(?, ?, ?, ?)",
        )
        .bind(&queued_url.url)
        .bind(queued_url.added_at)
        .bind(&queued_url.added_by_user_id)
        .bind(queued_url.in_testing)
        .execute(self.pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn get_from_queue(&self) -> Result<Option<QueuedUrl>, sqlx::Error> {
        sqlx::query_as::<_, QueuedUrl>(
            "SELECT
    			id,
    			url,
    			added_at,
    			added_by_user_id,
    			in_testing
        	 FROM queue_urls WHERE url = ?",
        )
        .bind(&self.url)
        .fetch_optional(self.pool)
        .await
    }

    pub async fn get_from_wiki(&self) -> Result<Option<WikiUrl>, sqlx::Error> {
        sqlx::query_as::<_, WikiUrl>(
            "SELECT
    			id,
    			url,
				name
        	 FROM wiki_urls WHERE url = ?",
        )
        .bind(&self.url)
        .fetch_optional(self.pool)
        .await
    }

    pub async fn get_from_removed(&self) -> Result<Option<RemovedUrl>, sqlx::Error> {
        sqlx::query_as::<_, RemovedUrl>(
            "SELECT
    			id,
    			url,
    			added_at,
    			added_by_user_id,
    			removal_type,
    			reason
        	 FROM removed_urls WHERE url = ?",
        )
        .bind(&self.url)
        .fetch_optional(self.pool)
        .await
    }
}
