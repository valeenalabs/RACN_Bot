use crate::url::wiki_urls::WikiUrl;
use crate::{Context, config::UrlCategory};
use sqlx::{Error as SqlxError, Execute, QueryBuilder, Row};
use std::collections::HashSet;
/// Database operations for URL management.
///
/// This module provides functions for interacting with the PostgreSQL database
/// that stores URLs in different categories (wiki, queue, removed). It includes
/// operations for searching, inserting, and deleting URL entries.
use std::option::Option;
use std::sync::Arc;
use strum::EnumProperty;
use thiserror::Error;

/// Type alias for database operation results that don't return data
pub type DbOperationResult = Result<(), DbOperationError>;

/// Type alias for database lookup results that return optional URL data
pub type DbLookupResult = Result<Option<(UrlCategory, DbEntry)>, DbOperationError>;

/// Comprehensive error types for database operations
#[derive(Debug, Error)]
pub enum DbOperationError {
    /// Underlying SQLx database errors (connection, query syntax, etc.)
    #[error("Database connection error: {0}")]
    Connection(#[from] SqlxError),

    /// URL not found in any database table
    #[error("URL not found: {url}")]
    NotFound { url: String },

    /// URL format validation errors
    #[error("Invalid URL format: {url}")]
    InvalidUrl { url: String },

    /// Database table mapping errors for URL categories
    #[error("Database table not found for URL Type: {url_category}")]
    TableNotFound { url_category: UrlCategory },

    /// General database operation failures
    #[error("Database operation failed: {operation}")]
    OperationFailed { operation: String },
}

/// Represents a URL entry that can be stored in the database.
///
/// This struct contains all the metadata associated with a URL submission,
/// including Discord context (channel, user, message) and optional descriptive information.
#[derive(Debug, Clone, Default)]
pub struct DbEntry {
    /// The cleaned URL string (required for all entries)
    pub url: String,
    /// Optional human-readable name/description for the URL
    pub name: Option<String>,
    /// Discord channel ID where the URL was submitted
    pub channel_id: Option<u64>,
    /// Discord message ID of the submission
    pub message_id: Option<u64>,
}

impl DbEntry {
	
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn with_url(mut self, url: String) -> Self {
        self.url = url;
        self
    }

    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub(crate) fn with_channel_id(mut self, channel_id: u64) -> Self {
        self.channel_id = Some(channel_id);
        self
    }

