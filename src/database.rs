use sqlx::PgPool;
use anyhow::Result;

#[derive(Debug, Clone)]
pub enum UrlCategory {
    Wiki,
    Removed,
    Queue,
    Unknown,
}

pub struct UrlChecker {
    pool: PgPool,
}

impl UrlChecker {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    // Simplified single query approach based on reference codebase optimization
    pub async fn check_url_category(&self, url: &str) -> Result<UrlCategory> {
        let result = sqlx::query!(
            r#"
            SELECT 'wiki' as category, url FROM wiki_urls WHERE url = $1
            UNION ALL  
            SELECT 'removed' as category, url FROM removed_urls WHERE url = $1
            UNION ALL
            SELECT 'queue' as category, url FROM queue_urls WHERE url = $1
            LIMIT 1
            "#,
            url
        )
        .fetch_optional(&self.pool)
        .await?;

        match result {
            Some(row) => match row.category.as_str() {
                "wiki" => Ok(UrlCategory::Wiki),
                "removed" => Ok(UrlCategory::Removed),
                "queue" => Ok(UrlCategory::Queue),
                _ => Ok(UrlCategory::Unknown),
            },
            None => Ok(UrlCategory::Unknown),
        }
    }
}