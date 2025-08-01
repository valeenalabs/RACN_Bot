use crate::Service;
use sqlx::{Error as SqlxError, Execute, PgPool, QueryBuilder, Row};
use std::sync::Arc;
use strum::AsRefStr;

#[derive(AsRefStr)]
pub enum DbTable {
	#[strum(serialize = "queue_urls")]
	Queue,
	#[strum(serialize = "wiki_urls")]
	Wiki,
	#[strum(serialize = "removed_urls")]
	Removed
}

pub trait Builder {
	fn set_url(&mut self, url: String) -> &mut Self;
	fn set_channel_id(&mut self, channel_id: u64) -> &mut Self;
	fn set_user_id(&mut self, user_id: u64) -> &mut Self;
	fn set_message_id(&mut self, message_id: u64) -> &mut Self;
	fn set_guild_id(&mut self, guild_id: u64) -> &mut Self;
	fn build(self) -> DbEntry;
}

pub struct WikiUrlEntry {
	pub url: String,
	pub name: String,
}

#[derive(Clone, Default)]
pub struct DbEntryBuilder {
	url: Option<String>,
	channel_id: Option<u64>,
	user_id: Option<u64>,
	message_id: Option<u64>,
	guild_id: Option<u64>,
}

impl DbEntryBuilder {
	pub fn new() -> Self {
		Self::default()
	}
}

impl Builder for DbEntryBuilder {
	fn set_url(&mut self, url: String) -> &mut Self {
		self.url = Some(url);
		self
	}

	fn set_channel_id(&mut self, channel_id: u64) -> &mut Self {
		self.channel_id = Some(channel_id);
		self
	}

	fn set_user_id(&mut self, user_id: u64) -> &mut Self {
		self.user_id = Some(user_id);
		self
	}

	fn set_message_id(&mut self, message_id: u64) -> &mut Self {
		self.message_id = Some(message_id);
		self
	}

	fn set_guild_id(&mut self, guild_id: u64) -> &mut Self {
		self.guild_id = Some(guild_id);
		self
	}

	fn build(self) -> DbEntry {
		DbEntry::new(self.url, self.channel_id, self.user_id, self.message_id, self.guild_id)
	}
}

#[derive(Debug, Clone, Default)]
pub struct DbEntry {
	pub url: Option<String>,
	pub channel_id: Option<u64>,
	pub user_id: Option<u64>,
	pub message_id: Option<u64>,
	pub guild_id: Option<u64>,
}


impl DbEntry {
	pub fn new(
		url: Option<String>,
		channel_id: impl Into<Option<u64>>,
		user_id: impl Into<Option<u64>>,
		message_id: impl Into<Option<u64>>,
		guild_id: impl Into<Option<u64>>,
	) -> Self {
		Self {
			url,
			channel_id: channel_id.into(),
			user_id: user_id.into(),
			message_id: message_id.into(),
			guild_id: guild_id.into(),
		}
	}
}

pub struct DbOperations {
	pub db_entries: Vec<DbEntry>,
	pub service: Arc<Service>,
	pub db_table: DbTable
}

impl DbOperations {
	pub fn new(db_entries: Vec<DbEntry>, service: Arc<Service>, db_table: DbTable) -> Self {
		Self {
			db_entries,
			service,
			db_table
		}
	}

