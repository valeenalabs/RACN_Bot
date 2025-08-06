use std::option::Option;
use sqlx::{Error as SqlxError, Execute, PgPool, QueryBuilder, Row};
use std::sync::Arc;
use strum::EnumProperty;
use crate::{
	config::{UrlCategory},
	context::Context,
};
use thiserror::Error;
pub type DbOperationResult = Result<(), DbOperationError>;
pub type DbLookupResult = Result<Option<(UrlCategory, DbEntry)>, DbOperationError>;

#[derive(Debug, Error)]
pub enum DbOperationError {
	#[error("Database connection error: {0}")]
	Connection(#[from] SqlxError),

	#[error("URL not found: {url}")]
	NotFound { url: String },

	#[error("Invalid URL format: {url}")]
	InvalidUrl { url: String },

	#[error("Database table not found for URL Type: {url_category}")
	]
	TableNotFound { url_category: UrlCategory },

	#[error("Database operation failed: {operation}")]
	OperationFailed { operation: String },
}

#[derive(Debug, Clone, Default)]
pub struct DbEntry {
	pub url: String,
	pub name: Option<String>,
	pub channel_id: Option<u64>,
	pub user_id: Option<u64>,
	pub message_id: Option<u64>,
	pub guild_id: Option<u64>,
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

	pub(crate) fn with_user_id(mut self, user_id: u64) -> Self {
		self.user_id = Some(user_id);
		self
	}

	pub(crate) fn with_message_id(mut self, message_id: u64) -> Self {
		self.message_id = Some(message_id);
		self
	}

	pub(crate) fn with_guild_id(mut self, guild_id: u64) -> Self {
		self.guild_id = Some(guild_id);
		self
	}
}

pub async fn find_url_entry(
	ctx: &Arc<Context>,
	url: &str,
) -> DbLookupResult {
	/*  #######################
		### wiki_urls Table ###
		#######################
	*/
	if let Some(row) = sqlx::query("SELECT url FROM wiki_urls WHERE url = $1")
		.bind(url)
		.fetch_optional(&*ctx.db_pool)
		.await?
	{
		let db_entry = DbEntry::new().with_url((&url).parse().unwrap());
		return Ok(Some((UrlCategory::Wiki, db_entry)));
	}

	/*  ##########################
		### removed_urls Table ###
		##########################
	*/
	if let Some(row) = sqlx::query(
		"SELECT url, channel_id, user_id, message_id, guild_id FROM removed_urls WHERE url = $1"
	)
		.bind(url)
		.fetch_optional(&*ctx.db_pool)
		.await?
	{

		// Get the values from the database query
		let url: Option<String> = row.get("url");
		let channel_id: Option<i64> = row.get("channel_id");
		let user_id: Option<i64> = row.get("user_id");
		let message_id: Option<i64> = row.get("message_id");
		let guild_id: Option<i64> = row.get("guild_id");

		let mut db_entry = DbEntry::new();
		if let Some(url) = url {
			db_entry.url = url;
		}

		// Create a new DbEntry object
		db_entry.channel_id = channel_id.map(|id| id as u64);
		db_entry.user_id = user_id.map(|id| id as u64);
		db_entry.message_id = message_id.map(|id| id as u64);
		db_entry.guild_id = guild_id.map(|id| id as u64);

		// Return the tuple
		return Ok(Some((UrlCategory::Removed, db_entry)));
	}

	/*  ########################
		### queue_urls Table ###
		########################
	*/
	if let Some(row) = sqlx::query(
		"SELECT url, channel_id, user_id, message_id, guild_id FROM queue_urls WHERE url = $1"
	)
		.bind(url)
		.fetch_optional(&*ctx.db_pool)
		.await?
	{
		// Get the values from the database query
		let url: Option<String> = row.get("url");
		let channel_id: Option<i64> = row.get("channel_id");
		let user_id: Option<i64> = row.get("user_id");
		let message_id: Option<i64> = row.get("message_id");
		let guild_id: Option<i64> = row.get("guild_id");

		let mut db_entry = DbEntry::new();
		if let Some(url) = url {
			db_entry.url = url;
		}

		// Create a new DbEntry object
		db_entry.channel_id = channel_id.map(|id| id as u64);
		db_entry.user_id = user_id.map(|id| id as u64);
		db_entry.message_id = message_id.map(|id| id as u64);
		db_entry.guild_id = guild_id.map(|id| id as u64);

		return Ok(Some((UrlCategory
		                ::Queue, db_entry)));
	}

	Ok(None)
}

pub async fn insert(ctx: Arc<Context>, db_entries: Vec<DbEntry>, url_category: UrlCategory) ->
DbOperationResult {
	let table = url_category.get_str("db_table")
	                        .ok_or_else(|| DbOperationError::TableNotFound { url_category })?;
	//  ^^^^^^^^^^^ Use ok_or_else to convert Option to Result

	// Start a transaction for atomicity
	let mut tx = ctx.db_pool.begin().await?;
	let mut query_builder = QueryBuilder::new(format!(
		"INSERT INTO {table} (url, message_id, channel_id, guild_id, user_id)"
	));

	query_builder.push_values(db_entries.iter().map(|entry| (
		&entry.url,
		entry.message_id.unwrap() as i64,
		entry.channel_id.unwrap() as i64,
		entry.guild_id.unwrap() as i64,
		entry.user_id.unwrap() as i64
	)),
	                          |mut b, (url, message_id, channel_id, guild_id, user_id)| {
		                          b.push_bind(url)
		                           .push_bind(message_id)
		                           .push_bind(channel_id)
		                           .push_bind(guild_id)
		                           .push_bind(user_id);
	                          });

	query_builder.push(" ON CONFLICT (url) DO NOTHING");

	query_builder.build().execute(&mut *tx).await?;

	// Commit the transaction
	tx.commit().await?;
	Ok(())
}


pub async fn insert_wiki_urls(ctx: Arc<Context>, entries: Vec<DbEntry>) ->
Result<(),
	SqlxError> {
	let mut tx = ctx.db_pool.begin().await?;
	let mut query_builder = QueryBuilder::new("INSERT INTO wiki_urls (url, name)");

	query_builder.push_values(entries.iter().map(|e| (&e.url, &e.name)), |mut b, (url, name)|
		{
			b.push_bind(url).push_bind(name);
		});

	query_builder.push(" ON CONFLICT (url) DO NOTHING");
	query_builder.build().execute(&mut *tx).await?;

	tx.commit().await?;
	Ok(())
}

pub async fn delete(ctx: Arc<Context>, url_category: UrlCategory, db_entries: Vec<DbEntry>) ->
DbOperationResult {
	tracing::info!("DELETE started!");

	let message_ids: Vec<_> = db_entries.iter()
	                                    .filter_map(|entry| entry.message_id)
	                                    .collect();

	if message_ids.is_empty() {
		tracing::info!("No message IDs to delete");
		return Ok(());
	}

	let db_table = url_category.get_str("db_table");

	tracing::info!("Deleting {} message IDs: {:?}", message_ids.len(), message_ids);
	tracing::info!("Table name: {db_table:?}");

	let mut tx = ctx.db_pool.begin().await?;

	let mut query_builder = QueryBuilder::new(format!("DELETE FROM {db_table:?}"));
	query_builder.push(" WHERE message_id IN (");  // <-- Check this column name!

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



