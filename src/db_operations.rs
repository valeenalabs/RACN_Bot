use std::sync::Arc;
use crate::message_data::MessageData;
use crate::Service;
use sqlx::{Error as SqlxError, PgPool, Postgres, QueryBuilder, Row};
use strum::{AsRefStr, EnumIter};
use tracing::info;
use twilight_model::id::Id;
use twilight_model::id::marker::{ChannelMarker, GuildMarker, MessageMarker, UserMarker};
use crate::utils::constants::channels::{DEV_ADD_LINKS, DEV_DEAD_SITES, DEV_REMOVE_SITES, DEV_LINK_TESTING};
use iter_tools::iter::prelude;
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
	fn set_channel_id(&mut self, channel_id: i64) -> &mut Self;
	fn set_user_id(&mut self, user_id: i64) -> &mut Self;
	fn set_message_id(&mut self, message_id: i64) -> &mut Self;
	fn set_guild_id(&mut self, guild_id: i64) -> &mut Self;
	fn build(self) -> DbEntry;
}

pub struct DbEntryBuilder {
	url: Option<String>,
	channel_id: Option<i64>,
	user_id: Option<i64>,
	message_id: Option<i64>,
	guild_id: Option<i64>,
}

impl DbEntryBuilder {
	pub fn new() -> Self {
		Self {
			url: None,
			channel_id: None,
			user_id: None,
			message_id: None,
			guild_id: None,
		}
	}
}

impl Builder for DbEntryBuilder {
	fn set_url(&mut self, url: String) -> &mut Self {
		self.url = Some(url);
		self
	}

	fn set_channel_id(&mut self, channel_id: i64) -> &mut Self {
		self.channel_id = Some(channel_id);
		self
	}

	fn set_user_id(&mut self, user_id: i64) -> &mut Self {
		self.user_id = Some(user_id);
		self
	}

	fn set_message_id(&mut self, message_id: i64) -> &mut Self {
		self.message_id = Some(message_id);
		self
	}

	fn set_guild_id(&mut self, guild_id: i64) -> &mut Self {
		self.guild_id = Some(guild_id);
		self
	}

	fn build(self) -> DbEntry {
		DbEntry::new(
			self.url,
			self.channel_id,
			self.user_id,
			self.message_id,
			self.guild_id
		)
	}
}
pub struct DbEntry {
	url: Option<String>,
	channel_id: Option<i64>,
	user_id: Option<i64>,
	message_id: Option<i64>,
	guild_id: Option<i64>,
}


impl DbEntry {
	pub fn new(
		url: Option<String>,
		channel_id: Option<i64>,
		user_id: Option<i64>,
		message_id: Option<i64>,
		guild_id: Option<i64>,
	) -> Self {
		Self {
			url,
			channel_id,
			user_id,
			message_id,
			guild_id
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
		self,
		url: &str
	) -> Result<Option<(DbTable, DbEntry)>, SqlxError> {
		let tables = [DbTable::Wiki, DbTable::Removed, DbTable::Queue];
		let db_pool = &self.service.db_pool;

		for table in tables {
			let query = format!(
				"SELECT url, message_id, channel_id, guild_id, user_id FROM {} WHERE url = $1 LIMIT 1",
				table.as_ref()
			);

			let row = sqlx::query(&query)
				.bind(url)
				.fetch_optional(db_pool.as_ref())
				.await?;

			if let Some(row) = row {
				let entry = DbEntry::new(
					row.get("url"),
					row.get("message_id"),
					row.get("channel_id"),
					row.get("guild_id"),
					row.get("user_id"),
				);
				return Ok(Some((table, entry)));
			}
		}

		Ok(None)
	}

	async fn insert(&self) -> Result<(), SqlxError> {

		// Start a transaction for atomicity
		let mut tx = self.service.db_pool.begin().await?;
		let mut query_builder = QueryBuilder::new(format!(
			"INSERT INTO {} (url, message_id, channel_id, guild_id, user_id)", self.db_table.as_ref())
		);

		query_builder.push_values(self.db_entries.iter().map(|entry| (
			&entry.url,
			&entry.channel_id,
			&entry.user_id,
			&entry.message_id,
			&entry.guild_id)),
			|mut b, (url, channel_id, user_id, message_id, guild_id)|{
				b.push_bind(url)
					.push_bind(channel_id)
					.push_bind(user_id)
					.push_bind(message_id)
					.push_bind(guild_id);
			});

		query_builder.push(" ON CONFLICT (url) DO NOTHING");

		query_builder.build().execute(&mut *tx).await?;

		// Commit the transaction
		tx.commit().await?;
		Ok(())
	}

	pub async fn delete(&self) -> Result<(), SqlxError> {

		let mut tx = self.service.db_pool.begin().await?;
		let mut query_builder =
			QueryBuilder::new(format!("DELETE FROM {} WHERE message = $1", self.db_table.as_ref()));

		query_builder.push_values(self.db_entries.iter().filter_map(|entry| entry.message_id),
			|mut b, message_id| {
				b.push_bind(message_id);
		});

		query_builder.build().execute(&mut *tx).await?;

		tx.commit().await?;

		Ok(())
	}
}