	pub async fn find_url_entry(
		service: Arc<Service>,
		url: &str,
	) -> Result<Option<(DbTable, DbEntry)>, SqlxError> {

		// Check wiki_urls first (only url and name columns)
		if let Some(row) = sqlx::query("SELECT url FROM wiki_urls WHERE url = $1")
			.bind(url)
			.fetch_optional(&*service.db_pool)
			.await?
		{
			let db_entry = DbEntry::new(
				Some(row.get("url")),
				None, None, None, None
			);
			return Ok(Some((DbTable::Wiki, db_entry)));
		}



		// Check removed_urls table
		if let Some(row) = sqlx::query(
			"SELECT url, channel_id, user_id, message_id, guild_id FROM removed_urls WHERE url = $1"
		)
			.bind(url)
			.fetch_optional(&*service.db_pool)
			.await?
		{

			let url: Option<String> = row.get("url");
			let channel_id: Option<i64> = row.get("channel_id");
			let user_id: Option<i64> = row.get("user_id");
			let message_id: Option<i64> = row.get("message_id");
			let guild_id: Option<i64> = row.get("guild_id");
			let db_entry = DbEntry::new(
				url,
				channel_id.map(|id| id as u64),
				user_id.map(|id| id as u64),
				message_id.map(|id| id as u64),
				guild_id.map(|id| id as u64)
			);
			return Ok(Some((DbTable::Removed, db_entry)));
		}

		// Check queue_urls table
		if let Some(row) = sqlx::query(
			"SELECT url, channel_id, user_id, message_id, guild_id FROM queue_urls WHERE url = $1"
		)
			.bind(url)
			.fetch_optional(&*service.db_pool)
			.await?
		{
			let url: Option<String> = row.get("url");
			let channel_id: Option<i64> = row.get("channel_id");
			let user_id: Option<i64> = row.get("user_id");
			let message_id: Option<i64> = row.get("message_id");
			let guild_id: Option<i64> = row.get("guild_id");
			let db_entry = DbEntry::new(
				url,
				channel_id.map(|id| id as u64),
				user_id.map(|id| id as u64),
				message_id.map(|id| id as u64),
				guild_id.map(|id| id as u64)
			);
			return Ok(Some((DbTable::Queue, db_entry)));
		}

		Ok(None)
	}

	pub async fn insert(&self) -> Result<(), SqlxError> {

		// Start a transaction for atomicity
		let mut tx = self.service.db_pool.begin().await?;
		let mut query_builder = QueryBuilder::new(format!(
			"INSERT INTO {} (url, message_id, channel_id, guild_id, user_id)", self.db_table.as_ref())
		);

		query_builder.push_values(self.db_entries.iter().map(|entry| (
			&entry.url,
			&entry.message_id,
			&entry.channel_id,
			&entry.guild_id,
			&entry.user_id)),
			|mut b, (url, message_id, channel_id, guild_id, user_id)|{
				b.push_bind(url)
					.push_bind(message_id.unwrap().cast_signed())
					.push_bind(channel_id.unwrap().cast_signed())
					.push_bind(guild_id.unwrap().cast_signed())
					.push_bind(user_id.unwrap().cast_signed());
			});

		query_builder.push(" ON CONFLICT (url) DO NOTHING");

		query_builder.build().execute(&mut *tx).await?;

		// Commit the transaction
		tx.commit().await?;
		Ok(())
	}

	pub async fn insert_wiki_urls(db_pool: Arc<PgPool>, entries : Vec<WikiUrlEntry>) -> Result<(),
		SqlxError> {
		let mut tx = db_pool.begin().await?;
		let mut query_builder = QueryBuilder::new("INSERT INTO wiki_urls (url, name)");

		query_builder.push_values(entries.iter().map(|e| (&e.url, &e.name)), |mut b, (url, name)|
			{b.push_bind(url).push_bind(name);
			});

		query_builder.push(" ON CONFLICT (url) DO NOTHING");
		query_builder.build().execute(&mut *tx).await?;

		tx.commit().await?;
		Ok(())
		}

	pub async fn delete(&self) -> Result<(), SqlxError> {
		tracing::info!("DELETE started!");

		let message_ids: Vec<_> = self.db_entries.iter()
		                              .filter_map(|entry| entry.message_id)
		                              .collect();

		if message_ids.is_empty() {
			tracing::info!("No message IDs to delete");
			return Ok(());
		}

		tracing::info!("Deleting {} message IDs: {:?}", message_ids.len(), message_ids);
		tracing::info!("Table name: {}", self.db_table.as_ref());

		let mut tx = self.service.db_pool.begin().await?;

		let mut query_builder = QueryBuilder::new(format!("DELETE FROM {}", self.db_table.as_ref()));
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


}