    pub(crate) fn with_message_id(mut self, message_id: u64) -> Self {
        self.message_id = Some(message_id);
        self
    }
}

/// Searches for a URL across all database tables to determine its status.
///
/// This function checks whether a given URL exists in any of the three main database tables:
/// wiki_urls, removed_urls, and queue_urls. It returns both the category where the URL
/// was found and the associated database entry with metadata.
///
/// # Arguments
/// * `ctx` - The bot context containing the database connection pool
/// * `url` - The URL string to search for (should be cleaned/normalized)
///
/// # Returns
/// * `Ok(Some((category, entry)))` - URL found, with its category and full database entry
/// * `Ok(None)` - URL not found in any table (new URL)
/// * `Err(DbOperationError)` - Database connection or query error
///
/// # Search Order
/// 1. **wiki_urls** - URLs already accepted into the FMHY wiki
/// 2. **removed_urls** - URLs that have been rejected/removed
/// 3. **queue_urls** - URLs pending review in submission queues
///
/// # Example
/// ```rust,no_run
/// match find_url_entry(&ctx, "example.com").await {
///     Ok(Some((UrlCategory::Wiki, entry))) => {
///         println!("URL already in wiki!");
///     },
///     Ok(Some((UrlCategory::Removed, entry))) => {
///         println!("URL was previously removed, message: {:?}", entry.message_id);
///     },
///     Ok(None) => {
///         println!("New URL, safe to add to queue");
///     },
///     Err(e) => {
///         eprintln!("Database error: {}", e);
///     }
/// }
/// ```
pub async fn find_url_entry(ctx: &Arc<Context>, url: &str) -> DbLookupResult {
    /*  #######################
        ### wiki_urls Table ###
        #######################
    */
    if let Some(row) = sqlx::query("SELECT url FROM wiki_urls WHERE url = $1")
        .bind(url)
        .fetch_optional(&*ctx.db_pool)
        .await?
    {
        // Create DbEntry with the URL from database (no need to parse as it's already a String)
        let db_entry = DbEntry::new().with_url(url.to_string());
        return Ok(Some((UrlCategory::Wiki, db_entry)));
    }

    /*  ##########################
        ### removed_urls Table ###
        ##########################
    */
    if let Some(row) =
        sqlx::query("SELECT url, channel_id, message_id FROM removed_urls WHERE url = $1")
            .bind(url)
            .fetch_optional(&*ctx.db_pool)
            .await?
    {
        // Get the values from the database query
        let url: Option<String> = row.get("url");
        let channel_id: Option<i64> = row.get("channel_id");
        let message_id: Option<i64> = row.get("message_id");

        let mut db_entry = DbEntry::new();
        if let Some(url) = url {
            db_entry.url = url;
        }

        // Create a new DbEntry object
        db_entry.channel_id = channel_id.map(|id| id as u64);
        db_entry.message_id = message_id.map(|id| id as u64);

        // Return the tuple
        return Ok(Some((UrlCategory::Removed, db_entry)));
    }

    /*  ########################
        ### queue_urls Table ###
        ########################
    */
    if let Some(row) =
        sqlx::query("SELECT url, channel_id, message_id FROM queue_urls WHERE url = $1")
            .bind(url)
            .fetch_optional(&*ctx.db_pool)
            .await?
    {
        // Get the values from the database query
        let url: Option<String> = row.get("url");
        let channel_id: Option<i64> = row.get("channel_id");
        let message_id: Option<i64> = row.get("message_id");

        let mut db_entry = DbEntry::new();
        if let Some(url) = url {
            db_entry.url = url;
        }

        // Create a new DbEntry object
        db_entry.channel_id = channel_id.map(|id| id as u64);
        db_entry.message_id = message_id.map(|id| id as u64);

        return Ok(Some((UrlCategory::Queue, db_entry)));
    }

    Ok(None)
}

pub async fn insert(
    ctx: Arc<Context>,
    db_entries: Vec<DbEntry>,
    url_category: UrlCategory,
) -> DbOperationResult {
    let table = url_category
        .get_str("db_table")
        .ok_or_else(|| DbOperationError::TableNotFound { url_category })?;

    // Start a transaction for atomicity
    let mut tx = ctx.db_pool.begin().await?;
    let mut query_builder =
        QueryBuilder::new(format!("INSERT INTO {table} (url, message_id, channel_id)"));

    // Validate all entries have required fields before proceeding
    for entry in &db_entries {
        if entry.message_id.is_none() || entry.channel_id.is_none() {
            return Err(DbOperationError::OperationFailed {
                operation: "Insert failed: missing required fields (message_id, channel_id)"
                    .to_string(),
            });
        }
    }

    query_builder.push_values(
        db_entries.iter().map(|entry| {
            (
                &entry.url,
                // Safe to unwrap here because we validated above
                entry.message_id.unwrap() as i64,
                entry.channel_id.unwrap() as i64,
            )
        }),
        |mut b, (url, message_id, channel_id)| {
            b.push_bind(url).push_bind(message_id).push_bind(channel_id);
        },
    );

    query_builder.push(" ON CONFLICT (url) DO NOTHING");

    query_builder.build().execute(&mut *tx).await?;

    // Commit the transaction
    tx.commit().await?;
    Ok(())
}

pub async fn search_wiki_urls_by_name(
    ctx: Arc<Context>,
    search_term: &str,
) -> Result<HashSet<WikiUrl>, SqlxError> {
    let rows = sqlx::query_as!(
        WikiUrl,
        "SELECT id as uuid, url, name, category, sub_category, is_starred, is_index, is_list
         FROM wiki_urls
         WHERE name ILIKE $1",
        format!("%{}%", search_term)
    )
    .fetch_all(ctx.db_pool.as_ref())
    .await?;

    Ok(rows.into_iter().collect())
}

pub async fn insert_wiki_urls(
    ctx: &Arc<Context>,
    entries: HashSet<WikiUrl>,
) -> Result<(), SqlxError> {
    const BATCH_SIZE: usize = 1000;

    let entries_vec: Vec<_> = entries.into_iter().collect();
    let mut tx = ctx.db_pool.begin().await?;

    // Clear existing data
    sqlx::query("DELETE FROM wiki_urls")
        .execute(&mut *tx)
        .await?;

    for chunk in entries_vec.chunks(BATCH_SIZE) {
        let mut query_builder = QueryBuilder::new(
            "INSERT INTO wiki_urls (id, url, name, category, sub_category, is_starred, is_index, is_list)",
        );

        query_builder.push_values(
            chunk.iter().map(|e| {
                (
                    &e.uuid,
                    &e.url,
                    &e.name,
                    &e.category,
                    &e.sub_category,
                    &e.is_starred,
                    &e.is_index,
                    &e.is_list,
                )
            }),
            |mut b, (uuid, url, name, category, sub_category, is_starred, is_index, is_list)| {
                b.push_bind(uuid)
                    .push_bind(url)
                    .push_bind(name)
                    .push_bind(category)
                    .push_bind(sub_category)
                    .push_bind(is_starred)
                    .push_bind(is_index)
                    .push_bind(is_list);
            },
        );

        query_builder.build().execute(&mut *tx).await?;
    }

    tx.commit().await?;
    Ok(())
}

pub async fn delete(
    ctx: Arc<Context>,
    url_category: UrlCategory,
    db_entries: Vec<DbEntry>,
) -> DbOperationResult {
    tracing::info!("DELETE started!");

    let message_ids: Vec<_> = db_entries
        .iter()
        .filter_map(|entry| entry.message_id)
        .collect();

    if message_ids.is_empty() {
        tracing::info!("No message IDs to delete");
        return Ok(());
    }

    let db_table = url_category.get_str("db_table");

    tracing::info!(
        "Deleting {} message IDs: {:?}",
        message_ids.len(),
        message_ids
    );
    tracing::info!("Table name: {db_table:?}");

    let mut tx = ctx.db_pool.begin().await?;

    let mut query_builder = QueryBuilder::new(format!("DELETE FROM {db_table:?}"));
    query_builder.push(" WHERE message_id IN ("); // <-- Check this column name!

    let mut separated = query_builder.separated(", ");
    for message_id in message_ids {
        separated.push_bind(message_id.cast_signed());
    }
    query_builder.push(")");

    let query = query_builder.build();
    tracing::info!("Final query: {}", query.sql());

    let result = query.execute(&mut *tx).await?;
    tracing::info!("Rows affected: {}", result.rows_affected());

    tx.commit().await?;
    Ok(())
}
