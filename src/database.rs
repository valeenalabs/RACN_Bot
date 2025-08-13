use sqlx::{PgPool, Row};
use anyhow::Result;
pub use crate::config::UrlCategory;

/// Simple URL database operations
pub struct Database {
    pool: PgPool,
}

impl Database {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Check what category a URL belongs to across all tables
    pub async fn check_url_category(&self, url: &str) -> Result<UrlCategory> {
        let result = sqlx::query(
            r#"
            SELECT 'wiki' as category FROM wiki_urls WHERE url = $1
            UNION ALL  
            SELECT 'removed' as category FROM removed_urls WHERE url = $1
            UNION ALL
            SELECT 'queue' as category FROM queue_urls WHERE url = $1
            LIMIT 1
            "#
        )
        .bind(url)
        .fetch_optional(&self.pool)
        .await?;

        match result {
            Some(row) => match row.get::<String, _>("category").as_str() {
                "wiki" => Ok(UrlCategory::Wiki),
                "removed" => Ok(UrlCategory::Removed),
                "queue" => Ok(UrlCategory::Queue),
                _ => Ok(UrlCategory::None),
            },
            None => Ok(UrlCategory::None),
        }
    }
}